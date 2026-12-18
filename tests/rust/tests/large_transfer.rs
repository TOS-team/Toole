// tests de regression pour les transferts de tres gros fichiers (> 32 Gio)
//
// je couvre trois niveaux :
//   1. l'arithmetique pure des offsets, blocs et progressions en u64 autour de
//      2^32, 2^35 et u64::MAX - 1 (aucune troncature u32) ;
//   2. un transfert loopback reel QUIC entre un emetteur et un recepteur
//      virtuels : les octets sont generes et haches a la volee, sans ecrire
//      de fichier de 33 Gio sur disque ;
//   3. un test lourd de bout en bout avec le vrai couple emetteur/recepteur
//      sur un fichier creux de 33 Gio, marque #[ignore].

use std::collections::hash_map::DefaultHasher;
use std::hash::Hasher;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use toole_core::sender::start_sender;
use toole_core::transfer::{
    make_client_endpoint, make_server_endpoint, read_json_line, write_json_line, BatchHeader,
    Metadata, ACK,
};
use toole_tests::common::{
    shared_stop, start_receiver_task, wait_for_log, wait_until, MockUI, PORT_LOCK,
};

const CHUNK: u64 = 1_048_576; // 1 Mio, taille maximale d'un bloc du protocole
const GIB: u64 = 1024 * 1024 * 1024;
const COMPLETE: u8 = 0x02;

/// je calcule le nombre de blocs sans debordement, meme pour u64::MAX - 1
fn chunk_count(total: u64) -> u64 {
    if total == 0 {
        0
    } else {
        (total - 1) / CHUNK + 1
    }
}

/// je renvoie (debut, longueur) du bloc contenant `offset`, ou None a la fin
fn chunk_at(total: u64, offset: u64) -> Option<(u64, u32)> {
    if offset >= total {
        return None;
    }
    let start = offset - (offset % CHUNK);
    let len = (total - start).min(CHUNK);
    Some((start, len as u32))
}

/// je calcule l'offset du dernier bloc sans multiplier deux grands u64
fn last_chunk_start(total: u64) -> u64 {
    let count = chunk_count(total);
    if count == 0 {
        0
    } else {
        (count - 1) * CHUNK
    }
}

/// j'avance une progression en signale tout debordement u64
fn advance_progress(sent: u64, len: u64) -> Option<u64> {
    sent.checked_add(len)
}

#[test]
fn should_calculer_offsets_et_blocs_au_dela_de_32_gio() {
    let total_32gib = 33 * GIB;
    let cases = [(1u64 << 32) + 17, 1u64 << 35, total_32gib, u64::MAX - 1];

    for total in cases {
        let count = chunk_count(total);
        assert!(count > 0, "un fichier non vide doit avoir des blocs");
        assert!(
            count <= (1u64 << 44),
            "le nombre de blocs de {total} octets doit rester borne"
        );

        // premier bloc toujours aligne sur zero
        assert_eq!(chunk_at(total, 0), Some((0, CHUNK as u32)));

        // le dernier bloc ne depasse jamais la taille annoncee
        let last = last_chunk_start(total);
        assert!(last < total, "le dernier bloc doit commencer avant la fin");
        let last_len = total - last;
        assert!(
            (1..=CHUNK).contains(&last_len),
            "longueur du dernier bloc invalide pour {total}: {last_len}"
        );
        assert_eq!(chunk_at(total, last), Some((last, last_len as u32)));
        assert_eq!(chunk_at(total, total), None);
        assert_eq!(last.checked_add(last_len), Some(total));

        // pas de debordement dans le calcul du nombre total de blocs
        assert!(count.checked_mul(CHUNK).is_none() || count * CHUNK >= total);
    }

    // verification explicite aux frontieres symboliques demandees
    for total in [1u64 << 32, 1u64 << 35, u64::MAX - 1] {
        let around = total.saturating_sub(1);
        let (start, len) = chunk_at(total, around).expect("dernier octet dans un bloc");
        assert_eq!(start + len as u64, total);
        assert!(len > 0 && len as u64 <= CHUNK);
    }

    // a 2^32 et 2^35, les bornes de blocs restent exactes en u64
    for boundary in [1u64 << 32, 1u64 << 35] {
        let (start, len) = chunk_at(boundary + 1, boundary).unwrap();
        assert_eq!(start, boundary);
        assert_eq!(len, 1);
    }

    // progression par blocs a travers 2^32, 2^35 et u64::MAX - 1 : aucun
    // retour a zero, aucun debordement et la derniere etape atteint la taille
    for size in [1u64 << 32, 1u64 << 35, u64::MAX - 1] {
        let mut pos = size - 2 * CHUNK - 7;
        let mut steps = 0u64;
        while pos < size {
            let len = (size - pos).min(CHUNK);
            let next = advance_progress(pos, len)
                .expect("la progression ne doit pas deborder avant la fin");
            assert!(next > pos, "la progression doit toujours avancer");
            pos = next;
            steps += 1;
        }
        assert_eq!(pos, size, "la progression doit finir exactement a {size}");
        assert_eq!(steps, 3, "deux blocs complets puis le reliquat de 7 octets");
        assert!(pos >= 1u64 << 32);
    }
}

