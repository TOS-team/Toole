# Toolé Android — UX/UI Specification

## 1. Référence

La maquette `docs/maquettes-toole.html` est la référence visuelle de la V1. En cas de désaccord entre ce document et la maquette, on corrige le document, sauf pour les écarts listés à la section 12. Toute modification importante de la structure des écrans est validée avant implémentation.

L'interface est minimaliste et épurée, avec une lueur de fond discrète. La priorité va au contenu et aux actions principales. Elle ne multiplie pas les textes explicatifs et ne répète pas inutilement le nom de l'application.

## 2. Thèmes et couleurs

Trois choix : Système, Sombre, Clair.

| Élément | Sombre | Clair |
| --- | --- | --- |
| Fond | #0A0A0A | #F8F8FA |
| Conteneur | #141414 | #F1F2F4 |
| Surface élevée | #1A1A1A | #F4F5F7 |
| Texte principal | #FFFFFF | #1B1B1F |
| Texte secondaire | #A3A3A3 | #52565C |
| Bordures | #333333 | #C3C7CD |
| Erreur | #FF9080 | #BA1A1A |
| Succès | #4AE176 | #1C7A3E |

La couleur principale par défaut est le rouge (#FF0033). L'utilisateur choisit parmi huit couleurs. La couleur choisie s'applique aux boutons, aux éléments actifs et à la lueur, sans changer le sens des couleurs de statut.

## 3. Typographie

Geist, comme le desktop, en graisses 400, 500 et 600. La police est embarquée dans l'application.

## 4. Navigation

Trois onglets en bas : Accueil, Transferts, Historique. Les onglets affichent uniquement leurs icônes, avec un libellé d'accessibilité. L'onglet actif est identifiable par sa couleur et un indicateur visuel. L'onglet Transferts porte le nombre de transferts en cours.

Les Paramètres s'ouvrent par l'icône en haut à droite de chaque écran principal, avec une flèche de retour.

Les zones tactiles mesurent au minimum 48 dp.

## 5. Écran Accueil

Titre : « Envoyer des fichiers ».

### Fichiers

- liste des éléments choisis avec nom, type et taille ;
- nombre d'éléments et taille totale ;
- retrait d'un élément, et « Vider » ;
- message « Aucun fichier choisi » quand la liste est vide.

Un bouton rond « + » ouvre une feuille « Que voulez-vous envoyer ? » avec deux choix : « Des fichiers » ou « Un dossier ».

### Appareils

Chaque appareil affiche son nom, son adresse IP et une case de sélection. Plusieurs appareils peuvent être choisis.

« Actualiser » relance la recherche. Sans appareil, l'écran invite à ouvrir Toolé sur un autre appareil du même réseau Wi-Fi.

« Ajouter par IP » ouvre une fenêtre qui vérifie le format de l'adresse IPv4.

### Envoi

Un bouton rond d'envoi, gris quand il est inactif, prend la couleur principale quand il est actif et affiche le nombre d'appareils choisis. Il reste désactivé tant qu'il manque un fichier **ou** un appareil, ou que le réseau ne le permet pas.

Aucune carte d'état du Wi-Fi n'encombre l'accueil : les erreurs réseau ne s'affichent que lorsqu'elles sont utiles.

## 6. Écran Transferts

Chaque carte affiche : le nom, le sens (« Vers » ou « Depuis ») et l'appareil, le pourcentage, la barre de progression, la taille transférée sur la taille totale, puis la vitesse et le temps restant, « En attente d'acceptation », « Terminé » ou « Connexion perdue ».

Actions : annuler pendant le transfert, « Reprendre » après une coupure, et afficher le détail par fichier quand il y en a plusieurs.

## 7. Écran Historique

Les entrées sont groupées par jour. Chacune affiche le nom, l'appareil, la taille et l'état.

États : Terminé, Échec, Annulé, Refusé. Une coupure réseau est un Échec, avec reprise possible.

On peut supprimer une entrée (avec « Annuler » dans le message qui suit) ou tout effacer après confirmation. Les fichiers reçus restent sur le téléphone.

## 8. Écran Paramètres

- **Apparence :** thème, couleur, lueur du fond.
- **Appareil :** nom (lecture seule), « Rester visible ».
- **Application :** « À propos de Toolé » et version.

## 9. Demande entrante

Une fenêtre prioritaire affiche :

- le nom de l'expéditeur, et son adresse IP s'il figure parmi les appareils détectés ;
- la liste des éléments, leur nombre et la taille totale ;
- le temps restant avant expiration (30 secondes) ;
- les boutons « Refuser » et « Accepter ».

Le nom de l'expéditeur n'est pas une identité vérifiée.

## 10. États visuels

Chaque écran prévoit les états normal, vide, chargement, erreur et désactivé.

## 11. Accessibilité

- Zones tactiles de 48 dp minimum.
- Contrastes suffisants dans les deux thèmes.
- Libellés d'accessibilité sur les boutons sans texte.
- Respect du réglage de réduction des animations.
- Compatibilité avec les tailles d'écran Android courantes.

## 12. Écarts à corriger dans la maquette

- Le bouton d'envoi devient actif sans fichier : il doit rester désactivé.
- « Renvoyer » devient « Reprendre », et l'action est ajoutée dans l'historique.
- Ajouter le retrait d'un appareil saisi par IP.
- « Rester visible » est désactivé par défaut : il consomme de la batterie et affiche une notification permanente.
