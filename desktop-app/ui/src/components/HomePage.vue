<script setup lang="ts">
// page d'accueil : le nom de la machine et les fichiers à envoyer
import { useFilesStore } from "../stores/files";
import { useUiStore } from "../stores/ui";
import FileDropZone from "./FileDropZone.vue";
import Icon from "./Icon.vue";

defineProps<{ hostname: string }>();

const filesStore = useFilesStore();
const ui = useUiStore();

function clear() {
  const before = filesStore.files;
  filesStore.clearFiles();
  ui.say("Liste vidée", () => filesStore.restore(before));
}
</script>

<template>
  <section class="pg">
    <header>
      <div>
        <h1>Envoyer des fichiers</h1>
        <p class="sub">
          <span class="dot"></span>
          <span class="cut">
            Connecté en tant que <b data-device-id>{{ hostname || "inconnu" }}</b>
          </span>
        </p>
      </div>
      <button
        v-if="filesStore.files.length"
        type="button"
        class="quiet"
        aria-label="Vider la liste"
        @click="clear"
      >
        <Icon name="delete" :size="16" />
        <span class="hide-s">Vider</span>
      </button>
    </header>
    <FileDropZone />
  </section>
</template>
