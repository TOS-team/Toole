// analyse des pare-feux système pour l'aide au diagnostic : je détecte
// si un pare-feu est actif et si les ports UDP de Toolé (58199 découverte,
// 58200 réception) sont autorisés. Je ne fais que lire la configuration,
// jamais de modification : l'ouverture des ports se fait à l'installation
// (install.sh / NSIS) et les commandes à exécuter sont affichées à l'UI

use std::net::Ipv4Addr;

pub const DISCOVERY_PORT: u16 = 58199;
pub const RECEIVER_PORT: u16 = 58200;

// état consolidé renvoyé à l'interface
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct FirewallStatus {
    pub os: String,
    pub active: bool,
    pub ports_open: bool,
    pub commands: Vec<String>,
}

// je déduis l'adresse du groupe multicast... non, rien ici : ce module est
// uniquement de la lecture de configuration. Je garde la structure minimale.

// je parse la sortie de `ufw status` : je vérifie que le pare-feu est actif
// et que les règles 58199/udp et 58200/udp sont présentes. La sortie a ce
// format (locale anglaise par défaut d'ufw) :
//   Status: active
//   To                         Action      From
//   --                         ------      ----
//   58199/udp                  ALLOW       Anywhere
//   58200/udp                  ALLOW       Anywhere (v6)
pub fn ufw_ports_open(status: &str) -> (bool, bool) {
    let active = status
        .lines()
        .any(|l| l.trim().starts_with("Status: active"));
    let discovery = format!("{DISCOVERY_PORT}/udp");
    let receiver = format!("{RECEIVER_PORT}/udp");
    let mut udp = false;
    let mut tcp = false;
    for l in status.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix(&discovery) {
            udp = rest.trim_start().starts_with("ALLOW");
        } else if let Some(rest) = t.strip_prefix(&receiver) {
            tcp = rest.trim_start().starts_with("ALLOW");
        }
    }
    (active, udp && tcp)
}

// je parse la sortie de `firewall-cmd --list-ports` (format "58199/udp 58200/udp") :
// je renvoie true si les deux ports UDP sont présents
pub fn firewalld_ports_open(ports: &str) -> bool {
    let mut discovery = false;
    let mut receiver = false;
    for p in ports.split_whitespace() {
        if p == format!("{DISCOVERY_PORT}/udp") {
            discovery = true;
        } else if p == format!("{RECEIVER_PORT}/udp") {
            receiver = true;
        }
    }
    discovery && receiver
}

// commandes à proposer à l'utilisateur selon le pare-feu actif (ou l'OS) :
// les ports UDP de Toolé sont 58199 (découverte) et 58200 (réception)
pub fn commands_for(fw: &str) -> Vec<String> {
    match fw {
        "ufw" => vec![
            format!("sudo ufw allow {DISCOVERY_PORT}/udp"),
            format!("sudo ufw allow {RECEIVER_PORT}/udp"),
        ],
        "firewalld" => vec![
            format!("sudo firewall-cmd --permanent --add-port={DISCOVERY_PORT}/udp"),
            format!("sudo firewall-cmd --permanent --add-port={RECEIVER_PORT}/udp"),
            "sudo firewall-cmd --reload".to_string(),
        ],
        "windows" => vec![
            // nom ASCII (encodage NSIS) et profil public inclus : un Wi-Fi
            // domestique est souvent classé « Public » par Windows
            format!(
                "netsh advfirewall firewall add rule name=\"Toole UDP\" dir=in action=allow protocol=UDP localport={DISCOVERY_PORT},{RECEIVER_PORT} profile=private,domain,public"
            ),
        ],
        _ => vec![],
    }
}

// je construis le statut consolidé pour Linux : je combine ufw et firewalld.
// Les deux peuvent coexister mais en pratique un seul est actif ; si aucun
// n'est présent, je considère le pare-feu inactif (pas d'iptables/nftables
// natif suivi ici). Je ne propose que les commandes du pare-feu réellement
// actif : montrer du ufw sur une machine firewalld serait trompeur.
pub fn linux_status(
    ufw_active: bool,
    ufw_open: bool,
    fw_active: bool,
    fw_open: bool,
) -> FirewallStatus {
    let active = ufw_active || fw_active;
    // sans pare-feu actif, les ports sont ouverts par défaut ; sinon je me
    // fie au pare-feu effectivement actif
    let ports_open = if !active {
        true
    } else if ufw_active {
        ufw_open
    } else {
        fw_open
    };
    let commands = if ufw_active {
        commands_for("ufw")
    } else if fw_active {
        commands_for("firewalld")
    } else {
        vec![]
    };
    FirewallStatus {
        os: "linux".to_string(),
        active,
        ports_open,
        commands,
    }
}

// je valide qu'une adresse IPv4 est utilisable pour un pair manuel : je ne
// garde que les adresses unicast routables du LAN privé (RFC 1918) et je
// refuse loopback, multicast et adresses non spécifiées
pub fn is_manual_ipv4_allowed(ip: Ipv4Addr) -> bool {
    if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() {
        return false;
    }
    let octets = ip.octets();
    matches!(
        octets,
        [10, _, _, _] | [172, 16..=31, _, _] | [192, 168, _, _] | [169, 254, _, _]
    )
}
