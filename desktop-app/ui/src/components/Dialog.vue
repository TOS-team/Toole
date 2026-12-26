<script setup lang="ts">
// dialogue commun : je le place dans la fenêtre (et non dans body) pour garder
// les coins arrondis, je rends le reste inerte, je prends le focus puis je le
// rends à l'élément d'origine à la fermeture
import { nextTick, onUnmounted, ref, watch } from "vue";
import { useUiStore } from "../stores/ui";

const props = defineProps<{ open: boolean; label: string; alert?: boolean }>();
const emit = defineEmits<{ (e: "close"): void }>();

const ui = useUiStore();
const panel = ref<HTMLElement | null>(null);
let origin: HTMLElement | null = null;
let counted = false;

function release() {
  if (!counted) return;
  counted = false;
  ui.dialogs--;
}

watch(
  () => props.open,
  async (open) => {
    if (open) {
      origin = document.activeElement as HTMLElement | null;
      counted = true;
      ui.dialogs++;
      await nextTick();
      panel.value?.focus();
    } else {
      release();
      await nextTick();
      origin?.focus?.();
    }
  },
  { immediate: true },
);

onUnmounted(release);
</script>

<template>
  <Teleport to="#overlay" defer>
    <Transition name="veil">
      <div v-if="open" class="veil" @click.self="emit('close')" @keydown.esc="emit('close')">
        <div
          ref="panel"
          class="ask"
          :role="alert ? 'alertdialog' : 'dialog'"
          aria-modal="true"
          :aria-label="label"
          tabindex="-1"
        >
          <slot />
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