#[test]
fn should_serialiser_les_tailles_u64_sans_troncature() {
    for size in [1u64 << 32, 1u64 << 35, u64::MAX - 1] {
        let metadata = Metadata {
            transfer_id: "large".into(),
            rel_path: "enorme.bin".into(),
            size,
            is_dir: false,
            modified_secs: None,
        };
        let raw = serde_json::to_vec(&metadata).unwrap();
        let parsed: Metadata = serde_json::from_slice(&raw).unwrap();
        assert_eq!(parsed.size, size, "la taille metadata doit rester u64");

        let header = BatchHeader {
            transfer_id: "large".into(),
            total_bytes: size,
            sender: "test".into(),
            files: vec!["enorme.bin".into()],
        };
        let raw = serde_json::to_vec(&header).unwrap();
        let parsed: BatchHeader = serde_json::from_slice(&raw).unwrap();
        assert_eq!(
            parsed.total_bytes, size,
            "le total du lot doit rester u64 pour {size}"
        );
    }
}

#[test]
fn should_avancer_la_progression_en_u64_aux_frontieres() {
    let offset = (1u64 << 35) - 17;
    let total = (1u64 << 35) + 123;
    let mut progress = offset;

    while progress < total {
        let len = (total - progress).min(CHUNK);
        let next = advance_progress(progress, len)
            .expect("la progression ne doit pas deborder avant la fin");
        assert!(next > progress);
        progress = next;
    }
    assert_eq!(progress, total);
    assert!(progress > 1u64 << 32);

    // compteur atomique : aucun retour a zero autour de 2^32
    let counter = AtomicU64::new((1u64 << 32) - 2);
    for _ in 0..4 {
        counter.fetch_add(1, Ordering::Relaxed);
    }
    assert_eq!(counter.load(Ordering::Relaxed), (1u64 << 32) + 2);

    // u64::MAX - 1 peut encore recevoir un octet, mais pas deux
    assert_eq!(advance_progress(u64::MAX - 1, 1), Some(u64::MAX));
    assert_eq!(advance_progress(u64::MAX - 1, 2), None);

    // controle des bornes de fin de fichier (meme logique que le recepteur)
    for size in [1u64 << 32, 1u64 << 35, u64::MAX - 1] {
        let (start, len) = chunk_at(size, size - 1).unwrap();
        assert!(start.checked_add(len as u64).unwrap() <= size);
        assert_eq!(start + len as u64, size);
    }
}

/// lecteur virtuel : aucun fichier, les octets sont derives de la position
/// absolue pour etre identiques des deux cotes et detecter tout decalage
struct VirtualReader {
    pos: u64,
    total: u64,
}

impl VirtualReader {
    fn new(offset: u64, total: u64) -> Self {
        Self { pos: offset, total }
    }

    fn read_next(&mut self, buf: &mut [u8]) -> usize {
        if self.pos >= self.total {
            return 0;
        }
        let n = ((self.total - self.pos).min(buf.len() as u64)) as usize;
        let mut state = self.pos.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5_5A5A_C3C3_3C3C;
        for byte in &mut buf[..n] {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            *byte = (state >> 24) as u8;
        }
        self.pos += n as u64;
        n
    }
}

