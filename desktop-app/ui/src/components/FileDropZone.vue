<script setup lang="ts">
// zone de dépôt : sélection de fichiers par boîte de dialogue, glisser-déposer
// (drag & drop) ou collage du presse-papier. Je récupère les chemins locaux et
// je les pousse dans le store des fichiers.
import { ref, onMounted, onUnmounted } from "vue";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { invoke } from "../tauri";
import { useFilesStore } from "../stores/files";
import type { FileEntry } from "../types";
import { basename, formatSize, fileVisual } from "../utils";
import { useUiStore } from "../stores/ui";
import { convertFileSrc } from "@tauri-apps/api/core";
import Icon from "./Icon.vue";
import Rows from "./Rows.vue";

const filesStore = useFilesStore();
const isDragOver = ref(false);

const ui = useUiStore();

// je retire un fichier et je laisse quelques secondes pour revenir en arrière
function removeFile(f: FileEntry) {
  const before = filesStore.files;
  filesStore.removeFile(f.path);
  ui.say(`${f.name} retiré`, () => filesStore.restore(before));
}

// je propose la boîte de dialogue système pour choisir un ou plusieurs fichiers
async function pickFiles() {
  try {
    const selected = await open({
      multiple: true,
      title: "Choisir des fichiers à envoyer",
    });
    if (!selected) return;
    const entries: FileEntry[] = selected.map((p) => ({
      path: p,
      name: basename(p),
    }));
    filesStore.addFiles(entries);
  } catch (e) {
    console.error("pick_files error:", e);
  }
}

// la boîte de dialogue système ne mélange pas fichiers et dossiers : j'ouvre
// un second sélecteur en mode répertoire pour pouvoir envoyer des dossiers
async function pickFolder() {
  try {
    const selected = await open({
      directory: true,
      title: "Choisir un dossier à envoyer",
    });
    const p = Array.isArray(selected) ? selected[0] : selected;
    if (!p) return;
    filesStore.addFiles([{ path: p, name: basename(p) }]);
  } catch (e) {
    console.error("pick_folder error:", e);
  }
}

function onDragEnter(e: DragEvent) {
  e.preventDefault();
  isDragOver.value = true;
}

function onDragOver(e: DragEvent) {
  e.preventDefault();
  if (e.dataTransfer) e.dataTransfer.dropEffect = "copy";
  isDragOver.value = true;
}

function onDragLeave() {
  isDragOver.value = false;
}

// extrait des chemins de fichiers depuis du texte (file://, /path ou C:\path)
function extractPathsFromText(text: string): FileEntry[] {
  const entries: FileEntry[] = [];
  for (const line of text.split("\n")) {
    let p = line.trim();
    if (!p) continue;
    if (p.startsWith("file://")) p = p.slice(7);
    // j'accepte tout chemin absolu : POSIX (/tmp/x), Windows (C:\x, \\serv\x)
    const isPosix = p.startsWith("/");
    const isWindowsDrive = /^[A-Za-z]:[\\/]/.test(p);
    const isUnc = p.startsWith("\\\\");
    if (isPosix || isWindowsDrive || isUnc) {
      entries.push({ path: p, name: basename(p) });
    }
  }
  return entries;
}

// fallback Rust pour Ctrl+V (lit le presse-papier systeme)
async function onKeydown(e: KeyboardEvent) {
  if (!(e.ctrlKey || e.metaKey) || e.key !== "v") return;
  if ((e.target as HTMLElement)?.tagName === "INPUT") return;
  e.preventDefault();
  try {
    const text = await invoke<string>("read_clipboard");
    if (!text) return;
    const entries = extractPathsFromText(text);
    if (!entries.length) return;
    filesStore.addFiles(entries);
  } catch (err) {
    console.error("clipboard read error:", err);
  }
}

