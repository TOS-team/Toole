#!/usr/bin/env bash

# ==============================================================================
# Script d'installation — Toolé
# Transfert de fichiers P2P chiffré (Rust + Tauri v2 + QUIC/TLS 1.3)
#
# Usage :
#   ./install.sh                          dernière release
#   ./install.sh v1.2.0                   release précise
#   ./install.sh --download-only          télécharge uniquement (aucun sudo)
#   ./install.sh --download-only v1.2.0   idem, release précise
#
# Codes de sortie :
#   0 = succès · 1 = erreur · 2 = paquet téléchargé mais sudo indisponible
# ==============================================================================
GITHUB_REPO="TOS-team/Toole"
APP_NAME="Toole"               # nom des assets produits par la CI Tauri (Toole_x.y.z_amd64.deb, etc.)
BIN_NAME="toole"               # Nom de la commande finale installée (minuscule, convention Linux/AUR)
# ==============================================================================

usage() {
    cat <<'EOF'
Usage : ./install.sh [OPTIONS] [VERSION]

  ./install.sh                          dernière release
  ./install.sh v1.2.0                   release précise
  ./install.sh --download-only          télécharge uniquement (aucun sudo)
  ./install.sh --download-only v1.2.0   idem, release précise
  ./install.sh --help                   cette aide

Codes de sortie :
  0 = succès · 1 = erreur · 2 = paquet téléchargé mais sudo indisponible
EOF
}

VERSION="latest"
DOWNLOAD_ONLY=0
for arg in "$@"; do
    case "$arg" in
        --download-only) DOWNLOAD_ONLY=1 ;;
        -h|--help) usage; exit 0 ;;
        -*) echo "Option inconnue : $arg" >&2; echo "Relancez avec --help." >&2; exit 1 ;;
        *) VERSION="$arg" ;;
    esac
done

set -euo pipefail

RED='\033[0;31m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m'

TMP_DIR=""
MOUNT_VOLUME=""
KEEPALIVE_PID=""
SUDO=""
ORIG_DIR="$PWD"

fail() {
    echo -e "${RED}$1${NC}" >&2
    shift || true
    for msg in "$@"; do
        echo -e "   $msg" >&2
    done
    exit 1
}

cleanup() {
    if [ -n "$KEEPALIVE_PID" ]; then
        kill "$KEEPALIVE_PID" 2>/dev/null || true
        KEEPALIVE_PID=""
    fi
    if [ -n "$MOUNT_VOLUME" ]; then
        hdiutil detach "$MOUNT_VOLUME" -quiet 2>/dev/null || true
        MOUNT_VOLUME=""
    fi
    if [ -n "$TMP_DIR" ] && [ -d "$TMP_DIR" ]; then
        rm -rf "$TMP_DIR"
        TMP_DIR=""
    fi
}

trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

# Conserve le fichier téléchargé hors de TMP_DIR (supprimé au exit).
# Cherche d'abord ~/Downloads, sinon le répertoire d'origine du script (le cwd
# courant est TMP_DIR : copier vers $PWD supprimerait le fichier au cleanup).
# Retourne 1 si la conservation échoue (le fichier sera perdu).
preserve_file() {
    if [ -z "${FILE_NAME:-}" ] || [ ! -f "${TMP_DIR:-}/${FILE_NAME:-}" ]; then
        return 0
    fi
    local base dest
    base="$(basename "$FILE_NAME")"
    for dest in "$HOME/Downloads/$base" "$ORIG_DIR/$base"; do
        if [ "$dest" = "$TMP_DIR/$base" ]; then
            continue
        fi
        if cp "$TMP_DIR/$FILE_NAME" "$dest" 2>/dev/null; then
            echo -e "   📦 Fichier conservé : ${dest}"
            if [ "$DOWNLOAD_ONLY" -eq 0 ]; then
                echo "   Installation manuelle possible :"
                case "$FILE_NAME" in
                    *.deb)     echo "      sudo apt-get install -y \"$dest\"" ;;
                    *.rpm)     echo "      sudo dnf install -y \"$dest\"" ;;
                    *.AppImage) echo "      chmod +x \"$dest\" && mv \"$dest\" ~/.local/bin/$BIN_NAME" ;;
                    *.dmg)     echo "      open \"$dest\"" ;;
                esac
            fi
            return 0
        fi
    done
    echo -e "${RED}Impossible de conserver $base (ni ~/Downloads ni $ORIG_DIR inscriptibles).${NC}" >&2
    return 1
}

