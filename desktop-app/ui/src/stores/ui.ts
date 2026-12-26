// je regroupe l'état transversal de l'interface : la page affichée, les
// dialogues ouverts (le reste devient inerte) et le message temporaire en bas
// de la fenêtre, avec son éventuel bouton « Annuler »
import { defineStore } from "pinia";
import { ref } from "vue";

export type View = "home" | "transfers" | "history" | "settings";

export interface Toast {
  id: number;
  text: string;
  undo?: () => void;
}

const TOAST_MS = 5000;

export const useUiStore = defineStore("ui", () => {
  const view = ref<View>("home");
  const dialogs = ref(0);
  const toast = ref<Toast | null>(null);
  let timer: ReturnType<typeof setTimeout> | null = null;
  let uid = 0;

  function dismiss() {
    if (timer) clearTimeout(timer);
    timer = null;
    toast.value = null;
  }

  // je n'affiche qu'un message à la fois : le plus récent remplace l'ancien
  function say(text: string, undo?: () => void) {
    dismiss();
    toast.value = { id: ++uid, text, undo };
    timer = setTimeout(dismiss, TOAST_MS);
  }

  function undo() {
    const action = toast.value?.undo;
    dismiss();
    action?.();
  }

  return { view, dialogs, toast, say, undo, dismiss };
});
