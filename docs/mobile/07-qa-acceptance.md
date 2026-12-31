# Toolé Android — QA and Acceptance Criteria

## 1. Objectif

Définir les tests nécessaires avant de considérer Toolé Android V1 comme fonctionnel.

Les tests doivent couvrir :
- fonctionnement ;
- réseau ;
- sécurité ;
- performances ;
- cycle de vie Android ;
- compatibilité Desktop ;
- stockage.

## 2. Tests de découverte

| ID | Test | Résultat attendu |
|---|---|---|
| DISC-01 | Deux appareils sur le même Wi-Fi | Découverte automatique |
| DISC-02 | Appareil hors réseau | Disparition après expiration |
| DISC-03 | Actualisation manuelle | Nouvelle recherche |
| DISC-04 | Ajout d'une IPv4 valide | Appareil ajouté |
| DISC-05 | IPv4 invalide | Erreur compréhensible |
| DISC-06 | Réseau Wi-Fi absent | Envoi désactivé |
| DISC-07 | Changement de réseau | Découverte redémarrée |
| DISC-08 | Broadcast bloqué | Ajout par IP possible |
| DISC-09 | Arrêt de la recherche sur erreur | Relance automatique, sans action de l'utilisateur |
| DISC-10 | Relance après disparition d'un appareil | L'appareil disparu ne reste pas affiché |

## 3. Tests de sélection

| ID | Test | Résultat attendu |
|---|---|---|
| FILE-01 | Sélection d'un fichier | Fichier affiché |
| FILE-02 | Sélection de plusieurs fichiers | Liste complète |
| FILE-03 | Sélection d'un dossier | Fichiers et hiérarchie conservés |
| FILE-04 | Suppression d'un fichier | Élément retiré |
| FILE-05 | Vider la sélection | Liste vide |
| FILE-06 | URI inaccessible | Erreur explicite |
| FILE-07 | Dossier vide | Envoyé ; recréé sur desktop, pas sur Android ; aucun fichier perdu |

## 4. Tests de transfert

| ID | Test | Résultat attendu |
|---|---|---|
| TRANS-01 | Android vers Android | Transfert réussi |
| TRANS-02 | Android vers Desktop | Transfert réussi |
| TRANS-03 | Desktop vers Android | Transfert réussi |
| TRANS-04 | Plusieurs destinataires | Transmission indépendante |
| TRANS-05 | Demande acceptée | Transfert démarré |
| TRANS-06 | Demande refusée | « Refusé » affiché chez l'expéditeur (demande la correction du moteur, voir 08) |
| TRANS-07 | Demande expirée | Refus après 30 secondes |
| TRANS-08 | Annulation expéditeur | Annulation propagée |
| TRANS-09 | Annulation destinataire | Annulation propagée |
| TRANS-10 | Trois envois simultanés | Trois envois maximum |
| TRANS-11 | Quatrième envoi | Attente d'une place disponible |
| TRANS-12 | Réception pendant trois envois | La réception acceptée n'attend pas |
| TRANS-13 | Desktop et Android avec la même version du moteur | Transfert réussi dans les deux sens |
| TRANS-14 | Desktop publié v2.1.3 | Incompatibilité connue : mise à jour du desktop nécessaire |

## 5. Tests de fichiers volumineux

- Fichier de plusieurs centaines de Mo.
- Fichier supérieur à 4 Go.
- Dossier contenant jusqu'à 25 000 fichiers.
- Plusieurs fichiers simultanés dans un même transfert.

Vérifier :
- intégrité ;
- taille ;
- nom ;
- hiérarchie ;
- mémoire utilisée ;
- absence de troncature.

## 6. Tests de stockage

| ID | Test | Résultat attendu |
|---|---|---|
| STORE-01 | Réception normale | Fichier dans Download/Toolé |
| STORE-02 | Nom déjà existant | Aucun écrasement |
| STORE-03 | Espace insuffisant | Erreur explicite |
| STORE-04 | Erreur d'écriture | Aucun fichier final incomplet |
| STORE-05 | Transfert interrompu | Fichier temporaire géré |
| STORE-07 | Réception d'un dossier | Sous-dossiers conservés dans Download/Toolé |

## 7. Tests de sécurité

- Vérifier TLS 1.3.
- Vérifier la validation de l'identité.
- Vérifier le changement d'empreinte : envoi bloqué, puis rétabli seulement après « Faire confiance à nouveau ».
- Vérifier le blocage d'une identité non reconnue selon la politique retenue.
- Vérifier que les clés ne sont pas présentes dans les logs.
- Vérifier l'absence de secrets dans les sauvegardes.
- Vérifier que les données sont bien protégées pendant le transport.

## 8. Tests du cycle de vie

| ID | Test | Résultat attendu |
|---|---|---|
| LIFE-01 | Écran verrouillé | Comportement conforme au service actif |
| LIFE-02 | Passage en arrière-plan | Transfert maintenu si autorisé |
| LIFE-03 | Retour au premier plan | État actualisé |
| LIFE-04 | Application tuée | Transfert marqué « Échec » au redémarrage, reprise possible |
| LIFE-05 | Changement Wi-Fi | Découverte relancée |
| LIFE-06 | Notifications refusées | Réception possible lorsque l'application est ouverte |
| LIFE-07 | Option Rester visible | Notification persistante et réception en arrière-plan selon les règles Android |

## 9. Tests de reprise

La reprise est manuelle. Tester :

| ID | Test | Résultat attendu |
|---|---|---|
| RES-01 | Coupure puis « Reprendre » | Reprise à l'octet d'arrêt, fichier final identique |
| RES-02 | Lot dont certains fichiers sont arrivés | Aucun doublon `nom (1)` |
| RES-03 | Reprise après redémarrage de l'application | Liste des fichiers envoyés conservée |
| RES-04 | Fichier source modifié | Le fichier repart de zéro |
| RES-05 | Annulation explicite | Fichier partiel supprimé |

## 10. Tests de compatibilité

Tester au minimum :
- Android 10 ;
- une version Android récente ;
- Android ↔ Android ;
- Android ↔ Desktop ;
- réseau Wi-Fi classique ;
- point d'accès personnel.

## 11. Tests de performance

Mesurer :
- vitesse moyenne ;
- consommation mémoire ;
- utilisation CPU ;
- temps de découverte ;
- temps d'établissement de connexion ;
- stabilité sur transfert prolongé.

Les résultats doivent être comparés sur des appareils réels.

## 12. Critères de validation V1

La V1 est acceptable lorsque :
- les fonctionnalités du périmètre sont implémentées ;
- les transferts Android ↔ Desktop fonctionnent ;
- les transferts Android ↔ Android fonctionnent ;
- les fichiers volumineux sont correctement traités ;
- les fichiers incomplets ne sont jamais publiés ;
- les erreurs sont correctement présentées ;
- la limite de trois envois simultanés est respectée ;
- les tests de sécurité sont validés ;
- les tests de cycle de vie sont validés ;
- aucune régression du protocole Desktop n'est constatée.

## 13. Distribution

Vérifier les dépendances libres et les conditions de distribution avant une publication F-Droid.

Les builds doivent être reproductibles autant que possible.

Documenter les versions des dépendances et les outils nécessaires à la compilation.
