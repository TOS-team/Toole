<script setup lang="ts">
// message temporaire : ce qui vient de se passer, avec « Annuler » si l'action
// est réversible
import { useUiStore } from "../stores/ui";

const ui = useUiStore();
</script>

<template>
  <div role="status">
    <Transition name="toast">
      <div v-if="ui.toast" :key="ui.toast.id" class="toast">
        <span class="grow">{{ ui.toast.text }}</span>
        <button v-if="ui.toast.undo" type="button" @click="ui.undo()">Annuler</button>
      </div>
    </Transition>
  </div>
</template>
