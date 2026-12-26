# Toolé Android — UX/UI Specification

## 1. Direction visuelle

L'interface Android reprend l'identité visuelle de Toolé Desktop.

La direction retenue est :

- sombre ;
- minimaliste ;
- moderne ;
- technologique ;
- épurée ;
- avec des effets lumineux discrets.

La priorité est donnée au contenu et aux actions principales.

L'interface ne doit pas multiplier les textes explicatifs ni répéter inutilement le nom de l'application.

## 2. Palette de couleurs

| Élément | Couleur |
| --- | --- |
| Background principal | #0A0A0A |
| Surface secondaire | #111111 |
| Surface tertiaire | #141414 |
| Surface élevée | #1A1A1A |
| Surface active | #1F1F1F |
| Couleur principale | #FF0033 |
| Texte principal | #FFFFFF |
| Texte secondaire | #A3A3A3 |
| Bordures | #333333 |
| Bordures secondaires | #262626 |

La couleur principale peut être personnalisée pour les effets lumineux.

Les couleurs personnalisables ne doivent pas modifier la signification des statuts fonctionnels.

## 3. Typographie

La version Desktop utilise Geist.

La maquette Android utilise Inter comme solution de remplacement visuelle.

Avant l'implémentation, vérifier la disponibilité et les conditions d'utilisation des fichiers de police du projet Desktop.

La hiérarchie typographique doit être simple :

- titres de page ;
- titres de sections ;
- noms de fichiers ;
- informations secondaires ;
- messages d'erreur.

Éviter les textes décoratifs et les sous-titres inutiles.

## 4. Navigation principale

La navigation comprend quatre destinations :

| Destination | Icône |
| --- | --- |
| Accueil | Maison |
| Transferts | Transfert |
| Historique | Horloge |
| Paramètres | Réglages |

Les onglets affichent uniquement leurs icônes.

L'onglet actif doit être identifiable grâce à :

- sa couleur ;
- son fond ;
- un indicateur visuel ;
- éventuellement un effet lumineux léger.

L'écran Transferts affiche un compteur lorsque des transferts sont actifs.

Les zones tactiles doivent mesurer au minimum 48 dp.

## 5. Écran Accueil

L'accueil est l'écran principal d'envoi.

Il contient :

### Sélection des fichiers

Une zone centrale permet de :

- sélectionner des fichiers ;
- sélectionner un dossier.

Les deux actions doivent être clairement identifiables.

L'utilisateur doit comprendre immédiatement comment ajouter du contenu à envoyer.

### Liste des appareils

La liste affiche les appareils disponibles.

Chaque appareil présente :

- son nom ;
- son adresse IP ;
- son état de disponibilité ;
- un indicateur de sélection.

L'utilisateur peut sélectionner plusieurs destinataires.

### Ajout manuel

Une action permet d'ajouter un appareil à partir d'une adresse IPv4.

La validation doit vérifier le format de l'adresse.

### Envoi

Le bouton d'envoi est activé uniquement lorsque :

- au moins un fichier est sélectionné ;
- au moins un destinataire est sélectionné ;
- les conditions réseau sont satisfaites.

Aucune carte de statut Wi-Fi ou de réseau local ne doit encombrer l'accueil.

Les erreurs réseau doivent être présentées uniquement lorsqu'elles sont pertinentes.

## 6. Écran Transferts

L'écran présente les transferts en cours.

Chaque élément affiche :

- le nom du fichier ;
- la taille ;
- l'appareil distant ;
- le pourcentage ;
- la vitesse ;
- une barre de progression ;
- le statut.

Une action permet d'annuler le transfert.

Les transferts doivent être regroupés de manière lisible.

## 7. Écran Historique

L'écran présente les transferts terminés.

Les états possibles sont :

- Terminé ;
- Échoué ;
- Annulé ;
- Interrompu.

Chaque élément affiche les informations utiles sans surcharger l'écran.

Une action permet de supprimer une entrée.

Une action secondaire permet de vider l'historique.

## 8. Écran Paramètres

Les paramètres sont regroupés en sections :

### Apparence

- thème ;
- couleur de l'effet lumineux ;
- intensité.

### Appareil

- nom de l'appareil ;
- visibilité.

### Application

- version ;
- informations ;
- présentation de Toolé.

## 9. Fenêtre de demande entrante

Lorsqu'un autre appareil souhaite envoyer un fichier, une fenêtre apparaît au centre de l'écran.

Elle doit être visuellement prioritaire.

Elle affiche :

- le nom de l'expéditeur ;
- son adresse IP ;
- le nombre de fichiers ;
- la taille totale ;
- les boutons Accepter et Refuser ;
- le temps restant avant expiration.

Le nom affiché de l'expéditeur n'est pas une identité vérifiée.

## 10. États visuels

Chaque écran doit prévoir :

- état normal ;
- état vide ;
- état de chargement ;
- état d'erreur ;
- état désactivé ;
- état actif ;
- état de succès.

## 11. Accessibilité

- Zones tactiles de 48 dp minimum.
- Contrastes suffisants.
- Textes lisibles.
- Icônes compréhensibles.
- Retours visuels sur les actions.
- Messages d'erreur explicites.
- Compatibilité avec les tailles d'écran Android courantes.

## 12. Référence

Les maquettes Figma sont la référence visuelle de la V1.

Toute modification importante de la structure des écrans doit être validée avant implémentation.
