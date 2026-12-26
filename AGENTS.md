# Toolé — transfert de fichiers P2P sur réseau local

Toolé détecte les appareils voisins par UDP broadcast et transfère des fichiers par QUIC (TLS 1.3 intégré, sans serveur central). Backend Rust + frontend Vue 3, app Tauri desktop. Commentaires du code et messages de commit en **français**.

## Règles d'or (à lire avant tout)

1. **Hooks `beforeDevCommand`/`beforeBuildCommand`** : Tauri les lance via la shell (`sh -c` sur Unix, `cmd /S /C` sur Windows) avec un `cwd` qui dépend de l'invocation (`tauri-action`/`cargo tauri build` → `desktop-app`, `desktop-app/` → `desktop-app/ui`, `desktop-app/ui/` → `desktop-app/ui`). Ne les repasse jamais en `sh -c '…'`. La seule forme fiable partout est `npm --prefix ui run <script> || npm run <script>` ; un `cd ui` réussit depuis la racine et saute le build quand on est déjà dans `ui/` (cause de l'échec de la release v2.1.0).
2. **La fenêtre est dupliquée volontairement** dans `tauri.conf.json` **et** `tauri.linux.conf.json`, `tauri.macos.conf.json`, `tauri.windows.conf.json`. Toute modif de fenêtre (taille, min, resizable…) doit être répercutée sur **les 4 fichiers** (macOS ajoute `titleBarStyle: "Overlay"` + `hiddenTitle: true`).
3. **ACL Tauri (capabilities)** : tout appel du front à une API/plugin Tauri (window, dialog, process, updater, opener…) doit avoir sa permission dans `capabilities/default.json`, sinon erreur de permission au runtime. Les commandes IPC custom (`#[tauri::command]`) n'en ont pas besoin.
4. **Nouvelle commande Tauri** : ajoute-la dans `desktop-app/src-tauri/src/commands.rs` **et** dans `invoke_handler` de `lib.rs` (`generate_handler!`), sinon l'invoke échoue. Les 14 commandes actuelles y sont toutes listées (dont `get_receiver_port` et `set_notifications`).
5. **Les 3 versions doivent rester identiques** : `desktop-app/src-tauri/tauri.conf.json`, `desktop-app/src-tauri/Cargo.toml`, `desktop-app/ui/package.json` (actuellement 2.1.3). Le job CI `check-versions` compare ces 3 fichiers uniquement — `core` et `tests/rust` restent en 2.0.0, ne les aligne pas inutilement.
6. **Updater** : ne pas toucher `plugins.updater` (pubkey minisign + endpoint GitHub) par mégarde. La release n'existe qu'avec un tag `v*` + secrets `TAURI_SIGNING_PRIVATE_KEY(_PASSWORD)`.
7. **Tests réseau** : ils bindent les ports UDP `58199` (découverte) / `58200` (récepteur) et partagent le `PORT_LOCK` global de `tests/rust/src/common.rs`. Ne retire pas la sérialisation ; les tests de découverte se sautent quand `CI` est défini (`common::is_ci`).
8. **Intégrité** : pas de SHA-256 applicatif — la fiabilité repose sur QUIC/TLS 1.3. Ne réintroduis pas de hash « pour la sécurité » sans le valider.

## Structure

