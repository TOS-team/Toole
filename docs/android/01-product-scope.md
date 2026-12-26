# Toolé Android — Product Scope V1

## 1. Vision du produit

Toolé Android est une application de transfert de fichiers local, rapide et sécurisée.

Elle doit permettre à deux appareils de communiquer directement sur un réseau local sans dépendre d'une infrastructure distante.

Le produit privilégie :

- la simplicité d'utilisation ;
- la rapidité des transferts ;
- la sécurité des communications ;
- la compatibilité entre plateformes ;
- la fiabilité des transferts volumineux.

## 2. Public cible

Les utilisateurs qui souhaitent :

- transférer des fichiers entre leurs appareils ;
- partager des documents sans Internet ;
- envoyer des dossiers volumineux ;
- transférer des fichiers entre Android et Desktop ;
- éviter les services cloud pour les échanges locaux.

## 3. Périmètre fonctionnel V1

### 3.1 Découverte des appareils

L'application doit :

- rechercher automatiquement les appareils Toolé présents sur le réseau local ;
- afficher leur nom et leur adresse IP ;
- supprimer de la liste les appareils qui ne répondent plus ;
- permettre de relancer la recherche ;
- permettre d'ajouter manuellement une adresse IPv4 ;
- permettre de supprimer un appareil ajouté manuellement ;
- permettre de sélectionner plusieurs appareils destinataires.

Les appareils découverts automatiquement doivent expirer après 9 secondes sans réponse.

Les appareils ajoutés manuellement ne sont pas conservés après fermeture de l'application.

### 3.2 Sélection des fichiers

L'utilisateur doit pouvoir :

- sélectionner un ou plusieurs fichiers ;
- sélectionner un dossier ;
- visualiser les fichiers sélectionnés ;
- visualiser leur taille ;
- retirer un fichier de la sélection ;
- vider complètement la sélection ;
- sélectionner plusieurs destinataires.

La sélection doit utiliser les sélecteurs natifs Android.

La hiérarchie des dossiers doit être conservée pendant le transfert.

Les dossiers vides ne sont pas recréés.

### 3.3 Envoi

L'utilisateur peut envoyer les fichiers sélectionnés à un ou plusieurs appareils.

Chaque destinataire reçoit une transmission indépendante.

Avant le transfert, le destinataire doit pouvoir accepter ou refuser la demande.

Une demande entrante expire après 30 secondes.

### 3.4 Réception

L'application doit pouvoir recevoir des fichiers même lorsque l'utilisateur n'est pas sur l'écran d'accueil.

Les fichiers reçus sont enregistrés dans :

Download/Toolé/

Un fichier existant ne doit jamais être écrasé.

L'application doit gérer les erreurs d'espace de stockage.

### 3.5 Transferts

L'écran des transferts doit afficher :

- le nom du fichier ;
- le nom de l'appareil distant ;
- la progression ;
- la vitesse ;
- le statut ;
- les actions disponibles.

Trois transferts simultanés maximum sont autorisés.

L'utilisateur peut annuler un transfert.

L'annulation doit être prise en compte par les deux appareils.

### 3.6 Reprise

La V1 ne prévoit pas de reprise automatique.

L'utilisateur peut renvoyer manuellement le même fichier après une interruption.

La reprise n'est autorisée que si le fichier source est identique à celui de la transmission interrompue.

Le mécanisme exact de validation de cette identité doit être défini dans le protocole partagé.

### 3.7 Historique

L'historique conserve au maximum 200 transferts.

Chaque entrée doit contenir :

- le nom du fichier ;
- la taille ;
- la date ;
- le type de transfert ;
- le destinataire ou l'expéditeur ;
- le résultat final.

L'utilisateur peut supprimer une entrée ou vider l'historique.

### 3.8 Paramètres

Les paramètres comprennent :

- le nom de l'appareil ;
- le thème clair ;
- le thème sombre ;
- le thème système ;
- la couleur de l'effet lumineux ;
- l'intensité de cet effet ;
- l'option « Rester visible » ;
- les informations de version ;
- les informations sur l'application.

Les couleurs disponibles pour l'effet lumineux sont :

- rouge ;
- orange ;
- jaune ;
- vert ;
- cyan ;
- bleu ;
- violet ;
- rose.

## 4. Limites de la V1

Les fonctionnalités suivantes sont exclues :

- comptes utilisateurs ;
- synchronisation cloud ;
- stockage distant ;
- transfert via Internet ;
- serveur central obligatoire ;
- reprise automatique ;
- partage public de fichiers ;
- synchronisation automatique de dossiers ;
- gestion avancée des utilisateurs ;
- transfert vers des appareils ne disposant pas de Toolé.

## 5. Contraintes principales

### Réseau

Les appareils doivent être connectés au même réseau local.

Les connexions Wi-Fi et les points d'accès personnels sont pris en charge.

Le réseau mobile ne doit pas être utilisé comme réseau de transfert.

### Performance

L'application doit supporter :

- plusieurs fichiers ;
- les fichiers de plus de 4 Go ;
- les dossiers contenant jusqu'à 25 000 fichiers ;
- jusqu'à trois transferts simultanés.

### Fiabilité

Une interruption ne doit pas produire un faux succès.

Un fichier incomplet ne doit pas être publié comme fichier final.

### Compatibilité

Android doit rester compatible avec les appareils Desktop existants.

Toute évolution du protocole partagé doit être documentée et testée.
