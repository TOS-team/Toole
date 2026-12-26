<script setup lang="ts">
// annonce d'une mise à jour, en tête des paramètres : je propose de
// l'installer, puis je montre le téléchargement
import { useUpdaterStore } from "../stores/updater";

const store = useUpdaterStore();
</script>

<template>
  <div v-if="store.status === 'available'" class="sect">
    <div class="line">
      <div>
        <h2>Version {{ store.newVersion }} disponible</h2>
        <p class="muted small">Vous utilisez la version {{ store.currentVersion }}</p>
      </div>
      <button type="button" class="btn primary" @click="store.install()">
        Installer et redémarrer
      </button>
    </div>
    <p v-if="store.notes" class="muted small mt-3 max-h-24 overflow-y-auto whitespace-pre-wrap">
      {{ store.notes }}
    </p>
  </div>
  <div v-else-if="store.status === 'downloading' || store.status === 'installing'" class="sect">
    <h2>
      {{
        store.status === "installing"
          ? "Installation, Toolé va redémarrer"
          : `Téléchargement de la version ${store.newVersion}`
      }}
    </h2>
    <div class="track"><i :style="{ width: store.progressPercent() + '%' }"></i></div>
    <p class="muted small num">{{ store.progressPercent() }} %</p>
  </div>
</template>