- `core/` — bibliothèque Rust pure (sans Tauri), crate `toole_core`. Modules : `discovery`, `transfer` (framing QUIC, `DecisionBoard`, `UiThrottle`), `sender`, `receiver`, `file_certif`, `firewall`, `utils`, `error`, `lib` (trait `UI` à 13 méthodes, dont `transfert_file_done` vide par défaut, + trait `TransferRegistry`), `main.rs` (démo CLI de la découverte), `examples/bench.rs`.
- `desktop-app/src-tauri/` — crate `app` (lib `app_lib`). `commands.rs` (14 commandes, `AppUI` émet les events `tool://…`), `notify.rs` (notifications système), `lib.rs` (builder, plugins, lancement du récepteur au `setup`), `nsis-hooks.nsh` (règle pare-feu Windows « Toole UDP » à l'install perMachine), `capabilities/default.json`.
- `desktop-app/ui/` — Vue 3 + Pinia + Tailwind v4 + Vite. Stores : `peers`, `files`, `transfers`, `settings`, `updater`, `firewall`, `ui` (page affichée, dialogues, message temporaire). `style.css` porte les classes de composants de la maquette `docs/maquettes-toole.html` ; `motion.ts` + `Rows.vue` animent les listes, `Dialog.vue` est le dialogue commun. `tauri.ts` wrappe `invoke`.
- `tests/rust/` — crate `toole_tests` : tests d'intégration (discovery, firewall, protocol, transfer_*, utils) + `src/common.rs` (MockUI, `PORT_LOCK`).
- `tests/frontend/` — vitest + jsdom ; mocks Tauri via alias dans `vitest.config.ts`, et **importe directement les stores de `desktop-app/ui/src`**.
- `desktop-app/e2e/` — WebDriver (tauri-driver + WebdriverIO) : vraie app WebKitGTK + vrai IPC. `run-e2e.sh` compile `-p app`, lance Vite, exécute wdio, nettoie ; `wdio.conf.ts` gère tauri-driver.
- `docs/` — SRS, PRD, architecture, protocol, crypto, roadmap. `website/` — vitrine + guide Docsify, déployé sur Firebase (projet `toole-site`).

## Commandes

| Commande | Depuis | Rôle |
|---|---|---|
| `cargo test -p toole_tests` | racine | tous les tests d'intégration Rust |
| `cargo test -p toole_tests --test transfer_refuse` | racine | un seul fichier de test |
| `cargo test -p toole_tests --test protocol <filtre>` | racine | un seul test par nom |
| `cargo check -p app` | racine | type-check Rust de l'app Tauri |
| `cargo run -p toole_core` | racine | démo CLI standalone de la découverte |
| `cargo run -p toole_core --example bench -- 512` | racine | bench de la voie de données (Mo) |
| `npm run build` | `desktop-app/ui/` | type-check + build frontend (`vue-tsc --noEmit && vite build`) |
| `npm test` | `tests/frontend/` | tests frontend vitest (`vitest run`) |
| `npx vitest run tests/peers.store.test.ts` | `tests/frontend/` | un seul fichier de test frontend |
| `cargo tauri dev` | `desktop-app/` | lancer l'app en dev (Vite 1420, HMR 1421) |
| `npm run dev` | `desktop-app/ui/` | Vite seul (port 1420) |
| `./run-e2e.sh` | `desktop-app/e2e/` | e2e complet front → backend |

**Ordre d'installation avant les tests frontend** (piège réel) : `npm ci` dans `desktop-app/ui/` **puis** dans `tests/frontend/`. `tests/frontend/vitest.config.ts` alias `vue`/`pinia` vers `desktop-app/ui/node_modules`, et les tests importent les stores depuis `desktop-app/ui/src` : sans les deps de l'UI, vitest ne démarre pas.

**E2E** : prérequis `tauri-driver` (`cargo install tauri-driver --locked`), `WebKitWebDriver` (paquet `webkit2gtk-driver`), un `DISPLAY`/`WAYLAND_DISPLAY`, et `npm ci` dans `desktop-app/e2e/`.

Pas de linter/formatter configuré (ni eslint/prettier, ni rustfmt.toml). Fais au minimum `cargo check -p app` et `npm run build` avant de finir. **Ne commit pas de modif qui casse le build ou les tests.** Évite `cargo test` sans `-p` : ça compile aussi le crate Tauri.

## Conventions

- Commentaires Rust et JS/TS en **français, lowercase, première personne « je … »** (ex. `// je regroupe ici :`). CSS : `/* SECTION */` en majuscules.
- Rust `snake_case`, structs `PascalCase`, constantes `UPPER_SNAKE_CASE`. TS `camelCase` ; composants `.vue` `PascalCase` (TitleBar.vue, HomePage.vue).
- Commits **conventional commits en français** : `feat(core): …`, `fix(ui): …`, `refactor(app): …`, `test: …`, `docs(readme): …`, `bench: …`, `chore: …`.

## Points clés du code à préserver

- **Framing des flux** : `len` u32 BE + data (chunk 1 Mo max, `CHUNK_SIZE`), pas d'ack par chunk (fiabilité QUIC), marqueur `COMPLETE 0x02`, ack final `ACK 0x01`.
- **Handshake / décision** : le 1er flux porte le `BatchHeader` (`{ transfer_id, total_bytes, sender, files }` en JSON + `\n`, `sender`/`files` avec `#[serde(default)]`) ; le récepteur présente la demande puis répond `ACK 0x01` (accepter) ou `REFUSE 0x03` (refuser) avant tout envoi de fichier. Délai de décision : 30 s (`DECISION_TIMEOUT`).
- **Metadata** : `{ transfer_id, rel_path, size, is_dir, modified_secs }` en JSON + `\n` ; la réponse du récepteur fait `1 octet de statut + offset u64 BE`, ce qui permet la reprise.
- **Réception et reprise** : écriture dans `<nom>.part` + sidecar `<nom>.part.meta` (`{size, modified_secs}`), renommage final avec nom libre (`nom (1).ext`) ; une erreur réseau conserve le `.part` pour reprendre à l'offset, une annulation explicite le supprime. Le port du récepteur vient de `firewall::RECEIVER_PORT` (exposé au front par `get_receiver_port`).
- **Reprise d'un envoi** : le bouton « Reprendre » rappelle `send_files` avec `skip`, la liste des chemins source déjà acquittés (event `tool://transfer/file_done`, mémorisée par le store avec les chemins du lot). `resume_sender` les saute : sans ça le récepteur les rangerait en double (`nom (1).ext`). Le fichier coupé repart de son `.part`. Le destinataire doit accepter à nouveau. Une annulation n'est pas reprenable (le `.part` est supprimé).
- **Notifications système** : envoyées depuis Rust (`notify.rs`), jamais depuis le front (webview en veille), donc sans permission dans `capabilities`. Seulement si la fenêtre n'a pas le focus et si le réglage est actif.
- **Progression UI** limitée à ~20 événements/s (`UiThrottle`, 50 ms).
- **Codes de fermeture QUIC** : `CLOSE_OK 0` (fin normale, y compris erreur d'envoi), `CLOSE_CANCEL 1` (annulation/refus). Le récepteur distingue annulation (reset ou `CLOSE_CANCEL` → `transfert_cancel`) d'une erreur réseau (autre code/perte → `transfert_error`).
- **Annulation croisée** : les deux côtés peuvent annuler (croix de la carte) ; le récepteur supprime le `.part` sur annulation, et conserve le fichier final intact. Une erreur réseau conserve le `.part` pour la reprise, jamais de réception tronquée sous le nom final.
- **Déconnexion soudaine** : `max_idle_timeout 15 s` + `keep_alive_interval 3 s` dans `transport_config` ; détection ~15 s + contrôle de complétude `done < expected`.
- **Découverte** : broadcast `TOOLE_DISCOVERY` (hostname + suffixe base32 stable), toutes les 3 s, timeout pair 9 s, réponse unicast `TOOLE_HERE:<device_id>`. L'arrêt attend la libération de la socket 58199 avant redémarrage (sinon `AddressInUse` au refresh).
- **Linux** : `WEBKIT_DISABLE_DMABUF_RENDERER=1` dans `main.rs` (workaround NVIDIA). Ne pas retirer.
- `Cargo.lock` est tracké à la racine (ne pas l'ignorer malgré `.gitignore`).

## Attention aussi à

- `capabilities/default.json` commence à `core:default` ; ajoute les permissions spécifiques par-dessus, ne remplace pas tout par `core:default` si un plugin est utilisé.
- Le récepteur démarre au `setup` et écrit dans `Downloads/Toolé`. Un changement de dossier cible implique de nouvelles commandes + capabilities.
- CSP : `style-src 'unsafe-inline'` et `assetProtocol.scope: ["**"]` sont voulus (Tailwind + asset protocol) — documenter avant de resserrer.
- La fenêtre `main` est `decorations: false`, `transparent: true`, `shadow: false` : les tests visuels dépendent de la couche CSS (sidebar, fenêtre, `useDragRegion` sur la barre de titre).
- **E2E** : le binaire debug charge la UI depuis `devUrl` (`http://localhost:1420`) — c'est pourquoi `run-e2e.sh` lance Vite avant wdio. WebKitWebDriver ne renvoie pas `getElementText` et ne supporte pas l'endpoint « element click » : lire/cliquer via `executeScript` (helpers dans `app.e2e.ts`). WebDriver ne lance pas l'app : `tauri:options.application` pointe vers `target/debug/app`.
- **CI** : `.github/workflows/ci.yml` vérifie `cargo fmt`, clippy, les tests Rust et l'absence de `VCRUNTIME140*.dll` dans le binaire Windows ; la release ne part que sur tag `v*` (build draft → job `publish` qui la publie) ; le site Firebase ne se redéploie que sur push `main` touchant `website/**` ou `firebase.json`.
