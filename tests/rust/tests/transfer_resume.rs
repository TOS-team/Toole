// tests de la reprise après interruption (B2) et du nommage `.part` (S3)
//
// je vérifie qu'un `.part` déjà présent avec un état cohérent (taille + date
// de modification) fait reprendre l'envoi à l'offset reçu, et qu'une source
// modifiée invalide la reprise. Je vérifie aussi qu'un fichier final existant
// n'est jamais écrasé.

use std::io::{Read, Seek, SeekFrom, Write};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use toole_core::sender::start_sender;
use toole_tests::common::{
    files_equal, shared_stop, start_receiver_task, temp_dir, wait_for_log, write_random_file,
    MockUI,
};

const TOTAL: usize = 5 * 1024 * 1024;
const PREFIX: usize = 3 * 1024 * 1024;

fn modified_secs(path: &std::path::Path) -> u64 {
    std::fs::metadata(path)
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

async fn start_and_send(
    dest: std::path::PathBuf,
    src: std::path::PathBuf,
    ui: Arc<MockUI>,
) -> tokio::task::JoinHandle<()> {
    let stop = shared_stop();
    let (recv_task, _decisions, _registry) = start_receiver_task(ui.clone(), dest, stop.clone());
    wait_for_log(&ui, "Recepteur en ecoute", Duration::from_secs(5)).await;

    start_sender(
        ui.clone(),
        "resume-test".into(),
        vec![src],
        "127.0.0.1:58200".parse().unwrap(),
        "test-resume".into(),
        stop.clone(),
    )
    .await
    .unwrap();

    stop.store(true, Ordering::Relaxed);
    recv_task
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_reprendre_a_l_offset_du_part() {
    let _guard = toole_tests::common::PORT_LOCK.lock().await;

    let dir = temp_dir("resume");
    let src = dir.path().join("gros.bin");
    let data = write_random_file(&src, TOTAL);
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();

    // je simule une première tentative interrompue après PREFIX octets
    std::fs::write(dest.join("gros.bin.part"), &data[..PREFIX]).unwrap();
    std::fs::write(
        dest.join("gros.bin.part.meta"),
        serde_json::json!({
            "size": TOTAL as u64,
            "modified_secs": modified_secs(&src),
        })
        .to_string(),
    )
    .unwrap();

    let ui = Arc::new(MockUI::new());
    let recv_task = start_and_send(dest.clone(), src.clone(), ui.clone()).await;
    let _ = recv_task.await;

    assert!(
        files_equal(&src, &dest.join("gros.bin")),
        "le fichier final doit être identique à la source après reprise"
    );
    assert!(
        !dest.join("gros.bin.part").exists(),
        "le .part doit disparaître après renommage"
    );
    assert!(
        !dest.join("gros.bin.part.meta").exists(),
        "l'état de reprise doit disparaître après succès"
    );

    // preuve que la reprise a bien eu lieu : aucune progression n'est
    // inférieure au préfixe déjà reçu (sinon l'envoi aurait recommencé à 0)
    let state = ui.state.lock().unwrap();
    assert!(
        !state.file_progress.is_empty(),
        "je dois avoir des événements de progression"
    );
    assert!(
        state
            .file_progress
            .iter()
            .all(|(_, sent, _)| *sent >= PREFIX as u64),
        "la progression doit démarrer à l'offset, j'ai {:?}",
        state.file_progress
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_ignorer_un_part_si_la_source_a_change() {
    let _guard = toole_tests::common::PORT_LOCK.lock().await;

    let dir = temp_dir("resume-stale");
    let src = dir.path().join("gros.bin");
    let data = write_random_file(&src, TOTAL);
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();

    // état incohérent : la date enregistrée ne correspond pas à la source
    std::fs::write(dest.join("gros.bin.part"), &data[..PREFIX]).unwrap();
    std::fs::write(
        dest.join("gros.bin.part.meta"),
        serde_json::json!({
            "size": TOTAL as u64,
            "modified_secs": modified_secs(&src) + 1,
        })
        .to_string(),
    )
    .unwrap();

    let ui = Arc::new(MockUI::new());
    let recv_task = start_and_send(dest.clone(), src.clone(), ui.clone()).await;
    let _ = recv_task.await;

    assert!(
        files_equal(&src, &dest.join("gros.bin")),
        "le fichier final doit être identique à la source après redémarrage"
    );

    // la reprise a été refusée : la progression repart de zéro
    let state = ui.state.lock().unwrap();
    assert!(
        state
            .file_progress
            .iter()
            .any(|(_, sent, _)| *sent < PREFIX as u64),
        "la progression doit repartir de zéro, j'ai {:?}",
        state.file_progress
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_ne_pas_ecraser_un_fichier_existant() {
    let _guard = toole_tests::common::PORT_LOCK.lock().await;

    let dir = temp_dir("no-overwrite");
    let src = dir.path().join("gros.bin");
    write_random_file(&src, 1024 * 1024);
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();
    std::fs::write(dest.join("gros.bin"), b"original").unwrap();

    let ui = Arc::new(MockUI::new());
    let recv_task = start_and_send(dest.clone(), src.clone(), ui).await;
    let _ = recv_task.await;

    assert_eq!(
        std::fs::read(dest.join("gros.bin")).unwrap(),
        b"original",
        "le fichier existant doit rester intact"
    );
    assert!(
        files_equal(&src, &dest.join("gros (1).bin")),
        "la réception doit utiliser un nom libre"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_gerer_une_taille_superieure_a_4_gio() {
    // je teste les tailles > 4 Gio sans transférer 4 Gio : source creuse et
    // `.part` creux de 4 Gio, la reprise ne fait envoyer que le dernier octet.
    // Cela vérifie que taille, offset et longueur restent en u64.
    let _guard = toole_tests::common::PORT_LOCK.lock().await;

    const FOUR_GIB: u64 = 4 * 1024 * 1024 * 1024;
    const SIZE: u64 = FOUR_GIB + 1;

    let dir = temp_dir("resume-4gib");
    let src = dir.path().join("enorme.bin");
    {
        let mut f = std::fs::File::create(&src).unwrap();
        f.set_len(SIZE).unwrap();
        f.seek(SeekFrom::Start(FOUR_GIB)).unwrap();
        f.write_all(&[0xAB]).unwrap();
    }

    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();
    {
        let f = std::fs::File::create(dest.join("enorme.bin.part")).unwrap();
        f.set_len(FOUR_GIB).unwrap();
    }
    std::fs::write(
        dest.join("enorme.bin.part.meta"),
        serde_json::json!({
            "size": SIZE,
            "modified_secs": modified_secs(&src),
        })
        .to_string(),
    )
    .unwrap();

    let ui = Arc::new(MockUI::new());
    let recv_task = start_and_send(dest.clone(), src.clone(), ui).await;
    let _ = recv_task.await;

    let final_path = dest.join("enorme.bin");
    assert_eq!(
        std::fs::metadata(&final_path).unwrap().len(),
        SIZE,
        "la taille finale doit rester en u64 au-delà de 4 Gio"
    );

    let mut f = std::fs::File::open(&final_path).unwrap();
    f.seek(SeekFrom::Start(FOUR_GIB)).unwrap();
    let mut last = [0u8; 1];
    f.read_exact(&mut last).unwrap();
    assert_eq!(
        last[0], 0xAB,
        "le dernier octet doit être celui de la source"
    );
}
