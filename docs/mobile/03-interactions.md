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

Un appareil détecté expire après 9 secondes sans réponse.

La recherche est automatique et continue : un message est envoyé à tout le réseau toutes les 3 secondes. « Actualiser » permet de la relancer. Il n'y a pas de scan du sous-réseau.

Si la recherche s'arrête sur une erreur, le pont Rust la relance après 1 s, 2 s, 4 s, puis au plus toutes les 30 s. Il la relance aussi à chaque changement de Wi-Fi, et surveille le récepteur de la même façon.

À chaque relance, les appareils détectés sont retirés de la liste et ceux ajoutés par IP sont conservés.

Rien n'est affiché pendant une relance courte ; un message apparaît après plusieurs échecs.

L'ajout manuel d'une adresse IP reste disponible.

## 3. Sélection des fichiers

L'utilisateur peut ouvrir :

- le sélecteur de fichiers ;
- le sélecteur de dossiers.

Les fichiers sélectionnés sont affichés dans une liste.

Chaque élément peut être supprimé de la sélection.

Une action permet de vider la liste.

La sélection d'un dossier doit préserver les chemins relatifs de ses fichiers.

Les dossiers vides sont transmis. Android ne les recrée pas à la réception.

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

Le pont mobile limite les envois à trois en même temps ; les suivants attendent une place. Une réception acceptée n'attend jamais. Le moteur, lui, limite à trois les demandes en attente et à deux les fichiers envoyés en parallèle par envoi.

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
- conserver le fichier partiel (`.part` et `.part.meta`) dans la zone privée ;
- enregistrer le transfert en « Échec », avec reprise possible ;
- informer l'utilisateur.

Si l'application est tuée pendant un transfert, le transfert est marqué « Échec » au prochain lancement.

Aucun fichier partiel n'est considéré comme terminé.

## 10. Reprise

La reprise est déclenchée par l'utilisateur avec « Reprendre ».

1. Le pont a enregistré chaque fichier déjà arrivé (`transfert_file_done`). Cette liste survit au redémarrage.
2. Il la transmet à `resume_sender` (paramètre `skip`) : ces fichiers ne sont pas renvoyés.
3. Pour le fichier coupé, le récepteur compare la taille et la date de modification. Si elles sont identiques, il indique la position où reprendre ; sinon le fichier repart de zéro.

Après une annulation explicite, le fichier partiel est supprimé.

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