# Maintient le cache sudo valide pendant les installs longues.
start_sudo_keepalive() {
    ( while sudo -n true 2>/dev/null; do sleep 45; done ) &
    KEEPALIVE_PID=$!
}

# Pré-authentifie sudo AVANT toute opération privilégiée, pour ne jamais
# échouer au milieu d'une installation. Sans terminal interactif : échec
# propre (exit 2) avec conservation du paquet téléchargé.
ensure_sudo() {
    if [ "$(id -u)" -eq 0 ]; then
        SUDO=""
        return 0
    fi

    if ! command -v sudo >/dev/null 2>&1; then
        preserve_file || true
        fail "sudo est introuvable sur ce système." \
             "Relancez le script en root."
    fi

    if sudo -n true 2>/dev/null; then
        SUDO="sudo"
        start_sudo_keepalive
        return 0
    fi

    if [ -t 0 ] && [ -t 1 ]; then
        echo -e "${YELLOW}Authentification requise (mot de passe sudo)...${NC}"
        if sudo -v; then
            SUDO="sudo"
            start_sudo_keepalive
            return 0
        fi
        preserve_file || true
        fail "Authentification sudo refusée."
    fi

    preserve_file || true
    echo -e "${RED}sudo demande un mot de passe, mais aucun terminal interactif n'est disponible.${NC}" >&2
    echo "   Solutions :" >&2
    echo "   1. Relancez ./install.sh depuis un terminal (vous pourrez saisir le mot de passe)." >&2
    echo "   2. Pré-authentifiez sudo puis relancez : sudo -v && ./install.sh" >&2
    exit 2
}

echo -e "${BLUE}=== Installation de $APP_NAME ===${NC}"

if ! command -v curl &> /dev/null; then
    fail "'curl' est requis pour ce script." "Debian/Ubuntu : sudo apt install curl · Arch : sudo pacman -S curl"
fi

OS="$(uname -s)"
ARCH="$(uname -m)"

# je source os-release dans un sous-shell : en dehors, ses VERSION/NAME
# écraseraient les variables du script (VERSION="" → URL GitHub malformée)
if [ -f /etc/os-release ]; then
    OS_ID="$(. /etc/os-release && echo "${ID:-unknown}")"
else
    OS_ID="unknown"
fi

# --- Suggestion des canaux déjà publiés pour Toolé, avant le fallback GitHub ---
if [[ "$OS" == "Darwin" ]] && command -v brew &> /dev/null; then
    echo -e "${YELLOW}Homebrew détecté. Installation recommandée :${NC}"
    echo -e "  brew tap tos-team/toole && brew install toole"
    echo -e "${YELLOW}(Le script continue avec le téléchargement direct du .dmg si tu préfères.)${NC}"
fi

if [[ "$OS_ID" == "arch" || "$OS_ID" == "manjaro" || "$OS_ID" == "endeavouros" ]] && command -v yay &> /dev/null; then
    echo -e "${YELLOW}AUR détecté. Installation recommandée :${NC}"
    echo -e "  yay -S toole"
    echo -e "${YELLOW}(Le script continue avec le téléchargement direct du .deb/.AppImage si tu préfères.)${NC}"
fi

# --- Récupération de la release depuis GitHub ---
if [[ "$VERSION" == "latest" ]]; then
    RELEASE_API="https://api.github.com/repos/$GITHUB_REPO/releases/latest"
else
    RELEASE_API="https://api.github.com/repos/$GITHUB_REPO/releases/tags/$VERSION"
fi

echo -e "Recherche de la release ($VERSION) sur GitHub..."
RELEASE_JSON="$(curl -fsSL --retry 3 --retry-delay 2 "$RELEASE_API")" || {
    fail "Impossible de récupérer la release ($VERSION) pour $GITHUB_REPO." \
         "Vérifiez votre connexion, ou un rate limit GitHub (403)." \
         "Vous pouvez aussi spécifier une version : ./install.sh v1.2.0"
}
# pipefail : grep sans correspondance ne doit pas tuer le script avant le test [ -z ]
DOWNLOAD_URLS="$(echo "$RELEASE_JSON" | grep "browser_download_url" || true)"

