# Toolé Android — Security and Storage Specification

## 1. Objectif

Le chiffrement, l'intégrité et les empreintes sont ceux du moteur commun, décrits dans [`docs/crypto.md`](../crypto.md). Ce document ne traite que ce qui est propre à Android.

Le réseau local n'est pas une frontière de sécurité suffisante.

## 2. Identité et empreintes

Android utilise le même mécanisme que le desktop : l'empreinte du destinataire est mémorisée au premier envoi, et un changement bloque l'envoi. La conduite à tenir dans l'application est décrite dans `05-architecture.md`.

Les noms d'appareils et les adresses IP ne prouvent pas une identité.

## 3. Stockage des secrets

La clé privée, le certificat, `pins.json` et `device_id` restent dans le dossier privé de l'application. Ils ne sont jamais :

- écrits dans les logs ;
- placés dans un dossier public ;
- inclus dans une sauvegarde Android.

L'usage du Keystore Android reste à étudier : le moteur lit aujourd'hui la clé dans un fichier.

## 4. Stockage temporaire

Le dossier privé contient les copies des fichiers à envoyer et les fichiers en cours de réception (`.part`, `.part.meta`). Ils n'apparaissent pas dans `Download/Toolé`.

Il faut nettoyer les copies après un envoi terminé ou abandonné, et les fichiers partiels abandonnés.

## 5. Publication

Seul un fichier complet (sans `.part`) est publié dans `Download/Toolé`, sans écraser de fichier existant, puis retiré du dossier privé.

## 6. Logs

Les logs peuvent contenir des événements réseau, des erreurs, des changements d'état, des durées et des tailles. Ils ne contiennent jamais de clé privée, de secret ni le contenu d'un fichier.

## 7. Limites de confiance

Toute demande de transfert est acceptée explicitement. Le récepteur n'authentifie pas l'expéditeur : le nom affiché est une information non vérifiée.
