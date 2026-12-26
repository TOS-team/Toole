<script setup lang="ts">
// page historique : les transferts finis, groupés par jour, du plus récent au
// plus ancien. Un envoi interrompu peut être repris d'ici, même après un
// redémarrage de l'application.
import { computed, ref } from "vue";
import { useTransfersStore, type Transfer } from "../stores/transfers";
import { useUiStore } from "../stores/ui";
import { batchTitle, fileVisual, formatSize, plural } from "../utils";
import Dialog from "./Dialog.vue";
import Icon from "./Icon.vue";
import Rows from "./Rows.vue";

const store = useTransfersStore();
const ui = useUiStore();
const confirming = ref(false);

const LABELS: Record<string, { text: string; tone: string; icon?: string }> = {
  done: { text: "Terminé", tone: "ok", icon: "check" },
  cancelled: { text: "Annulé", tone: "muted" },
  refused: { text: "Refusé", tone: "muted" },
  error: { text: "Échec", tone: "ko", icon: "close" },
};

function dayLabel(ts: number): string {
  const day = new Date(ts);
  const now = new Date();
  if (day.toDateString() === now.toDateString()) return "Aujourd'hui";
  now.setDate(now.getDate() - 1);
  if (day.toDateString() === now.toDateString()) return "Hier";
  return day.toLocaleDateString("fr-FR", { day: "numeric", month: "long", year: "numeric" });
}

const timeLabel = (ts: number) =>
  new Date(ts).toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" });

// je mets à plat jours et transferts : une seule liste animée suffit
const lines = computed(() => {
  const out: { key: string; day?: string; t?: Transfer }[] = [];
  let last = "";
  for (const t of store.history) {
    const day = dayLabel(t.startTime);
    if (day !== last) out.push({ key: `jour-${day}`, day });
    last = day;
    out.push({ key: t.id, t });
  }
  return out;
});

const icon = (t: Transfer) =>
  t.files?.length === 1 ? fileVisual(t.files[0]).icon : "folder-zip";

const details = (t: Transfer) =>
  [
    t.peer ?? "Appareil inconnu",
    formatSize(t.status === "done" ? t.totalBytes : t.bytesSent),
    timeLabel(t.startTime),
  ].join(", ");

function forget(t: Transfer) {
  const index = store.transfers.indexOf(t);
  store.remove(t.id);
  ui.say("Entrée supprimée", () => store.restore(t, index));
}

function resume(t: Transfer) {
  store.resume(t.id);
  ui.view = "transfers";
}

function wipe() {
  store.clearHistory();
  confirming.value = false;
}
</script>

<template>
  <section class="pg">
    <header>
      <div>
        <h1>Historique</h1>
        <p class="sub">
          {{ store.history.length ? plural(store.history.length, "transfert") : "Aucun transfert" }}
        </p>
      </div>
      <button v-if="store.history.length" type="button" class="quiet" @click="confirming = true">
        <Icon name="delete" :size="16" />Tout effacer
      </button>
    </header>

    <div class="content">
      <Rows v-if="lines.length" class="stack">
        <component
          :is="line.day ? 'h2' : 'article'"
          v-for="line in lines"
          :key="line.key"
          :class="line.day ? 'day' : 'row'"
        >
          <template v-if="line.t">
            <span class="thumb"><Icon :name="icon(line.t)" :size="18" /></span>
            <div class="grow">
              <p class="cut">{{ batchTitle(line.t.files, line.t.id) }}</p>
              <p class="muted small cut">{{ details(line.t) }}</p>
            </div>
            <span class="state" :class="LABELS[line.t.status].tone" :title="line.t.error">
              <Icon v-if="LABELS[line.t.status].icon" :name="LABELS[line.t.status].icon!" :size="15" />
              {{ LABELS[line.t.status].text }}
            </span>
            <button v-if="store.canResume(line.t)" type="button" class="btn" @click="resume(line.t)">
              Reprendre
            </button>
            <button
              type="button"
              class="ib"
              :aria-label="`Supprimer ${batchTitle(line.t.files, line.t.id)} de l'historique`"
              @click="forget(line.t)"
            >
              <Icon name="delete" :size="16" />
            </button>
          </template>
          <template v-else>{{ line.day }}</template>
        </component>
      </Rows>
      <div v-else class="void">
        <Icon name="history" :size="36" />
        <p>L'historique est vide</p>
        <p class="muted small">Les transferts terminés, annulés ou en échec apparaîtront ici.</p>
      </div>
    </div>

    <Dialog :open="confirming" label="Effacer l'historique ?" alert @close="confirming = false">
      <h2>Effacer l'historique ?</h2>
      <p class="muted">Les fichiers reçus restent sur votre ordinateur.</p>
      <div class="acts">
        <button type="button" class="btn" @click="confirming = false">Annuler</button>
        <button type="button" class="btn primary" @click="wipe">Effacer</button>
      </div>
    </Dialog>
  </section>
</template>
