<script setup lang="ts">
// liste des commandes pare-feu à exécuter, avec copie en un clic —
// dans la page Paramètres
import { ref } from "vue";

defineProps<{ commands: string[] }>();

const copied = ref("");

async function copyCommand(cmd: string) {
  try {
    await navigator.clipboard.writeText(cmd);
    copied.value = cmd;
    setTimeout(() => {
      copied.value = "";
    }, 1500);
  } catch (e) {
    console.error("copy error:", e);
  }
}
</script>

<template>
  <div v-for="cmd in commands" :key="cmd" class="cmd">
    <code>{{ cmd }}</code>
    <button type="button" class="btn" @click="copyCommand(cmd)">
      {{ copied === cmd ? "Copié" : "Copier" }}
    </button>
  </div>
</template>
