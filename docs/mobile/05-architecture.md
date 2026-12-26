# Toolé Android — Architecture Specification

## 1. Objectif

Construire une application Android dont l'interface est développée avec Flutter et dont le cœur réseau et les opérations sensibles sont implémentés en Rust.

L'architecture doit :

- réutiliser le cœur Rust existant lorsque possible ;
- conserver la compatibilité Desktop ;
- séparer l'interface de la logique métier ;
- isoler les dépendances Android natives ;
- faciliter les tests ;
- limiter les duplications de logique.

## 2. Vue d'ensemble

```text
                  ANDROID
                     |
              Flutter UI
                     |
            Application Layer
                     |
             flutter_rust_bridge
                     |
                 Rust Core
                     |
          +----------+----------+
          |          |          |
       Discovery  Transfer   Security
          |          |          |
          +----------+----------+
                     |
                Tokio Runtime
                     |
                  Network
                     |
             Wi-Fi / LAN / QUIC
```

## 3. Couche Flutter

Responsabilités :

- affichage des écrans ;
- navigation ;
- gestion des interactions ;
- présentation des états ;
- validation des formulaires ;
- présentation des erreurs ;
- gestion des permissions à travers les adaptateurs appropriés.

Flutter ne doit pas implémenter lui-même le protocole réseau.

## 4. Couche application

Cette couche coordonne les opérations métier.

Responsabilités :

- gérer la sélection des fichiers ;
- gérer les destinataires ;
- démarrer un transfert ;
- suivre les transferts actifs ;
- gérer les demandes entrantes ;
- appliquer les règles métier ;
- gérer les états de l'application.

Elle ne doit pas contenir les détails internes de QUIC ou de TLS.

## 5. Bridge Flutter-Rust

Utiliser flutter_rust_bridge pour communiquer entre Flutter et Rust.

Le bridge doit exposer uniquement les opérations nécessaires.

Exemples de responsabilités à exposer :

- démarrer la découverte ;
- arrêter la découverte ;
- obtenir les appareils disponibles ;
- ajouter un appareil manuellement ;
- démarrer un transfert ;
- accepter une demande ;
- refuser une demande ;
- annuler un transfert ;
- écouter les événements de progression ;
- récupérer les états.

Les signatures exactes doivent être définies après inspection du code Rust existant.

Ne pas exposer inutilement les structures internes du protocole.

## 6. Couche Rust

Le cœur Rust est responsable de :

- découverte réseau ;
- connexions ;
- protocole de transfert ;
- transport QUIC ;
- TLS ;
- vérification d'intégrité ;
- gestion des flux ;
- coordination des transferts ;
- limitation des transferts simultanés.

Le code partagé avec Desktop doit être réutilisé au lieu d'être réécrit.

## 7. Couche d'adaptation Android

Certaines fonctionnalités sont spécifiques à Android :

- sélection des fichiers ;
- accès aux URI content:// ;
- publication MediaStore ;
- notifications ;
- service de premier plan ;
- MulticastLock ;
- cycle de vie du système.

Ces fonctionnalités doivent être isolées derrière des interfaces ou des adaptateurs.

Le cœur Rust ne doit pas dépendre directement de Flutter.

## 8. Modèle d'état

Les états métier doivent être définis explicitement.

Exemple de cycle de vie d'un transfert :

```text
Pending
   |
   v
AwaitingAcceptance
   |
   v
Accepted
   |
   v
Transferring
   |
   +------> Completed
   |
   +------> Failed
   |
   +------> Cancelled
   |
   +------> Interrupted
```

Les états doivent être cohérents entre Android et Desktop.

## 9. Événements

L'interface doit recevoir des événements asynchrones pour :

- appareil découvert ;
- appareil expiré ;
- transfert créé ;
- demande entrante ;
- transfert accepté ;
- progression ;
- vitesse ;
- transfert terminé ;
- transfert échoué ;
- transfert annulé ;
- transfert interrompu.

Les événements doivent être ordonnés ou versionnés lorsque cela est nécessaire pour éviter les mises à jour incohérentes.

## 10. Concurrence

Tokio est utilisé pour les opérations asynchrones du cœur Rust.

La limite globale est de trois transferts simultanés.

Les tâches doivent :

- pouvoir être annulées ;
- libérer leurs ressources ;
- gérer les erreurs ;
- ne pas bloquer le runtime ;
- éviter les accès concurrents non maîtrisés.

## 11. Gestion des fichiers

Le cœur doit traiter les fichiers sous forme de flux.

Éviter de charger un fichier entier en mémoire.

Les opérations doivent permettre le traitement de fichiers volumineux.

La taille des blocs et les mécanismes de buffering doivent respecter le protocole existant.

## 12. Gestion des erreurs

Les erreurs internes doivent être converties en erreurs compréhensibles par l'interface.

Exemples :

- appareil inaccessible ;
- connexion refusée ;
- empreinte TLS non reconnue ;
- espace insuffisant ;
- fichier inaccessible ;
- transfert interrompu ;
- erreur d'intégrité.

Les détails techniques peuvent être conservés dans les logs locaux, sans secrets.

## 13. Tests

Prévoir :

- tests unitaires Rust ;
- tests d'intégration du protocole ;
- tests de bridge ;
- tests Flutter ;
- tests Android réels ;
- tests Desktop ↔ Android.

## 14. Règles d'architecture

- Ne pas dupliquer le protocole Desktop.
- Ne pas mettre la logique métier dans les widgets Flutter.
- Ne pas mettre la logique UI dans Rust.
- Ne pas supposer que les URI Android sont des chemins classiques.
- Ne pas utiliser de stockage global mutable sans justification.
- Ne pas bloquer le thread UI.
- Ne pas charger les fichiers volumineux entièrement en mémoire.
- Documenter toute modification du protocole.
