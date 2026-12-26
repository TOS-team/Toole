<script setup lang="ts">
// cartes de transfert : progression, débit et temps restant, détail par
// fichier, annulation, et reprise d'un envoi interrompu
import { reactive } from "vue";
import { useTransfersStore, type Transfer } from "../stores/transfers";
import { batchTitle, fileVisual, formatRemaining, formatSize } from "../utils";
import Icon from "./Icon.vue";
import Rows from "./Rows.vue";

defineProps<{ items: Transfer[] }>();

const store = useTransfersStore();
const opened = reactive(new Set<string>());

function toggle(id: string) {
  if (opened.has(id)) opened.delete(id);
  else opened.add(id);
}

const icon = (t: Transfer) =>
  t.files?.length === 1 ? fileVisual(t.files[0]).icon : "folder-zip";

// je traduis l'erreur technique en une cause compréhensible ; le détail reste
// lisible au survol
function errorLabel(t: Transfer): string {
  if (/fermeture de Toolé/.test(t.error ?? "")) return "Interrompu";
  if (/pas repondu/.test(t.error ?? "")) return "Aucune réponse";
  return t.bytesSent > 0 ? "Connexion perdue" : "Appareil injoignable";
}

function label(t: Transfer): string {
  if (t.status === "done") return "Terminé";
  if (t.status === "error") return errorLabel(t);
  if (t.status === "pending") return "En attente d'acceptation";
  if (!t.rate) return "";
  return `${t.speed}, ${formatRemaining((t.totalBytes - t.bytesSent) / t.rate)}`;
}

const tone = (t: Transfer) =>
  ({ done: "good", error: "bad", pending: "hold" })[t.status as string] ?? "";
</script>

<template>
  <Rows class="stack">
    <article v-for="t in items" :key="t.id" class="card" :class="tone(t)" :data-transfer="t.status">
      <div class="top">
        <span class="thumb"><Icon :name="icon(t)" :size="18" /></span>
        <div class="grow">
          <p class="cut">{{ batchTitle(t.files, t.id) }}</p>
          <p class="muted small cut">
            {{ t.dir === "in" ? "Depuis" : "Vers" }} {{ t.peer ?? "un appareil" }}
          </p>
        </div>
        <span v-if="t.status === 'done'" class="tick pop"><Icon name="check" :size="18" /></span>
        <span v-else class="pct num">{{ Math.floor(t.percent) }} %</span>
        <button
          v-if="t.status === 'running' || t.status === 'pending'"
          type="button"
          class="ib"
          aria-label="Annuler ce transfert"
          @click="store.cancel(t.id)"
        >
          <Icon name="close" :size="16" />
        </button>
        <button
          v-if="store.canResume(t)"
          type="button"
          class="btn"
          data-resume
          @click="store.resume(t.id)"
        >
          {{ t.bytesSent > 0 ? "Reprendre" : "Réessayer" }}
        </button>
      </div>

      <div
        class="track"
        role="progressbar"
        aria-valuemin="0"
        aria-valuemax="100"
        :aria-valuenow="Math.floor(t.percent)"
        :aria-label="batchTitle(t.files, t.id)"
      >
        <i :style="{ width: Math.min(100, t.percent) + '%' }"></i>
      </div>
      <div class="between small muted num">
        <span>{{
          t.totalBytes ? `${formatSize(t.bytesSent)} sur ${formatSize(t.totalBytes)}` : ""
        }}</span>
        <span :class="{ ok: t.status === 'done', ko: t.status === 'error' }" :title="t.error">{{
          label(t)
        }}</span>
      </div>

      <template v-if="(t.fileProgress?.length ?? 0) > 1">
        <button
          type="button"
          class="quiet fold"
          :aria-expanded="opened.has(t.id)"
          @click="toggle(t.id)"
        >
          <Icon name="expand" :size="16" />
          {{ opened.has(t.id) ? "Masquer les fichiers" : `Voir les ${t.fileProgress!.length} fichiers` }}
        </button>
        <div v-if="opened.has(t.id)" class="each appear">
          <div v-for="f in t.fileProgress" :key="f.name">
            <div class="between small">
              <span class="cut">{{ f.name }}</span>
              <span class="muted num">{{ f.percent }} %</span>
            </div>
            <div class="track thin" :class="{ good: f.percent >= 100 }">
              <i :style="{ width: Math.min(100, f.percent) + '%' }"></i>
            </div>
          </div>
        </div>
      </template>
    </article>
  </Rows>
</template>
