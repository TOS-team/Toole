# Toolé Android — Implementation Plan

## 1. Objectif

Développer Toolé Android V1 de manière progressive, en réutilisant le cœur Rust existant et en conservant la compatibilité Desktop.

Le développement doit être organisé en phases indépendantes.

Ne pas commencer par implémenter toutes les fonctionnalités simultanément.

## 2. Phase 0 — Audit du dépôt

Avant toute modification :

1. Examiner l'arborescence complète du projet.
2. Identifier les crates Rust existantes.
3. Identifier le protocole réseau réel.
4. Lire docs/architecture.md.
5. Lire docs/protocol.md.
6. Lire docs/crypto.md.
7. Examiner les mécanismes de découverte.
8. Examiner le mécanisme de transfert.
9. Examiner les structures de données existantes.
10. Identifier les fonctionnalités réutilisables.

Livrables :

- rapport d'audit ;
- diagramme d'architecture existante ;
- liste des composants réutilisables ;
- liste des incompatibilités ;
- proposition d'intégration Flutter/Rust.

Ne pas modifier le protocole pendant cette phase.

## 3. Phase 1 — Architecture Android

Créer la structure Flutter et les adaptateurs nécessaires.

Mettre en place :

- projet Flutter ;
- intégration Rust ;
- flutter_rust_bridge ;
- configuration Android ;
- gestion des événements ;
- gestion des erreurs.

Valider un appel simple Flutter → Rust → Flutter.

## 4. Phase 2 — Design System

Implémenter :

- palette de couleurs ;
- typographie ;
- composants réutilisables ;
- boutons ;
- cartes ;
- listes ;
- barres de progression ;
- navigation ;
- thèmes.

Reproduire les maquettes Figma.

Ne pas implémenter la logique réseau dans cette phase.

## 5. Phase 3 — Navigation et écrans

Implémenter :

- Accueil ;
- Transferts ;
- Historique ;
- Paramètres.

Ajouter les états vides et les états d'erreur.

Valider la navigation et le rendu sur plusieurs tailles d'écran.

## 6. Phase 4 — Sélection des fichiers

Intégrer les sélecteurs natifs Android.

Gérer :

- sélection multiple ;
- sélection de dossiers ;
- URI content:// ;
- tailles ;
- suppression d'éléments ;
- hiérarchie des dossiers.

Tester les URI avec différents fournisseurs de documents.

## 7. Phase 5 — Découverte réseau

Réutiliser la logique Rust existante.

Intégrer :

- UDP broadcast ;
- port 58199 ;
- expiration à 9 secondes ;
- actualisation ;
- ajout manuel ;
- suppression ;
- changement de réseau.

Tester sur appareils réels.

## 8. Phase 6 — Transfert

Intégrer le mécanisme QUIC existant.

Port UDP 58200.

Implémenter :

- connexion ;
- demande entrante ;
- acceptation ;
- refus ;
- envoi ;
- réception ;
- progression ;
- annulation ;
- limite de trois transferts simultanés.

Valider la compatibilité Android ↔ Desktop.

## 9. Phase 7 — Sécurité

Résoudre le modèle commun d'identité TLS.

Valider :

- TLS 1.3 ;
- certificats ;
- empreintes ;
- stockage des clés ;
- validation SHA-256 ;
- gestion des erreurs de sécurité.

Aucune mise en production ne doit intervenir tant que la différence entre les politiques Desktop et Android n'est pas résolue.

## 10. Phase 8 — Stockage Android

Intégrer :

- zone temporaire privée ;
- écriture progressive ;
- vérification d'intégrité ;
- MediaStore ;
- Download/Toolé ;
- noms sans écrasement ;
- gestion de l'espace disponible.

## 11. Phase 9 — Notifications et arrière-plan

Implémenter :

- notification entrante ;
- acceptation/refus ;
- expiration ;
- notification de progression ;
- annulation ;
- service connectedDevice ;
- option Rester visible.

Tester les restrictions Android sur appareils réels.

## 12. Phase 10 — Historique et paramètres

Implémenter :

- historique limité à 200 entrées ;
- suppression individuelle ;
- suppression globale ;
- thèmes ;
- nom de l'appareil ;
- couleurs ;
- intensité lumineuse ;
- option de visibilité.

## 13. Phase 11 — Tests et stabilisation

Effectuer l'ensemble des tests définis dans 07-qa-acceptance.md.

Corriger :

- bugs réseau ;
- fuites mémoire ;
- problèmes de cycle de vie ;
- problèmes de stockage ;
- erreurs de progression ;
- régressions Desktop.

## 14. Règles pour l'agent ia

l'agent ia doit respecter les règles suivantes :

1. Lire la documentation avant toute implémentation.
2. Inspecter le code existant avant de proposer une nouvelle architecture.
3. Ne pas réécrire les composants Rust déjà fonctionnels.
4. Ne pas modifier le protocole sans justification.
5. Ne pas inventer des API ou des signatures de fonctions.
6. Proposer un plan avant chaque phase importante.
7. Travailler par petits changements vérifiables.
8. Ajouter des tests avec chaque fonctionnalité.
9. Exécuter les tests pertinents après chaque modification.
10. Documenter les décisions techniques.
11. Ne jamais considérer une compilation réussie comme une validation fonctionnelle.
12. Ne pas supprimer une fonctionnalité Desktop pour faciliter Android.

## 15. Definition of Done

Une fonctionnalité est terminée uniquement lorsque :

- son comportement est implémenté ;
- ses erreurs sont gérées ;
- son interface est cohérente avec Figma ;
- ses tests sont présents ;
- les tests passent ;
- les conséquences sur Desktop sont vérifiées ;
- la documentation est actualisée.
