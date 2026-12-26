# Toolé Android — Android Platform Specification

## 1. Version minimale

Android 10, API 29.

L'application doit être testée sur Android 10 et sur une version récente d'Android.

## 2. Permissions

Permissions déclarées selon les fonctionnalités réellement utilisées :

- INTERNET
- ACCESS_NETWORK_STATE
- ACCESS_WIFI_STATE
- CHANGE_WIFI_MULTICAST_STATE
- FOREGROUND_SERVICE
- FOREGROUND_SERVICE_CONNECTED_DEVICE

POST_NOTIFICATIONS est demandé à l'exécution sur Android 13 et versions ultérieures.

ACCESS_LOCAL_NETWORK doit être évalué selon la version Android ciblée et les exigences de la plateforme, notamment Android 17.

Ne pas demander de permissions sans justification.

Aucune permission de caméra, de localisation ou d'accès général au stockage ne doit être demandée pour les opérations couvertes par les sélecteurs système.

## 3. Sélection des fichiers

Utiliser le Storage Access Framework (SAF).

Pour les fichiers :

- utiliser le sélecteur système ;
- conserver les URI content:// ;
- gérer les ContentResolver ;
- vérifier la disponibilité des contenus au moment de la lecture.

Ne pas supposer que les URI sont des chemins de fichiers classiques.

Pour les dossiers, utiliser le mécanisme de sélection de répertoire du système.

Respecter les droits d'accès accordés par Android.

## 4. Accès aux données

Les URI content:// peuvent représenter :

- des fichiers locaux ;
- des documents fournis par un gestionnaire ;
- des contenus d'un fournisseur externe.

Le cœur Rust ne doit pas supposer qu'il peut ouvrir directement ces URI.

Une couche native doit fournir les flux de lecture nécessaires au cœur de transfert.

La stratégie de copie temporaire doit être justifiée par les contraintes réelles d'accès et de durée de vie des URI.

## 5. Réception des fichiers

Les fichiers reçus sont d'abord écrits dans une zone temporaire privée.

Une fois le transfert validé :

- vérifier l'intégrité ;
- vérifier la taille ;
- finaliser le fichier ;
- publier le fichier dans Download/Toolé via MediaStore.

Ne jamais publier un fichier incomplet.

Ne jamais écraser un fichier existant.

Utiliser un nom alternatif lorsque le nom existe déjà.

## 6. Réseau local

La découverte utilise UDP broadcast sur le port 58199.

Le transfert utilise QUIC sur UDP 58200.

L'application doit utiliser le réseau Wi-Fi ou le point d'accès compatible.

Le réseau mobile ne doit pas être utilisé comme réseau de transfert.

Lors de la découverte multicast/broadcast, gérer correctement le WifiManager.MulticastLock lorsque cela est nécessaire.

Libérer les ressources lorsque la découverte n'en a plus besoin.

## 7. Absence de Wi-Fi

Si aucun réseau Wi-Fi compatible n'est disponible :

- afficher un message compréhensible ;
- désactiver l'envoi ;
- permettre à l'utilisateur de comprendre la situation.

Ne pas afficher un état de succès de découverte sans réseau disponible.

## 8. Notifications

### Demande entrante

Une notification doit permettre d'identifier une demande entrante.

Elle propose :

- Accepter ;
- Refuser.

La notification doit être supprimée après expiration de la demande.

### Transfert en cours

Une notification de progression affiche :

- le fichier ;
- la progression ;
- la vitesse lorsque disponible ;
- une action d'annulation.

### Rester visible

L'option « Rester visible » est désactivée par défaut.

Lorsqu'elle est activée :

- l'application peut rester disponible pour recevoir des demandes en arrière-plan ;
- une notification persistante informe l'utilisateur ;
- le service doit être arrêté lorsque l'option est désactivée.

## 9. Foreground Service

Pendant un transfert en arrière-plan, utiliser un service de premier plan adapté.

Type de service : connectedDevice, sous réserve des règles Android applicables à la version ciblée.

Respecter les restrictions de démarrage des services de premier plan.

Le service doit afficher une notification permanente lorsque nécessaire.

## 10. Notifications refusées

Si l'utilisateur refuse les notifications :

- la réception reste possible lorsque l'application est ouverte ;
- ne pas prétendre garantir la réception en arrière-plan ;
- expliquer la limitation.

## 11. Espace insuffisant

Avant et pendant la réception :

- vérifier l'espace disponible lorsque possible ;
- gérer les erreurs d'écriture ;
- arrêter proprement le transfert ;
- conserver un état cohérent ;
- ne jamais publier un fichier tronqué comme fichier final.

## 12. Cycle de vie

L'application doit gérer :

- passage en arrière-plan ;
- retour au premier plan ;
- écran verrouillé ;
- changement de réseau ;
- fermeture du processus ;
- redémarrage de l'application.

Les transferts ne doivent pas dépendre uniquement de la durée de vie d'un écran Flutter.

## 13. Sauvegardes

Les secrets cryptographiques et les identifiants sensibles doivent être exclus des sauvegardes Android.

La configuration de sauvegarde doit être vérifiée sur les versions Android ciblées.
