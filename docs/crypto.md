# Chiffrement et intégrité — Toolé

## Objectifs

Le système doit protéger contre :
- l'interception des données (confidentialité)
- la modification des fichiers (intégrité)
- les connexions non autorisées (authentification)
- la corruption accidentelle des transferts

---

## QUIC + TLS 1.3 — Chiffrement intégré

Le transfert utilise **QUIC via Quinn**. QUIC intègre **TLS 1.3 nativement** :
- **Chiffrement** : toutes les données sont chiffrées, aucun paquet en clair sur le réseau
- **Authentification** : handshake TLS 1.3 automatique à l'établissement de la connexion
- **Intégrité par paquet** : chaque paquet QUIC est authentifié (aucune modification possible en transit)
- **Perfect Forward Secrecy (PFS)** : même si une clé privée est compromise ultérieurement, les sessions passées restent protégées
- **Multiplexage sécurisé** : chaque stream QUIC est indépendamment chiffré

### Fonctionnement

1. Un pair agit comme **serveur QUIC** (écoute sur le port 58200)
2. L'autre pair initie une **connexion QUIC** (handshake TLS 1.3 automatique)
3. Aucune intervention utilisateur requise pour le chiffrement
4. Le certificat est auto-signé (ECDSA P-256), généré au premier lancement puis conservé avec sa clé dans le dossier de données de l'application

### Empreintes (confiance au premier contact)

- Au premier envoi vers un appareil, l'émetteur mémorise l'empreinte de son certificat dans `pins.json`.
- Aux envois suivants, une empreinte différente fait échouer la connexion.
- Seul le récepteur est authentifié : il ne vérifie pas l'identité de l'émetteur, d'où l'acceptation explicite de chaque demande.

### Vérification d'intégrité

**Par QUIC/TLS uniquement — pas de SHA-256 applicatif**
- Chaque paquet QUIC est authentifié et chiffré par TLS 1.3 : toute modification en transit est détectée et rejetée
- Le contrôle de congestion et le renvoi de QUIC garantissent la transmission complète des données
- Un SHA-256 applicatif a été retiré pour la performance (bench loopback : ~346 Mo/s vs ~190 avec hash) — QUIC suffit pour le réseau local

---

## Modèle de menace

| Attaque | Protégé par | Niveau |
|---|---|---|
| Interception passive (écoute) | QUIC + TLS 1.3 | ✅ Fort |
| Modification d'un paquet | QUIC (authentification paquet) | ✅ Fort |
| Modification d'un fichier | QUIC/TLS 1.3 (intégrité paquet) | ✅ Fort |
| Connexion non autorisée | Acceptation explicite par le destinataire | Partiel (émetteur non authentifié) |
| MITM actif | TLS 1.3 + empreinte mémorisée | Partiel (pas au premier contact) |
| Corruption réseau | QUIC (contrôle congestion + renvoi automatique) | ✅ Fort |
| Reverse du fichier reçu sur disque | ❌ Non traité (hors scope V1) | — |

---

## Notes V1

- Les fichiers reçus sont stockés en clair sur le disque (pas de chiffrement au repos)
- Pas de révocation de certificat
- L'empreinte est mémorisée automatiquement, sans validation par l'utilisateur
- Les certificats auto-signés suffisent pour un réseau local de confiance

---

> [Protocole réseau](protocol.md) | Lire ensuite : [Roadmap](roadmap.md)