if [ -z "$DOWNLOAD_URLS" ]; then
    fail "Aucun asset trouvé pour cette release ($VERSION)." \
         "Release peut-être sans binaire publié ?"
fi

# --- Filtrage des assets sur l'architecture courante ---
# La CI ne publie que des binaires x86_64 (amd64/x64) plus le dmg universel
# macOS ; installer un binaire x86_64 sur aarch64 planterait à l'exécution.
# uname -m renvoie arm64 (et non aarch64) sur Apple Silicon.
case "$ARCH" in
    x86_64|amd64)  ARCH_RE='amd64|x86_64|x64' ;;
    aarch64|arm64) ARCH_RE='aarch64|arm64' ;;
    *)
        fail "Aucun binaire publié pour cette architecture ($ARCH)." \
             "Les releases Toolé fournissent x86_64 (amd64/x64) uniquement."
        ;;
esac
# le dmg « universal » ne concerne que macOS : sur Linux il ne doit pas
# masquer l'absence d'un binaire pour l'architecture demandée
if [ "$OS" != "Linux" ]; then
    ARCH_RE="$ARCH_RE|universal"
fi
DOWNLOAD_URLS="$(echo "$DOWNLOAD_URLS" | grep -iE "$ARCH_RE" || true)"

if [ -z "$DOWNLOAD_URLS" ]; then
    fail "Aucun asset publié pour cette architecture ($ARCH) dans la release ($VERSION)." \
         "Les releases Toolé fournissent x86_64 (amd64/x64) uniquement."
fi

# --- Sélection d'un asset par extension, avec liste claire si absent ---
# resolve_asset : met ASSET_URL à "" si absent (sans quitter le script).
resolve_asset() {
    ASSET_URL="$(echo "$DOWNLOAD_URLS" | grep -i "$1" | head -n 1 | cut -d '"' -f 4 || true)"
}

# select_asset : comme resolve_asset, mais liste les assets et quitte si absent.
select_asset() {
    local pattern="$1"
    local label="${2:-asset}"
    resolve_asset "$pattern"
    if [ -z "$ASSET_URL" ]; then
        echo -e "${RED}Aucun asset $label disponible pour cette release.${NC}" >&2
        echo "   Assets disponibles :" >&2
        echo "$DOWNLOAD_URLS" | cut -d '"' -f 4 | while IFS= read -r u; do
            echo "   - $(basename "$u")" >&2
        done
        exit 1
    fi
}

# Téléchargement avec retry + vérification que le fichier n'est pas vide.
download_asset() {
    local label="$1"
    echo -e "Téléchargement $label..."
    curl -fsSL --retry 3 --retry-delay 2 -o "$FILE_NAME" "$ASSET_URL" \
        || fail "Échec du téléchargement de $(basename "$ASSET_URL") après 3 tentatives." \
                "URL : $ASSET_URL"
    if [ ! -s "$FILE_NAME" ]; then
        fail "Le fichier téléchargé est vide : $FILE_NAME"
    fi
}

TMP_DIR="$(mktemp -d)"
cd "$TMP_DIR"

# Termine proprement après un téléchargement réussi en mode --download-only.
finish_if_download_only() {
    if [ "$DOWNLOAD_ONLY" -eq 1 ]; then
        echo -e "${YELLOW}Mode --download-only : installation ignorée.${NC}"
        if ! preserve_file; then
            fail "Le fichier téléchargé ne peut pas être conservé : il sera supprimé."
        fi
        echo -e "${GREEN}=== Téléchargement terminé ! ===${NC}"
        exit 0
    fi
}