// coller des fichiers depuis le presse-papier (HTML5)
function onPaste(e: ClipboardEvent) {
  const dt = e.clipboardData;
  if (!dt) return;
  let text = dt.getData("text/plain") || dt.getData("text/uri-list") || "";
  if (!text) {
    // fallback File objects
    if (dt.files.length) {
      const entries: FileEntry[] = [];
      for (const f of Array.from(dt.files)) {
        entries.push({ path: (f as any).path || f.name, name: f.name });
      }
      if (!entries.length) return;
      e.preventDefault();
      filesStore.addFiles(entries);
    }
    return;
  }
  const entries = extractPathsFromText(text);
  if (!entries.length) return;
  e.preventDefault();
  filesStore.addFiles(entries);
}

// ecoute le drag-and-drop natif Tauri (v2) pour recup les chemins des fichiers
let unlisten: (() => void) | null = null;

onMounted(async () => {
  document.addEventListener("paste", onPaste);
  document.addEventListener("keydown", onKeydown);

  unlisten = await getCurrentWebview().onDragDropEvent((event) => {
    const { payload } = event;
    if (payload.type === "enter" || payload.type === "over") {
      isDragOver.value = true;
    } else if (payload.type === "leave") {
      isDragOver.value = false;
    } else if (payload.type === "drop") {
      isDragOver.value = false;
      const paths = payload.paths || [];
      if (!paths.length) return;
      const entries: FileEntry[] = paths.map((p) => ({
        path: p,
        name: basename(p),
      }));
      filesStore.addFiles(entries);
    }
  });
});

// je retire mes écouteurs quand le composant disparaît
onUnmounted(() => {
  document.removeEventListener("paste", onPaste);
  document.removeEventListener("keydown", onKeydown);
  if (unlisten) unlisten();
});
</script>

<template>
  <div
    class="content"
    @dragenter="onDragEnter"
    @dragover="onDragOver"
    @dragleave="onDragLeave"
  >
    <div v-if="isDragOver" class="dropmsg">Relâchez pour ajouter les fichiers</div>

    <template v-else-if="filesStore.files.length">
      <Rows tag="ul" class="stack">
        <li v-for="f in filesStore.files" :key="f.path" class="row">
          <span class="thumb">
            <img
              v-if="!f.isDir && fileVisual(f.name).thumb"
              :src="convertFileSrc(f.path)"
              alt=""
              loading="lazy"
              draggable="false"
            />
            <Icon v-else :name="f.isDir ? 'folder' : fileVisual(f.name).icon" :size="18" />
          </span>
          <p class="grow cut" :title="f.path">{{ f.name }}</p>
          <span v-if="f.isDir" class="muted small">Dossier</span>
          <span v-else-if="f.size != null" class="muted small num">{{ formatSize(f.size) }}</span>
          <button type="button" class="ib" :aria-label="`Retirer ${f.name}`" @click="removeFile(f)">
            <Icon name="close" :size="16" />
          </button>
        </li>
      </Rows>
      <div class="more">
        <span class="hide-s">Déposez d'autres fichiers ou</span>
        <button type="button" class="quiet" @click="pickFiles">
          <Icon name="add" :size="16" />Fichiers
        </button>
        <button type="button" class="quiet" @click="pickFolder">
          <Icon name="folder" :size="16" />Dossier
        </button>
      </div>
    </template>

    <div v-else class="drop appear">
      <div class="tile">
        <Icon name="upload-file" :size="32" />
        <span class="plus"><Icon name="add" :size="16" /></span>
      </div>
      <h2>Déposez vos fichiers ici</h2>
      <p class="muted">ou choisissez-les sur cet ordinateur</p>
      <div class="acts">
        <button type="button" class="btn" @click="pickFiles">Fichiers</button>
        <button type="button" class="btn" @click="pickFolder">Dossier</button>
      </div>
    </div>

    <p class="secure"><Icon name="lock" :size="14" />Chiffrement de bout en bout</p>
  </div>
</template>
