<script setup lang="ts">
// page des transferts : ceux en cours, et ceux qui viennent de se terminer
// tant que l'utilisateur reste sur la page (ensuite, l'historique les garde)
import { computed, onUnmounted } from "vue";
import { useTransfersStore } from "../stores/transfers";
import { useUiStore } from "../stores/ui";
import Icon from "./Icon.vue";
import TransferList from "./TransferList.vue";

const store = useTransfersStore();
const ui = useUiStore();

const running = computed(
  () => store.liveTransfers.filter((t) => t.status === "pending" || t.status === "running").length,
);

onUnmounted(() => store.dismissSettled());
</script>

<template>
  <section class="pg">
    <header>
      <div>
        <h1>Transferts</h1>
        <p class="sub">{{ running ? `${running} en cours` : "Aucun en cours" }}</p>
      </div>
    </header>
    <div class="content">
      <TransferList v-if="store.liveTransfers.length" :items="store.liveTransfers" />
      <div v-else class="void">
        <Icon name="swap-horiz" :size="36" />
        <p>Aucun transfert en cours</p>
        <p class="muted small">Vos envois et réceptions s'affichent ici.</p>
        <button type="button" class="btn" @click="ui.view = 'home'">Envoyer des fichiers</button>
      </div>
    </div>
  </section>
</template>
