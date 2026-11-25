// tests de robustesse du framing face à un émetteur mal formé
//
// je vérifie que le récepteur refuse un bloc de taille aberrante ou qui dépasse
// la taille annoncée dans les métadonnées, sans allouer la taille demandée et
// sans jamais exposer de fichier final.

use std::sync::Arc;
use std::time::Duration;

use toole_core::transfer::{make_client_endpoint, write_json_line, BatchHeader, Metadata, ACK};
use toole_tests::common::{
    shared_stop, start_receiver_task, temp_dir, wait_for_error, wait_for_log, MockUI,
};

async fn prepare_file_stream(
    transfer_id: &str,
    declared_size: u64,
) -> (quinn::Endpoint, quinn::SendStream, quinn::RecvStream) {
    let endpoint = make_client_endpoint(None).unwrap();
    let connection = endpoint
        .connect("127.0.0.1:58200".parse().unwrap(), "localhost")
        .unwrap()
        .await
        .unwrap();

    // flux d'en-tête : le récepteur répond ACK (auto-accept dans les tests)
    let (mut hs, mut hr) = connection.open_bi().await.unwrap();
    write_json_line(
        &mut hs,
        &BatchHeader {
            transfer_id: transfer_id.into(),
            total_bytes: declared_size,
            sender: "malformed-test".into(),
            files: vec!["malforme.bin".into()],
        },
    )
    .await
    .unwrap();
    let mut decision = [0u8; 1];
    hr.read_exact(&mut decision).await.unwrap();
    assert_eq!(decision[0], ACK);
    hs.finish().unwrap();

    // flux du fichier : métadonnées puis réponse statut + offset
    let (mut send, mut recv) = connection.open_bi().await.unwrap();
    write_json_line(
        &mut send,
        &Metadata {
            transfer_id: transfer_id.into(),
            rel_path: "malforme.bin".into(),
            size: declared_size,
            is_dir: false,
            modified_secs: None,
        },
    )
    .await
    .unwrap();
    let mut meta_ack = [0u8; 9];
    recv.read_exact(&mut meta_ack).await.unwrap();
    assert_eq!(meta_ack[0], ACK);

    (endpoint, send, recv)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_refuser_un_bloc_plus_gros_que_chunk_size() {
    let _guard = toole_tests::common::PORT_LOCK.lock().await;

    let dir = temp_dir("malformed-len");
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();

    let ui = Arc::new(MockUI::new());
    let stop = shared_stop();
    let (recv_task, _decisions, _registry) =
        start_receiver_task(ui.clone(), dest.clone(), stop.clone());
    wait_for_log(&ui, "Recepteur en ecoute", Duration::from_secs(5)).await;

    let (endpoint, mut send, _recv) = prepare_file_stream("malformed-len", 10).await;

    // 2 Mio : au-delà du maximum d'un bloc (1 Mio), sans envoyer les données
    send.write_all(&(2 * 1024 * 1024u32).to_be_bytes())
        .await
        .unwrap();

    // je ferme la connexion pour que le récepteur conclue le transfert et
    // remonte l'erreur à l'interface (il agrège les erreurs de flux)
    endpoint.close(0u32.into(), b"fin de test");
    wait_for_error(&ui, Duration::from_secs(5)).await;
    assert!(
        !dest.join("malforme.bin").exists(),
        "aucun fichier final ne doit apparaître pour un bloc invalide"
    );

    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    drop(endpoint);
    let _ = recv_task.await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn should_refuser_un_bloc_au_dela_de_la_taille_annoncee() {
    let _guard = toole_tests::common::PORT_LOCK.lock().await;

    let dir = temp_dir("malformed-overflow");
    let dest = dir.path().join("dest");
    std::fs::create_dir_all(&dest).unwrap();

    let ui = Arc::new(MockUI::new());
    let stop = shared_stop();
    let (recv_task, _decisions, _registry) =
        start_receiver_task(ui.clone(), dest.clone(), stop.clone());
    wait_for_log(&ui, "Recepteur en ecoute", Duration::from_secs(5)).await;

    let (endpoint, mut send, _recv) = prepare_file_stream("malformed-overflow", 10).await;

    // 20 octets annoncés alors que la métadonnée n'en promet que 10
    send.write_all(&20u32.to_be_bytes()).await.unwrap();
    send.write_all(&[0xABu8; 20]).await.unwrap();

    endpoint.close(0u32.into(), b"fin de test");
    wait_for_error(&ui, Duration::from_secs(5)).await;
    assert!(
        !dest.join("malforme.bin").exists(),
        "aucun fichier final ne doit apparaître si l'émetteur dépasse la taille"
    );

    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    drop(endpoint);
    let _ = recv_task.await;
}
