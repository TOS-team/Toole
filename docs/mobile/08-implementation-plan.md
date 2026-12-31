# Toolé Android — Implementation Plan

## 1. Objectif

Développer Toolé Android V1 de manière progressive, en réutilisant le cœur Rust existant et en conservant la compatibilité Desktop.

On teste d'abord ce qui peut échouer, avant de construire les écrans.

## 2. Étape 0 — Préparer le moteur

Un refus n'arrive pas comme « Refusé » chez l'expéditeur, mais comme l'erreur `connection lost` : dans `core/src/transfer.rs`, le récepteur ferme la connexion avant que la réponse soit lue.

Correction retenue : après l'envoi du refus, attendre que l'expéditeur ferme la connexion (2 s maximum), aux deux endroits concernés, avec un test. C'est la seule modification du moteur prévue pour la V1.

## 3. Étape 1 — Prototype sans design

Sur de vrais téléphones, dont un Android 10, avec la même version du moteur des deux côtés.

- **1a. Moteur seul (Termux) :** recevoir écran verrouillé, envoyer plus de 4 Go, couper puis reprendre.
- **1b. Petite APK :** lire un fichier `content://` par copie, publier dans `Download/Toolé` avec sous-dossiers, recevoir en arrière-plan.

**Ne pas passer à l'étape 2 tant que 1a et 1b ne fonctionnent pas.**

## 4. Étape 2 — Pont Rust

Surveillance, file d'attente, identité, reprise et publication, avec leurs tests.

## 5. Étape 3 — Base de l'application

Structure Flutter, flutter_rust_bridge, thèmes, police Geist et navigation, d'après `docs/maquettes-toole.html`. Valider un appel Flutter → Rust → Flutter avant d'aller plus loin.

## 6. Étape 4 — Accueil

Appareils, fichiers, sélecteurs natifs et envoi.

## 7. Étape 5 — Transferts et réception

Progression, annulation, demande entrante, reprise et publication dans `Download/Toolé`.

## 8. Étape 6 — Arrière-plan

Service `connectedDevice`, notifications et « Rester visible ».

## 9. Étape 7 — Historique et paramètres

Historique limité à 200 entrées, suppression, thèmes, couleur, lueur.

## 10. Étape 8 — Tests complets

Tout `07-qa-acceptance.md`, sur Android 10 et sur une version récente, avec la nouvelle version desktop.

## 11. Étape 9 — Publication

Publier la version desktop compatible (la v2.1.3 ne l'est pas), puis l'APK et F-Droid.

## 12. Règles pour l'agent ia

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

## 13. Definition of Done

Une fonctionnalité est terminée uniquement lorsque :

- son comportement est implémenté ;
- ses erreurs sont gérées ;
- son interface est cohérente avec `docs/maquettes-toole.html` ;
- ses tests sont présents ;
- les tests passent ;
- les conséquences sur Desktop sont vérifiées ;
- la documentation est actualisée.
