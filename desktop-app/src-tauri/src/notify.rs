// notifications système : je préviens l'utilisateur d'une demande entrante, de
// la fin ou de l'échec d'un transfert, mais seulement quand la fenêtre n'est
// pas au premier plan (sinon l'interface le montre déjà).
//
// je les envoie depuis Rust et non depuis l'interface : une webview réduite
// peut être mise en veille, alors qu'une demande expire au bout de 30 s.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{Manager, UserAttentionType, WebviewWindow};
use tauri_plugin_notification::NotificationExt;

/// longueur maximale d'un nom affiché : il vient du réseau, je le borne
const MAX_NAME: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Sent,
    Received,
}

/// ce que je retiens d'un transfert pour en parler une fois fini : les
/// événements de fin ne portent que son identifiant
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub direction: Direction,
    pub first: String,
    pub count: usize,
}

impl Batch {
    pub fn new(direction: Direction, files: &[String]) -> Self {
        Batch {
            direction,
            first: files.first().map(|f| short_name(f)).unwrap_or_default(),
            count: files.len(),
        }
    }

    /// « rapport.pdf », ou « rapport.pdf et 2 autres »
    fn label(&self) -> String {
        match self.count {
            0 => "un transfert".to_string(),
            1 => self.first.clone(),
            2 => format!("{} et 1 autre", self.first),
            n => format!("{} et {} autres", self.first, n - 1),
        }
    }
}

pub struct NotifyState {
    enabled: AtomicBool,
    batches: Mutex<HashMap<String, Batch>>,
}

impl NotifyState {
    pub fn new() -> Self {
        NotifyState {
            enabled: AtomicBool::new(true),
            batches: Mutex::new(HashMap::new()),
        }
    }

    pub fn set_enabled(&self, v: bool) {
        self.enabled.store(v, Ordering::Relaxed);
    }

    pub fn remember(&self, transfer_id: &str, batch: Batch) {
        self.batches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(transfer_id.to_string(), batch);
    }

    /// je rends le lot en l'oubliant : un transfert n'est annoncé qu'une fois
    pub fn forget(&self, transfer_id: &str) -> Option<Batch> {
        self.batches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(transfer_id)
    }
}

impl Default for NotifyState {
    fn default() -> Self {
        Self::new()
    }
}

/// je garde le dernier composant d'un chemin, sans caractère de contrôle
fn short_name(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let clean: String = name.chars().filter(|c| !c.is_control()).collect();
    if clean.chars().count() > MAX_NAME {
        let cut: String = clean.chars().take(MAX_NAME - 1).collect();
        format!("{cut}…")
    } else {
        clean
    }
}

/// même écriture que `formatSize` côté interface : unités décimales, virgule
fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["o", "Ko", "Mo", "Go", "To"];
    let mut value = bytes as f64;
    let mut i = 0;
    while value >= 999.5 && i < UNITS.len() - 1 {
        value /= 1000.0;
        i += 1;
    }
    let text = if i > 0 && value < 9.95 {
        format!("{value:.1}")
            .trim_end_matches(".0")
            .replace('.', ",")
    } else {
        format!("{value:.0}")
    };
    format!("{text} {}", UNITS[i])
}

pub fn incoming_text(sender: &str, files: usize, total_bytes: u64) -> (String, String) {
    let who = match short_name(sender) {
        s if s.is_empty() => "Un appareil".to_string(),
        s => s,
    };
    let what = if files > 1 {
        format!("{files} fichiers")
    } else {
        "1 fichier".to_string()
    };
    (
        "Demande de transfert".to_string(),
        format!(
            "{who} veut vous envoyer {what} ({})",
            format_size(total_bytes)
        ),
    )
}

pub fn done_text(batch: &Batch) -> (String, String) {
    let verb = match batch.direction {
        Direction::Sent => "envoyé",
        Direction::Received => "reçu",
    };
    let plural = if batch.count > 1 { "s" } else { "" };
    (
        "Transfert terminé".to_string(),
        format!("{} {verb}{plural}", batch.label()),
    )
}

