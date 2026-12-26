# Toolé Android — Interaction Specification

## 1. Démarrage

Au démarrage :

1. Charger les paramètres locaux.
2. Charger l'historique.
3. Initialiser les services nécessaires.
4. Vérifier l'état des connexions réseau.
5. Démarrer la découverte si un réseau Wi-Fi compatible est disponible.
6. Afficher l'accueil.

L'initialisation ne doit pas bloquer inutilement l'interface.

## 2. Découverte

L'application utilise le mécanisme de découverte compatible avec Toolé Desktop.

Port UDP de découverte : 58199.

Lorsqu'un appareil répond :

- ajouter ou actualiser sa présence ;
- afficher son nom ;
- afficher son adresse IP ;
- actualiser son état.

Un appareil expire après 9 secondes sans réponse.

L'utilisateur peut relancer manuellement la découverte.

Si le broadcast est bloqué, l'application peut proposer un scan du sous-réseau IPv4, limité à 254 adresses.

Le scan doit être explicite et ne pas bloquer l'interface.

L'ajout manuel d'une adresse IP reste disponible.

## 3. Sélection des fichiers

L'utilisateur peut ouvrir :

- le sélecteur de fichiers ;
- le sélecteur de dossiers.

Les fichiers sélectionnés sont affichés dans une liste.

Chaque élément peut être supprimé de la sélection.

Une action permet de vider la liste.

La sélection d'un dossier doit préserver les chemins relatifs de ses fichiers.

Les dossiers vides ne sont pas transmis comme éléments recréables.

## 4. Sélection des destinataires

L'utilisateur peut sélectionner plusieurs appareils.

Un appareil sélectionné doit avoir un indicateur visuel distinct.

La sélection est indépendante de la sélection des fichiers.

Si aucun appareil n'est sélectionné, l'envoi est désactivé.

## 5. Envoi

Au déclenchement de l'envoi :

1. Vérifier la sélection.
2. Vérifier la disponibilité des destinataires.
3. Vérifier la connectivité.
4. Établir la connexion sécurisée.
5. Envoyer la demande de transfert.
6. Attendre l'acceptation du destinataire.
7. Démarrer le transfert après acceptation.

Chaque destinataire reçoit une transmission indépendante.

La limite globale est de trois transferts simultanés.

Les transferts supplémentaires doivent attendre une place disponible.

## 6. Demande entrante

À la réception d'une demande :

1. Recevoir les métadonnées.
2. Afficher la demande.
3. Démarrer le délai de 30 secondes.
4. Attendre l'action de l'utilisateur.

Si l'utilisateur accepte :

- envoyer la confirmation ;
- préparer la réception ;
- démarrer le transfert.

Si l'utilisateur refuse :

- notifier l'expéditeur ;
- terminer proprement la demande.

Si le délai expire :

- refuser la demande ;
- supprimer la notification associée ;
- informer l'expéditeur.

## 7. Progression

Pendant un transfert, afficher :

- progression globale ;
- progression par fichier ;
- vitesse ;
- taille transférée ;
- taille totale ;
- statut.

Les mises à jour de progression ne doivent pas provoquer des reconstructions excessives de l'interface.

## 8. Annulation

L'annulation peut être initiée par l'expéditeur ou le destinataire.

Le système doit :

- arrêter le transfert ;
- informer l'autre appareil ;
- fermer proprement les ressources ;
- conserver l'état d'annulation dans l'historique ;
- nettoyer les données temporaires selon les règles de stockage.

## 9. Interruption

En cas de perte de connexion :

- détecter l'interruption ;
- conserver le fichier partiel en zone temporaire ;
- marquer le transfert comme interrompu ;
- informer l'utilisateur.

Si l'application est tuée pendant un transfert, l'état doit être marqué « Interrompu au redémarrage » au prochain lancement.

Aucun fichier partiel ne doit être considéré comme terminé.

## 10. Reprise manuelle

La V1 ne réalise aucune reprise automatique.

L'utilisateur peut renvoyer manuellement le même fichier.

Le mécanisme de reprise doit vérifier l'identité du fichier source et l'état du fichier partiel.

La validation exacte doit être définie dans le protocole commun Desktop/Android.

## 11. Historique

À la fin d'un transfert :

- enregistrer le résultat ;
- enregistrer la date ;
- enregistrer les informations du fichier ;
- enregistrer le type de transfert ;
- limiter l'historique à 200 entrées.

La suppression d'une entrée ne doit pas supprimer les fichiers reçus.

## 12. Changement de réseau

Lors d'un changement de réseau :

- arrêter l'ancienne découverte ;
- actualiser les interfaces réseau ;
- redémarrer la découverte ;
- conserver les appareils ajoutés manuellement tant que l'application reste ouverte.

Un transfert interrompu doit être signalé dans un délai de 15 à 30 secondes après la perte de connectivité, selon les conditions réseau.

## 13. Retour Android

Le bouton Retour ne doit pas annuler automatiquement un transfert.

Si un transfert est actif, la navigation doit rester possible.

Les actions destructrices doivent demander une confirmation lorsque nécessaire.
