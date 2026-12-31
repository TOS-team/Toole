# Toolé Android — Architecture Specification

## 1. Principe

L'application Android est une interface au-dessus du moteur Rust `core/`, comme le desktop. Elle ne réécrit ni le réseau, ni la sécurité, ni la reprise.

Le moteur n'est pas modifié pour les besoins du mobile. Les solutions propres à Android sont dans `mobile-app/`. Seule exception : la correction du signalement de refus (voir `08-implementation-plan.md`, étape 0).

## 2. Couches

1. **Interface Flutter :** écrans, navigation, états, messages d'erreur. Aucun protocole réseau.
2. **Pont Rust** (`mobile-app/rust`, via flutter_rust_bridge) : relie Flutter à `core/`.
3. **Moteur `core/` :** découverte, QUIC, TLS 1.3, transfert, reprise, empreintes.
4. **Code Kotlin :** sélecteurs, `content://`, MediaStore, notifications, service de premier plan, MulticastLock.

## 3. Rôle du pont Rust

Le pont implémente le trait `UI` du moteur et transmet ses événements à Flutter. Il ajoute ce que le moteur ne fait pas :

- relance de la découverte et du récepteur après une erreur ;
- file d'attente : trois envois simultanés maximum ;
- dossier privé, nom de l'appareil, ajout par IP ;
- liste des fichiers déjà envoyés, pour la reprise ;
- repérage des fichiers reçus complets à publier.

### Ajout par IP et empreintes

Le moteur mémorise l'empreinte d'un appareil au premier envoi et refuse ensuite tout changement. Un appareil ajouté par IP serait mémorisé par son adresse.

- Lors de l'ajout, le pont demande à l'appareil son vrai identifiant, et garde l'adresse s'il ne répond pas.
- Si l'empreinte a changé, afficher un message clair et un bouton « Faire confiance à nouveau », qui retire l'ancienne empreinte de `pins.json` et relance l'envoi. Ne modifier `pins.json` que lorsqu'aucun envoi n'est en cours.
- Le pont ne reconnaît ce cas que par le texte de l'erreur : un test doit le couvrir.
- Ne jamais accepter une nouvelle empreinte automatiquement.

### Adresse de l'expéditeur

Le moteur ne transmet que le nom, la taille et la liste des fichiers. Le pont retrouve l'adresse IP par le nom parmi les appareils détectés ; sinon seul le nom est affiché.

## 4. Structure de fichiers

```text
Toole/
├── core/                        moteur Rust partagé
├── desktop-app/                 inchangé (Vue + Tauri)
├── mobile-app/
│   ├── pubspec.yaml
│   ├── lib/                     interface Flutter
│   │   ├── main.dart
│   │   ├── app/
│   │   │   ├── theme.dart       couleurs, police Geist, clair et sombre
│   │   │   └── navigation.dart  3 onglets et accès aux paramètres
│   │   ├── screens/
│   │   │   ├── home_screen.dart
│   │   │   ├── transfers_screen.dart
│   │   │   ├── history_screen.dart
│   │   │   └── settings_screen.dart
│   │   ├── widgets/
│   │   │   ├── peer_tile.dart
│   │   │   ├── file_tile.dart
│   │   │   ├── transfer_card.dart
│   │   │   ├── add_sheet.dart        choix fichiers ou dossier
│   │   │   ├── incoming_dialog.dart  demande entrante
│   │   │   └── undo_toast.dart
│   │   ├── state/               mêmes noms que les stores du desktop
│   │   │   ├── peers.dart
│   │   │   ├── files.dart
│   │   │   ├── transfers.dart
│   │   │   └── settings.dart
│   │   ├── platform/            seul accès au code Kotlin
│   │   │   ├── file_picker.dart
│   │   │   ├── downloads.dart
│   │   │   └── background.dart
│   │   └── bridge/              code généré, jamais modifié à la main
│   ├── rust/                    équivalent de desktop-app/src-tauri
│   │   ├── Cargo.toml           dépend de core/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── api.rs           commandes appelées par Flutter
│   │       ├── events.rs        trait UI, événements envoyés à Flutter
│   │       ├── supervisor.rs    relance la découverte et le récepteur
│   │       ├── queue.rs         3 envois simultanés maximum
│   │       ├── identity.rs      dossier privé, nom, empreintes, ajout par IP
│   │       ├── resume.rs        fichiers déjà envoyés, pour la reprise
│   │       └── inbox.rs         fichiers complets prêts à publier
│   ├── android/app/src/main/
│   │   ├── AndroidManifest.xml
│   │   └── kotlin/…/
│   │       ├── MainActivity.kt
│   │       ├── FilePicker.kt        content://
│   │       ├── DownloadsStore.kt    publication dans Download/Toolé
│   │       ├── TransferService.kt   service de premier plan
│   │       └── Notifications.kt
│   ├── assets/fonts/            Geist
│   ├── test/                    tests Flutter
│   └── integration_test/        tests sur téléphone
├── tests/rust/                  tests du moteur, communs aux deux apps
└── docs/mobile/
```

## 5. États d'un transfert

En attente dans la file, en attente d'acceptation, en cours, puis un état final : Terminé, Échec, Annulé ou Refusé. Une coupure réseau est un Échec avec reprise possible.

## 6. Événements

Le pont transmet : appareil découvert, appareil expiré, demande entrante, progression globale et par fichier, fichier terminé, transfert terminé, reçu, refusé, annulé ou en erreur. La vitesse est calculée à partir de la progression.

## 7. Erreurs

Les erreurs internes sont converties en messages compréhensibles : appareil inaccessible, empreinte changée, espace insuffisant, fichier inaccessible, connexion perdue.

## 8. Tests

Tests Rust du moteur et du pont, tests Flutter, tests sur téléphones réels, tests Desktop ↔ Android.

## 9. Règles

- `mobile-app/rust` relie Flutter à `core/` et ne réécrit ni le transfert ni le chiffrement. Seule exception réseau : la question envoyée à un appareil ajouté par IP.
- Les écrans n'appellent jamais Android directement, toujours via `platform/`. iOS pourra ainsi s'ajouter sans réécrire les écrans.
- `mobile-app/rust` s'ajoute aux `members` du `Cargo.toml` racine.
- Pas de logique métier dans les widgets, pas de blocage du thread UI, pas de fichier chargé entièrement en mémoire.
- Toute modification du protocole est documentée.
