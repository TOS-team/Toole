<script setup lang="ts">
// dialogue « À propos » : ouvert depuis les paramètres, fermé par Échap, par le
// bouton ou en cliquant à côté
import Dialog from "./Dialog.vue";

defineProps<{ open: boolean; version: string }>();
defineEmits<{ (e: "close"): void }>();
</script>

<template>
  <Dialog :open="open" label="À propos de Toolé" @close="$emit('close')">
    <img src="/assets/img/sticker.png" alt="" width="72" class="mb-4" />
    <h2>À propos de Toolé</h2>
    <p>
      Toolé transfère des fichiers entre deux machines du même réseau local, sans Internet, sans clé
      USB et sans compte cloud.
    </p>
    <p class="muted small mt-3">Version {{ version }}, licence GPL-3.0</p>
    <button type="button" class="btn mt-5" @click="$emit('close')">Fermer</button>
  </Dialog>
</template>
