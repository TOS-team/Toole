use crate::transfer::{
    collect_entries, io_err, make_client_endpoint, send_entry, write_json_line, BatchHeader, ACK,
    CLOSE_CANCEL, CLOSE_OK, DECISION_TIMEOUT, REFUSE,
};
use crate::{ToolError, UI};
use std::collections::HashSet;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::fs;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

/// je ferme la connexion avec le code d'annulation si `start_sender` est
/// abandonné (annulation depuis l'interface via `abort`) : sans cette garde,
/// aucun CLOSE_CANCEL n'est envoyé et le récepteur attend indéfiniment
struct CancelGuard {
    connection: quinn::Connection,
    armed: bool,
}

impl Drop for CancelGuard {
    fn drop(&mut self) {
        if self.armed {
            self.connection.close(CLOSE_CANCEL.into(), b"annulation");
        }
    }
}

pub async fn start_sender(
    ui: Arc<dyn UI>,
    transfer_id: String,
    paths: Vec<PathBuf>,
    peer_addr: SocketAddr,
    peer_id: String,
    stop: Arc<AtomicBool>,
) -> Result<(), ToolError> {
    resume_sender(
        ui,
        transfer_id,
        paths,
        peer_addr,
        peer_id,
        stop,
        HashSet::new(),
    )
    .await
}