case "$OS" in
    Linux*)
        if [[ "$OS_ID" == "ubuntu" || "$OS_ID" == "debian" || "$OS_ID" == "linuxmint" || "$OS_ID" == "pop" ]]; then
            echo -e "${BLUE}Système Debian/Ubuntu détecté.${NC}"
            select_asset '.deb"' 'paquet .deb'
            FILE_NAME="${APP_NAME}.deb"
            download_asset "du paquet .deb"
            finish_if_download_only

            ensure_sudo
            echo -e "Installation (les droits sudo seront demandés)..."
            $SUDO apt-get install -y "./$FILE_NAME" \
                || fail "Échec de l'installation du paquet .deb." \
                        "Essayez : sudo apt-get install -f -y puis relancez."

        # rocky/almalinux volontairement absents : libwebkit2gtk-4.1 absent des
        # repos par défaut (dnf échoue) → ils tombent sur l'AppImage qui bundles
        # ses propres dépendances (testé OK sous Rocky 9).
        elif [[ "$OS_ID" == "fedora" || "$OS_ID" == "rhel" || "$OS_ID" == "centos" ]]; then
            echo -e "${BLUE}Système Fedora/RHEL détecté.${NC}"
            select_asset '.rpm"' 'paquet .rpm'
            FILE_NAME="${APP_NAME}.rpm"
            download_asset "du paquet .rpm"
            finish_if_download_only

            ensure_sudo
            echo -e "Installation (les droits sudo seront demandés)..."
            $SUDO dnf install -y "./$FILE_NAME" \
                || fail "Échec de l'installation du paquet .rpm via dnf." \
                        "Essayez : sudo yum install -y ./$FILE_NAME"

        else
            echo -e "${BLUE}Système Linux générique détecté (utilisation de l'AppImage).${NC}"
            select_asset '.AppImage"' 'AppImage'
            FILE_NAME="${APP_NAME}.AppImage"
            download_asset "de l'AppImage"
            finish_if_download_only

            echo -e "Configuration des permissions et déplacement..."
            chmod +x "$FILE_NAME"
            mkdir -p ~/.local/bin
            mv "$FILE_NAME" ~/.local/bin/"$BIN_NAME"
            echo -e "${GREEN}L'AppImage a été installée dans ~/.local/bin/${BIN_NAME}${NC}"
            if [[ ":$PATH:" != *":$HOME/.local/bin:"* ]]; then
                echo -e "${YELLOW}~/.local/bin n'est pas dans ton \$PATH actuel.${NC}"
                echo -e "  fish   : fish_add_path ~/.local/bin"
                echo -e "  bash   : echo 'export PATH=\"\$HOME/.local/bin:\$PATH\"' >> ~/.bashrc"
                echo -e "  zsh    : echo 'export PATH=\"\$HOME/.local/bin:\$PATH\"' >> ~/.zshrc"
            fi
        fi
        ;;

    Darwin*)
        echo -e "${BLUE}Système macOS détecté.${NC}"
        select_asset '.dmg"' '.dmg'
        FILE_NAME="${APP_NAME}.dmg"
        download_asset "du .dmg"
        finish_if_download_only

        echo -e "Montage de l'image disque..."
        VOLUME="$(hdiutil attach -nobrowse "$FILE_NAME" | grep Volumes | awk -F '\t' '{print $NF}' || true)"
        if [ -z "$VOLUME" ]; then
            fail "Échec du montage du .dmg."
        fi
        MOUNT_VOLUME="$VOLUME"

        ensure_sudo
        echo -e "Copie de l'application dans /Applications (les droits admin peuvent être demandés)..."
        $SUDO cp -R "$VOLUME/$APP_NAME.app" /Applications/ \
            || fail "Copie dans /Applications impossible."

        echo -e "Démontage de l'image..."
        hdiutil detach "$VOLUME" -quiet || true
        MOUNT_VOLUME=""
        ;;

    MINGW*|MSYS*|CYGWIN*)
        echo -e "${YELLOW}Windows détecté (environnement $OS).${NC}"
        resolve_asset '.msi"'
        if [[ "$ASSET_URL" == *.msi ]]; then
            FILE_NAME="${APP_NAME}-setup.msi"
        else
            # Fallback : l'asset .exe (ex. x64-setup.exe)
            select_asset '.exe"' "installeur Windows (.exe)"
            FILE_NAME="${APP_NAME}-setup.exe"
        fi
        download_asset "de l'installeur Windows"
        finish_if_download_only

        echo -e "${YELLOW}Lancement de l'installeur (une fenêtre va s'ouvrir)...${NC}"
        cmd.exe /c start "" "$(pwd -W 2>/dev/null || pwd)/$FILE_NAME"
        ;;

    *)
        fail "Système d'exploitation non supporté : $OS"
        ;;
esac

echo -e "${GREEN}=== Installation terminée avec succès ! ===${NC}"
echo -e "Tu peux maintenant lancer : $BIN_NAME"
