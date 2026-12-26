# Toolé Android — Security and Storage Specification

## 1. Objectif

Assurer la confidentialité, l'intégrité et la fiabilité des transferts locaux.

Le fait que les appareils soient sur le même réseau ne signifie pas que ce réseau est digne de confiance.

## 2. Transport sécurisé

Le transfert doit utiliser QUIC avec TLS 1.3.

Port de transfert : UDP 58200.

Le transport doit protéger :
- la confidentialité des données ;
- l'intégrité des communications ;
- l'authenticité du serveur selon le mécanisme d'identité retenu.

## 3. Empreintes TLS

La spécification Android prévoit la mémorisation de l'empreinte du destinataire.

Lorsqu'une empreinte change :
- bloquer le transfert ;
- afficher une erreur ;
- ne pas accepter automatiquement la nouvelle identité.

L'utilisateur doit pouvoir comprendre qu'une identité cryptographique a changé.

### Point de compatibilité à résoudre

La documentation Desktop existante, notamment docs/crypto.md, décrit un mécanisme TLS automatique sans vérification interactive de l'empreinte par l'utilisateur.

La spécification Android prévoit une vérification et une mémorisation des empreintes.

Ces deux approches ne doivent pas être considérées comme compatibles sans vérification.

Avant l'implémentation finale :
1. Inspecter le code cryptographique Desktop.
2. Définir le modèle d'identité commun.
3. Définir les règles de première connexion.
4. Définir les règles de changement d'empreinte.
5. Documenter les conséquences pour les utilisateurs Desktop.
6. Ajouter des tests d'interopérabilité.

Ne pas contourner cette différence en désactivant la validation TLS.

## 4. Identité de l'appareil

L'application peut conserver :
- un identifiant local d'appareil ;
- une clé privée ;
- un certificat ;
- les empreintes des appareils de confiance.

Les noms d'appareils et les adresses IP ne constituent pas des preuves cryptographiques d'identité.

## 5. Stockage des secrets

Les secrets doivent être stockés dans l'espace privé de l'application.

Les clés privées ne doivent pas être :
- écrites dans les logs ;
- exportées dans l'historique ;
- placées dans un dossier public ;
- incluses dans une sauvegarde Android non protégée.

Les fichiers pins.json, les certificats et les identifiants doivent être protégés.

L'utilisation du Keystore Android doit être étudiée pour les clés compatibles avec ce mécanisme.

## 6. Validation des fichiers

Chaque fichier reçu doit faire l'objet d'une vérification d'intégrité.

Le mécanisme existant du protocole doit être réutilisé.

Le projet utilise notamment une vérification SHA-256 finale.

La vérification CRC32 des blocs, si elle est toujours présente dans le protocole actuel, ne remplace pas la validation cryptographique finale.

Un fichier dont la validation échoue ne doit pas être publié comme fichier reçu.

## 7. Stockage temporaire

Les fichiers incomplets sont conservés dans une zone privée temporaire.

Ils ne doivent pas apparaître comme fichiers finalisés dans Download/Toolé.

En cas d'interruption :
- conserver les données partielles selon la politique de reprise ;
- enregistrer l'état ;
- éviter les fichiers temporaires orphelins ;
- effectuer un nettoyage contrôlé.

## 8. Publication

Après validation complète :
1. Finaliser le fichier.
2. Vérifier qu'un fichier du même nom n'est pas écrasé.
3. Publier le fichier dans Download/Toolé.
4. Enregistrer le résultat dans l'historique.

La publication ne doit se produire qu'après validation.

## 9. Menaces

| Menace | Protection attendue |
|---|---|
| Écoute du réseau | TLS 1.3 |
| Modification des données | Intégrité TLS et validation du fichier |
| Usurpation d'identité | Validation de l'identité TLS |
| Changement de certificat | Vérification d'empreinte |
| Fichier incomplet | Publication après validation |
| Écrasement accidentel | Nom alternatif |
| Fuite de secrets | Stockage privé et logs filtrés |
| Demande entrante inconnue | Acceptation explicite |

## 10. Logs

Les logs peuvent contenir :
- événements réseau ;
- erreurs ;
- changements d'état ;
- durée des transferts ;
- tailles des fichiers.

Ils ne doivent jamais contenir :
- clés privées ;
- secrets ;
- tokens ;
- contenu des fichiers ;
- données cryptographiques sensibles.

## 11. Limites de confiance

Le réseau local n'est pas une frontière de sécurité suffisante.

Une demande de transfert doit être explicitement acceptée.

Le nom d'expéditeur affiché doit être considéré comme une information non vérifiée tant que l'identité cryptographique n'a pas été établie.