/// variante de `start_sender` pour reprendre un lot interrompu : `skip`
/// contient les chemins source déjà acquittés par le récepteur. Je ne les
/// renvoie pas, sinon il les rangerait en double (`nom (1).ext`). Le fichier
/// coupé en route, lui, repart de l'offset de son `.part`.
pub async fn resume_sender(
    ui: Arc<dyn UI>,
    transfer_id: String,
    paths: Vec<PathBuf>,
    peer_addr: SocketAddr,
    peer_id: String,
    stop: Arc<AtomicBool>,
    skip: HashSet<String>,
) -> Result<(), ToolError> {
    let mut entries = Vec::new();
    for path in &paths {
        collect_entries(path, path, &mut entries).await?;
    }

    // je compare les chemins source et non les chemins relatifs : deux
    // fichiers choisis dans des dossiers différents peuvent porter le même nom
    let mut total_bytes: u64 = 0;
    let mut skipped_bytes: u64 = 0;
    let mut todo = Vec::new();
    for entry in entries {
        let size = if entry.2 {
            0
        } else {
            fs::metadata(&entry.0).await?.len()
        };
        if skip.contains(entry.0.to_string_lossy().as_ref()) {
            skipped_bytes += size;
        } else {
            total_bytes += size;
            todo.push(entry);
        }
    }
    let entries = todo;
    if entries.is_empty() && !skip.is_empty() {
        // tout était déjà arrivé : je n'ai rien à demander au récepteur
        ui.transfert_completed(&transfer_id);
        return Ok(());
    }

    // je vérifie l'identité du pair au handshake : l'empreinte attendue vient
    // de l'épingle (premier contact = aucune, j'épingle après coup)
    let expected = crate::file_certif::pin_for(&peer_id);
    let endpoint = make_client_endpoint(expected.as_deref())?;
    let connecting = endpoint.connect(peer_addr, "localhost").map_err(io_err)?;
    let connection = connecting.await?;
    let mut close_guard = CancelGuard {
        connection: connection.clone(),
        armed: true,
    };
    ui.log(&format!("Connecte a {peer_addr}"));

    // handshake réussi : au premier contact j'épingle l'empreinte du
    // certificat reçu (TOFU). Si une épingle existait mais ne correspondait
    // pas, le handshake aurait déjà échoué à l'étape ci-dessus
    if let Some(fp) = crate::file_certif::peer_fingerprint(&connection) {
        if crate::file_certif::pin_for(&peer_id) != Some(fp.clone()) {
            match crate::file_certif::save_pin(&peer_id, &fp) {
                Ok(()) => ui.log(&format!("Empreinte du pair {peer_id} epinglee ({fp})")),
                Err(e) => ui.log(&format!("epingle impossible: {e}")),
            }
        }
    }

    let files: Vec<String> = entries
        .iter()
        .map(|(_abs, rel, _is_dir)| rel.clone())
        .collect();

    // en-tête de lot : le récepteur doit connaître le transfer_id, le total et
    // la liste des fichiers à l'avance, pour afficher la demande d'acceptation
    // puis la même progression globale que nous dès le premier fichier
    if !entries.is_empty() {
        let (mut header_send, mut header_recv) = connection.open_bi().await.map_err(io_err)?;
        let header = BatchHeader {
            transfer_id: transfer_id.clone(),
            total_bytes,
            sender: crate::utils::device_id(),
            files: files.clone(),
        };
        write_json_line(&mut header_send, &header).await?;

        // j'attends la décision du destinataire (accepter / refuser), en
        // surveillant l'annulation utilisateur pendant l'attente
        let mut decision = [0u8; 1];
        // je laisse 5 s de plus que le récepteur : un clic « accepter » à la
        // limite de ses 30 s doit encore arriver avant que j'abandonne
        let deadline = Instant::now() + DECISION_TIMEOUT + Duration::from_secs(5);
        let decision_result = loop {
            if stop.load(Ordering::Relaxed) {
                close_guard.armed = false;
                connection.close(CLOSE_CANCEL.into(), b"annulation utilisateur");
                endpoint.wait_idle().await;
                ui.transfert_cancel(&transfer_id);
                return Ok(());
            }
            if Instant::now() >= deadline {
                break Err(io_err("le destinataire n'a pas repondu"));
            }
            match tokio::time::timeout(
                Duration::from_millis(100),
                header_recv.read_exact(&mut decision),
            )
            .await
            {
                Ok(Ok(())) => break Ok(()),
                Ok(Err(e)) => break Err(crate::transfer::quinn_to_err(e)),
                Err(_) => continue,
            }
        };

        match decision_result {
            Ok(()) if decision[0] == ACK => {
                header_send.finish()?;
            }
            Ok(()) if decision[0] == REFUSE => {
                close_guard.armed = false;
                connection.close(CLOSE_CANCEL.into(), b"transfert refuse");
                endpoint.wait_idle().await;
                ui.transfert_refused(&transfer_id);
                return Ok(());
            }
            Ok(()) => {
                close_guard.armed = false;
                connection.close(CLOSE_CANCEL.into(), b"reponse invalide");
                endpoint.wait_idle().await;
                ui.transfert_error(&transfer_id, &io_err("reponse invalide du destinataire"));
                return Ok(());
            }
            Err(ToolError::RemoteCancel) => {
                // le destinataire a annulé pendant l'attente
                close_guard.armed = false;
                connection.close(CLOSE_CANCEL.into(), b"annule par le destinataire");
                endpoint.wait_idle().await;
                ui.transfert_cancel(&transfer_id);
                return Ok(());
            }
            Err(e) => {
                close_guard.armed = false;
                connection.close(CLOSE_CANCEL.into(), b"pas de reponse");
                endpoint.wait_idle().await;
                ui.transfert_error(&transfer_id, &e);
                return Ok(());
            }
        }
    }

    // une fois la décision acceptée, j'affiche la barre de progression du lot
    ui.show_progress_bar(&transfer_id);
    // la progression affichée couvre le lot entier : les fichiers déjà arrivés
    // comptent, sinon la barre reculerait au moment de la reprise
    let shown_total = total_bytes + skipped_bytes;
    let bytes_sent_counter = Arc::new(AtomicU64::new(skipped_bytes));

    // on envoie au maximum 2 fichiers en parallele pour ne pas saturer la liaison
    let semaphore = Arc::new(Semaphore::new(2));

    // JoinSet plutôt que Vec<JoinHandle> : quand `start_sender` est abandonné
    // (annulation UI), le JoinSet est détruit et ses tâches enfants aussi,
    // alors qu'abandonner un JoinHandle laissait les envois en cours vivants
    let mut tasks = JoinSet::new();
    for (abs_path, rel_path, is_dir) in entries {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let connection = connection.clone();
        let stop = stop.clone();
        let ui = ui.clone();
        let transfer_id = transfer_id.clone();
        let bytes_sent_counter = bytes_sent_counter.clone();
        let permit = semaphore.clone();

        tasks.spawn(async move {
            let _guard = permit.acquire().await;
            let source = abs_path.to_string_lossy().to_string();
            send_entry(
                connection,
                abs_path,
                rel_path,
                is_dir,
                stop,
                ui.clone(),
                transfer_id.clone(),
                shown_total,
                bytes_sent_counter,
            )
            .await?;
            ui.transfert_file_done(&transfer_id, &source);
            Ok(())
        });
    }

    let mut had_error = false;
    let mut remote_cancelled = false;
    // je surveille aussi le drapeau d'arrêt pendant l'attente : dès qu'il est
    // levé, je ferme la connexion (ce qui débloque les write_all bloqués en
    // contre-pression) puis j'abandonne les enfants
    loop {
        if tasks.is_empty() {
            break;
        }
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_millis(100)) => {
                if stop.load(Ordering::Relaxed) {
                    close_guard.armed = false;
                    connection.close(CLOSE_CANCEL.into(), b"annulation");
                    tasks.abort_all();
                    break;
                }
            }
            joined = tasks.join_next() => {
                match joined {
                    Some(Ok(Ok(()))) => {}
                    Some(Ok(Err(e))) => {
                        eprintln!("Erreur d'envoi: {e}");
                        if matches!(e, ToolError::RemoteCancel) {
                            remote_cancelled = true;
                        } else {
                            had_error = true;
                        }
                    }
                    Some(Err(e)) => {
                        // une tâche qui panique ne doit pas sortir en `?` sans
                        // fermer la connexion ni prévenir l'interface
                        eprintln!("Tache d'envoi interrompue: {e}");
                        had_error = true;
                    }
                    None => break,
                }
            }
        }
    }

    // je draine les tâches interrompues pour laisser leurs gardes s'exécuter
    while tasks.join_next().await.is_some() {}

    if stop.load(Ordering::Relaxed) || remote_cancelled {
        close_guard.armed = false;
        connection.close(CLOSE_CANCEL.into(), b"annulation");
        endpoint.wait_idle().await;
        ui.transfert_cancel(&transfer_id);
    } else if had_error {
        // je ferme avec CLOSE_OK et non CLOSE_CANCEL : le récepteur distingue
        // une annulation (CLOSE_CANCEL/reset → transfert_cancel) d'un échec
        // (autre code → transfert_error). Ici c'est bien un échec, pas une
        // annulation ; le contrôle de complétude `done < expected` côté
        // récepteur confirme la perte de données.
        close_guard.armed = false;
        connection.close(CLOSE_OK.into(), b"erreur");
        endpoint.wait_idle().await;
        ui.transfert_error(&transfer_id, &io_err("un ou plusieurs fichiers ont echoue"));
    } else {
        close_guard.armed = false;
        connection.close(CLOSE_OK.into(), b"transfert termine");
        endpoint.wait_idle().await;
        ui.transfert_completed(&transfer_id);
    }

    Ok(())
}
