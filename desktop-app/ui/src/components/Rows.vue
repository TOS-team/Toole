<script setup lang="ts">
// liste animée : chaque ligne ajoutée s'ouvre, chaque ligne retirée se replie
import { rowEnter, rowLeave } from "../motion";

withDefaults(defineProps<{ tag?: string }>(), { tag: "div" });
</script>

<template>
  <TransitionGroup :tag="tag" :css="false" @enter="rowEnter" @leave="rowLeave">
    <slot />
  </TransitionGroup>
</template>
