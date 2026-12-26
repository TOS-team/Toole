<script setup lang="ts">
// barre latérale de navigation : l'icône et son nom sont toujours visibles,
// les paramètres restent en bas. Une pastille compte les transferts en cours,
// une autre signale un pare-feu qui bloque la réception.
import { useFirewallStore } from "../stores/firewall";
import { useTransfersStore } from "../stores/transfers";
import { useUiStore, type View } from "../stores/ui";
import Icon from "./Icon.vue";

const ui = useUiStore();
const transfers = useTransfersStore();
const firewall = useFirewallStore();

const items: { id: View; label: string; icon: string }[] = [
  { id: "home", label: "Accueil", icon: "home" },
  { id: "transfers", label: "Transferts", icon: "swap-horiz" },
  { id: "history", label: "Historique", icon: "history" },
  { id: "settings", label: "Paramètres", icon: "settings" },
];

// un simple constat n'a plus d'intérêt sur une autre page ; je garde en
// revanche un message qui permet encore d'annuler
function go(view: View) {
  if (!ui.toast?.undo) ui.dismiss();
  ui.view = view;
}
</script>

<template>
  <nav class="side panel" aria-label="Navigation principale">
    <img src="/assets/img/sticker.png" alt="Toolé" draggable="false" />
    <button
      v-for="item in items"
      :key="item.id"
      type="button"
      :data-nav="item.id"
      :aria-current="ui.view === item.id ? 'page' : undefined"
      @click="go(item.id)"
    >
      <Icon :name="item.icon" :size="22" />
      {{ item.label }}
      <span
        v-if="item.id === 'transfers' && transfers.activeCount"
        :key="transfers.activeCount"
        class="badge pop"
        :aria-label="`${transfers.activeCount} en cours`"
        >{{ transfers.activeCount }}</span
      >
      <span
        v-if="item.id === 'settings' && firewall.needsAction"
        class="badge warn"
        role="img"
        aria-label="Action requise"
      ></span>
    </button>
  </nav>
</template>