async fn run_virtual_loopback(total: u64, offset: u64, transfer_id: &str) {
    let expected_id = transfer_id.to_string();
    // je retente quelques instants si un autre processus de test occupe encore
    // brievement le port UDP fixe du recepteur
    let mut server_ep = None;
    for _ in 0..100 {
        match make_server_endpoint().await {
            Ok(ep) => {
                server_ep = Some(ep);
                break;
            }
            Err(e) => {
                let _ = e;
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    }
    let server_ep = server_ep.expect("port recepteur disponible pour le loopback");
    let server = tokio::spawn(async move {
        let connection = server_ep
            .accept()
            .await
            .expect("connexion entrante")
            .await
            .expect("handshake serveur");

        // lot
        let (mut batch_send, mut batch_recv) = connection.accept_bi().await.unwrap();
        let header: BatchHeader = read_json_line(&mut batch_recv).await.unwrap();
        assert_eq!(header.transfer_id, expected_id);
        assert_eq!(header.total_bytes, total, "le total du lot doit rester u64");
        batch_send.write_all(&[ACK]).await.unwrap();
        batch_send.finish().unwrap();

        // fichier virtuel
        let (mut send, mut recv) = connection.accept_bi().await.unwrap();
        let metadata: Metadata = read_json_line(&mut recv).await.unwrap();
        assert_eq!(metadata.size, total, "la taille du fichier doit rester u64");

        let mut ack = [0u8; 9];
        ack[0] = ACK;
        ack[1..].copy_from_slice(&offset.to_be_bytes());
        send.write_all(&ack).await.unwrap();

        let mut hasher = DefaultHasher::new();
        let mut received = offset;
        let mut blocks = 0u64;
        while received < total {
            let mut len_buf = [0u8; 4];
            recv.read_exact(&mut len_buf).await.unwrap();
            let len = u32::from_be_bytes(len_buf) as u64;
            assert!(len > 0 && len <= CHUNK, "bloc invalide : {len}");
            let end = received
                .checked_add(len)
                .expect("position de bloc sans debordement");
            assert!(end <= total, "bloc au-dela de la taille annoncee");

            let mut data = vec![0u8; len as usize];
            recv.read_exact(&mut data).await.unwrap();
            hasher.write(&data);
            received = end;
            blocks += 1;
        }
        assert!(blocks > 0);

        let mut complete = [0u8; 1];
        recv.read_exact(&mut complete).await.unwrap();
        assert_eq!(complete[0], COMPLETE, "marqueur COMPLETE attendu");
        send.write_all(&[ACK]).await.unwrap();
        send.finish().unwrap();

        let _ = connection.closed().await;
        server_ep.close(0u32.into(), b"fin");
        server_ep.wait_idle().await;
        (received, hasher.finish(), blocks)
    });

    let endpoint = make_client_endpoint(None).unwrap();
    let connection = endpoint
        .connect("127.0.0.1:58200".parse().unwrap(), "localhost")
        .unwrap()
        .await
        .expect("connexion loopback");

    let (mut batch_send, mut batch_recv) = connection.open_bi().await.unwrap();
    write_json_line(
        &mut batch_send,
        &BatchHeader {
            transfer_id: transfer_id.to_string(),
            total_bytes: total,
            sender: "virtual-sender".into(),
            files: vec!["virtuel.bin".into()],
        },
    )
    .await
    .unwrap();
    let mut decision = [0u8; 1];
    batch_recv.read_exact(&mut decision).await.unwrap();
    assert_eq!(decision[0], ACK);
    batch_send.finish().unwrap();

    let (mut send, mut recv) = connection.open_bi().await.unwrap();
    write_json_line(
        &mut send,
        &Metadata {
            transfer_id: transfer_id.to_string(),
            rel_path: "virtuel.bin".into(),
            size: total,
            is_dir: false,
            modified_secs: None,
        },
    )
    .await
    .unwrap();
    let mut meta_ack = [0u8; 9];
    recv.read_exact(&mut meta_ack).await.unwrap();
    assert_eq!(meta_ack[0], ACK);
    assert_eq!(
        u64::from_be_bytes(meta_ack[1..].try_into().unwrap()),
        offset,
        "l'offset de reprise u64 doit traverser le fil sans troncature"
    );

    let mut reader = VirtualReader::new(offset, total);
    let mut hasher = DefaultHasher::new();
    let mut progress = offset;
    let mut buf = vec![0u8; CHUNK as usize];
    loop {
        let n = reader.read_next(&mut buf);
        if n == 0 {
            break;
        }
        send.write_all(&(n as u32).to_be_bytes()).await.unwrap();
        send.write_all(&buf[..n]).await.unwrap();
        hasher.write(&buf[..n]);
        progress = progress.checked_add(n as u64).unwrap();
        assert!(progress <= total);
    }
    assert_eq!(progress, total);
    send.write_all(&[COMPLETE]).await.unwrap();
    let mut final_ack = [0u8; 1];
    recv.read_exact(&mut final_ack).await.unwrap();
    assert_eq!(final_ack[0], ACK);
    send.finish().unwrap();

    connection.close(0u32.into(), b"fin");
    endpoint.wait_idle().await;

    let (received, receiver_hash, blocks) = server.await.expect("serveur virtuel");
    assert_eq!(
        received, total,
        "le recepteur virtuel doit atteindre la taille u64 complete"
    );
    assert_eq!(
        hasher.finish(),
        receiver_hash,
        "l'empreinte de l'emetteur et du recepteur doit etre identique"
    );
    assert_eq!(progress, received);
    assert!(blocks > 0 && progress > 1u64 << 35);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_transferer_virtuellement_au_dela_de_32_gio_et_comparer_le_hash() {
    let _guard = PORT_LOCK.lock().await;

    // fichier logique de plus de 33 Gio, repris a un offset au-dela de 32 Gio :
    // seuls quelques Mio traversent le loopback, mais toute l'arithmetique
    // (taille, offset, progression, decoupage) reste en u64
    const TAIL: u64 = 3 * CHUNK + 17;
    const TOTAL: u64 = 33 * GIB + 123;
    const OFFSET: u64 = TOTAL - TAIL;

    const {
        assert!(TOTAL > 32 * GIB);
    }
    const {
        assert!(OFFSET > 1u64 << 35);
    }

    run_virtual_loopback(TOTAL, OFFSET, "large-virtuel").await;
}

/// empreinte en flux d'un fichier, sans le charger en memoire
fn hash_file(path: &Path) -> u64 {
    let mut file = std::fs::File::open(path).expect("ouverture pour le hash");
    let mut hasher = DefaultHasher::new();
    let mut buf = vec![0u8; CHUNK as usize];
    loop {
        let n = file.read(&mut buf).expect("lecture pour le hash");
        if n == 0 {
            break;
        }
        hasher.write(&buf[..n]);
    }
    hasher.finish()
}

/// repertoire temporaire sur /var/tmp pour eviter un /tmp en tmpfs trop petit
fn sparse_temp_dir(prefix: &str) -> tempfile::TempDir {
    let name = format!("toole_{prefix}_");
    tempfile::Builder::new()
        .prefix(&name)
        .tempdir_in("/var/tmp")
        .or_else(|_| tempfile::Builder::new().prefix(&name).tempdir())
        .expect("repertoire temporaire")
}

fn sparse_file(path: PathBuf, size: u64, markers: &[(u64, u8)]) -> PathBuf {
    use std::io::{Seek, SeekFrom, Write};
    let mut file = std::fs::File::create(&path).expect("creation fichier creux");
    file.set_len(size).expect("reservation taille creuse");
    for (position, byte) in markers {
        file.seek(SeekFrom::Start(*position)).unwrap();
        file.write_all(&[*byte]).unwrap();
    }
    file.flush().unwrap();
    path
}

fn check_markers(path: &Path, markers: &[(u64, u8)]) {
    use std::io::{Seek, SeekFrom};
    let mut file = std::fs::File::open(path).expect("ouverture fichier recu");
    for (position, expected) in markers {
        file.seek(SeekFrom::Start(*position)).unwrap();
        let mut byte = [0u8; 1];
        file.read_exact(&mut byte).unwrap();
        assert_eq!(byte[0], *expected, "marqueur a {position}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "ecrit 33 Gio sur disque : lancer avec cargo test --test large_transfer -- --ignored"]
async fn should_transferer_un_fichier_reel_de_33_gio_en_loopback() {
    let _guard = PORT_LOCK.lock().await;

    const TOTAL: u64 = 33 * GIB;
    const MARKERS: &[(u64, u8)] = &[(0, 0x11), (TOTAL / 2, 0x22), (TOTAL - 1, 0x33)];

    let dir = sparse_temp_dir("large-disk");
    let src = sparse_file(dir.path().join("enorme.bin"), TOTAL, MARKERS);
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();

    let ui = Arc::new(MockUI::new());
    let stop = shared_stop();
    let (recv_task, _decisions, _registry) =
        start_receiver_task(ui.clone(), dest.clone(), stop.clone());
    wait_for_log(&ui, "Recepteur en ecoute", Duration::from_secs(5)).await;

    start_sender(
        ui.clone(),
        "large-disk".into(),
        vec![src.clone()],
        "127.0.0.1:58200".parse().unwrap(),
        "test-large-disk".into(),
        shared_stop(),
    )
    .await
    .unwrap();
    wait_until(
        || ui.is_completed("large-disk"),
        Duration::from_secs(1800),
        "la fin du transfert reel de 33 Gio",
    )
    .await;

    stop.store(true, Ordering::Relaxed);
    let _ = recv_task.await;

    let final_path = dest.join("enorme.bin");
    assert_eq!(std::fs::metadata(&final_path).unwrap().len(), TOTAL);
    check_markers(&final_path, MARKERS);
    assert_eq!(
        hash_file(&src),
        hash_file(&final_path),
        "les empreintes source et destination doivent etre identiques"
    );
}
