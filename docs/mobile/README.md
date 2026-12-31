# Toolé Android — Documentation V1

## Présentation

Toolé est une application de transfert de fichiers entre appareils connectés au même réseau local.

La V1 mobile concerne Android uniquement. L'application est une interface au-dessus du moteur Rust `core/`, partagé avec le desktop : elle ne réécrit ni le réseau, ni la sécurité, ni la reprise.

L'objectif de la version Android est de permettre aux utilisateurs de transférer des fichiers entre :

- un téléphone Android et un autre téléphone Android ;
- un téléphone Android et un ordinateur exécutant Toolé Desktop ;
- un ordinateur et un téléphone Android.

Les transferts fonctionnent uniquement sur le réseau local. Aucun compte, serveur cloud ou service Internet n'est nécessaire.

**Slogan :** Rapidité, sécurité, simplicité.

## Objectifs

La version Android doit :

- conserver la compatibilité avec le protocole Desktop ;
- permettre la découverte automatique des appareils ;
- permettre l'ajout manuel d'un appareil par adresse IP ;
- envoyer plusieurs fichiers et dossiers ;
- recevoir des fichiers et dossiers ;
- afficher la progression des transferts ;
- gérer les interruptions et les annulations ;
- conserver un historique local des transferts ;
- proposer une interface Android simple et minimaliste.

## Plateformes

| Élément | Choix |
| --- | --- |
| Plateforme | Android |
| Version minimale | Android 10 (API 29) |
| Interface | Flutter |
| Cœur réseau | Rust |
| Bridge | flutter_rust_bridge |
| Découverte | UDP broadcast |
| Transfert | QUIC |
| Sécurité transport | TLS 1.3 |

Ces choix doivent rester compatibles avec les implémentations et dépendances réellement présentes dans le dépôt.

## Navigation

L'application possède trois onglets :

1. Accueil
2. Transferts
3. Historique

Les Paramètres s'ouvrent par l'icône située en haut à droite.

La navigation principale utilise des icônes sans libellés visibles, conformément à la direction visuelle retenue.

## Documentation

| Document | Contenu |
| --- | --- |
| 01-product-scope.md | Périmètre fonctionnel |
| 02-ux-ui-spec.md | Spécifications UX/UI |
| 03-interactions.md | Comportements et interactions |
| 04-android-platform.md | Intégration Android |
| 05-architecture.md | Architecture logicielle |
| 06-security-and-storage.md | Sécurité et stockage |
| 07-qa-acceptance.md | Tests et critères d'acceptation |
| 08-implementation-plan.md | Plan de développement |

## Règles importantes

- La version Android ne doit pas modifier arbitrairement le protocole Desktop.
- Les décisions d'architecture doivent être documentées.
- Les fonctionnalités doivent fonctionner sans Internet.
- Les erreurs doivent être compréhensibles par l'utilisateur.
- Les fichiers partiels ne doivent jamais être présentés comme des transferts réussis.
- Les secrets cryptographiques ne doivent jamais être exposés dans les logs.

## Maquettes

La maquette de référence est `docs/maquettes-toole.html`. Elle constitue la référence visuelle. Les documents de cette section définissent les comportements et contraintes techniques associés.

## Compatibilité avec le desktop

La version desktop publiée v2.1.3 utilise un ancien protocole de transfert, incompatible avec le moteur actuel. Une nouvelle version desktop doit être publiée avant ou en même temps que la version Android.