pub fn failed_text(batch: &Batch) -> (String, String) {
    let what = match batch.direction {
        Direction::Sent => "L'envoi",
        Direction::Received => "La réception",
    };
    let end = match batch.direction {
        Direction::Sent => "interrompu",
        Direction::Received => "interrompue",
    };
    (
        "Transfert interrompu".to_string(),
        format!("{what} de {} a été {end}", batch.label()),
    )
}

/// sous Linux le corps accepte du balisage : un nom de fichier contenant « & »
/// ou « < » serait mal affiché, voire interprété
fn escape_body(body: &str) -> String {
    if cfg!(target_os = "linux") {
        body.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    } else {
        body.to_string()
    }
}

/// j'affiche la notification si l'option est active et que la fenêtre n'est pas
/// au premier plan. `urgent` fait aussi clignoter l'icône de la barre des tâches.
pub fn show(window: &WebviewWindow, (title, body): (String, String), urgent: bool) {
    let state = window.state::<NotifyState>();
    if !state.enabled.load(Ordering::Relaxed) || window.is_focused().unwrap_or(false) {
        return;
    }
    if urgent {
        let _ = window.request_user_attention(Some(UserAttentionType::Critical));
    }
    let builder = window
        .app_handle()
        .notification()
        .builder()
        .title(title)
        .body(escape_body(&body));
    #[cfg(target_os = "linux")]
    let builder = builder.icon("toole");
    if let Err(e) = builder.show() {
        eprintln!("notification impossible: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn should_annoncer_une_demande() {
        let (title, body) = incoming_text("Pixel-8", 2, 86_000_000);
        assert_eq!(title, "Demande de transfert");
        assert_eq!(body, "Pixel-8 veut vous envoyer 2 fichiers (86 Mo)");
        let (_, body) = incoming_text("", 1, 2_400_000);
        assert_eq!(body, "Un appareil veut vous envoyer 1 fichier (2,4 Mo)");
    }

    #[test]
    fn should_accorder_la_fin_de_transfert() {
        let one = Batch::new(Direction::Received, &names(&["docs/rapport.pdf"]));
        assert_eq!(done_text(&one).1, "rapport.pdf reçu");
        let many = Batch::new(Direction::Sent, &names(&["a.txt", "b.txt", "c.txt"]));
        assert_eq!(done_text(&many).1, "a.txt et 2 autres envoyés");
    }

    #[test]
    fn should_annoncer_un_echec() {
        let batch = Batch::new(Direction::Sent, &names(&["C:\\tmp\\backup.tar"]));
        assert_eq!(
            failed_text(&batch).1,
            "L'envoi de backup.tar a été interrompu"
        );
    }

    #[test]
    fn should_nettoyer_les_noms_venus_du_reseau() {
        assert_eq!(short_name("a\nb\u{7}.txt"), "ab.txt");
        assert_eq!(short_name(&"x".repeat(300)).chars().count(), MAX_NAME);
        if cfg!(target_os = "linux") {
            assert_eq!(escape_body("<b>a & b</b>"), "&lt;b&gt;a &amp; b&lt;/b&gt;");
        }
    }

    #[test]
    fn should_formater_les_tailles_comme_l_interface() {
        assert_eq!(format_size(0), "0 o");
        assert_eq!(format_size(1_500), "1,5 Ko");
        assert_eq!(format_size(999_999), "1 Mo");
        assert_eq!(format_size(184_000_000), "184 Mo");
    }

    #[test]
    fn should_n_annoncer_un_transfert_qu_une_fois() {
        let state = NotifyState::new();
        state.remember("t1", Batch::new(Direction::Sent, &names(&["a"])));
        assert!(state.forget("t1").is_some());
        assert!(state.forget("t1").is_none());
    }
}
