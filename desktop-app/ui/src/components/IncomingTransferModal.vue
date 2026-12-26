<script setup lang="ts">
// demande de transfert entrant : elle passe au-dessus de toute l'interface et
// suit la plus ancienne demande en attente ; dès qu'elle est résolue, la
// suivante prend sa place. Le compte à rebours reprend le délai de décision du
// récepteur (DECISION_TIMEOUT, 30 s).
import { computed, onUnmounted, ref, watch } from "vue";
import { useTransfersStore } from "../stores/transfers";
import { useUiStore } from "../stores/ui";
import { fileVisual, formatSize, plural } from "../utils";
import Dialog from "./Dialog.vue";
import Icon from "./Icon.vue";

const DECISION_SECONDS = 30;
const MAX_SHOWN = 8;

const store = useTransfersStore();
const ui = useUiStore();

const incoming = computed(() => store.transfers.find((t) => t.status === "incoming") ?? null);

const now = ref(Date.now());
let timer: ReturnType<typeof setInterval> | null = null;

function stop() {
  if (timer) clearInterval(timer);
  timer = null;
}

watch(
  () => incoming.value?.id,
  (id) => {
    stop();
    if (!id) return;
    now.value = Date.now();
    timer = setInterval(() => {
      now.value = Date.now();
    }, 250);
  },
  { immediate: true },
);

onUnmounted(stop);

const left = computed(() => {
  if (!incoming.value) return 0;
  const passed = Math.floor((now.value - incoming.value.startTime) / 1000);
  return Math.min(DECISION_SECONDS, Math.max(0, DECISION_SECONDS - passed));
});

// je réponds à la demande avec un état optimiste ; en cas d'erreur du pont je
// restaure le statut 'incoming'
async function respond(accepted: boolean) {
  if (!incoming.value) return;
  const id = incoming.value.id;
  store.upsert(id, {
    status: accepted ? "running" : "refused",
    speed: accepted ? "" : "Refusé",
  });
  try {
    await store.respond(id, accepted);
    if (accepted) ui.view = "transfers";
    else ui.say("Demande refusée");
  } catch (e) {
    console.error("respond error:", e);
    store.upsert(id, { status: "incoming" });
  }
}
</script>

<template>
  <Dialog :open="!!incoming" label="Transfert entrant" alert>
    <template v-if="incoming">
      <div class="top">
        <span class="mark"><Icon name="folder-zip" :size="24" /></span>
        <div class="grow">
          <h2>Transfert entrant</h2>
          <p class="muted cut">de {{ incoming.peer || "un appareil inconnu" }}</p>
        </div>
      </div>
      <ul v-if="incoming.files?.length">
        <li v-for="f in incoming.files.slice(0, MAX_SHOWN)" :key="f">
          <Icon :name="fileVisual(f).icon" :size="16" /><span class="cut">{{ f }}</span>
        </li>
        <li v-if="incoming.files.length > MAX_SHOWN" class="muted">
          et {{ plural(incoming.files.length - MAX_SHOWN, "autre") }}
        </li>
      </ul>
      <div class="between small muted">
        <span>
          {{ plural(incoming.files?.length || 1, "fichier") }}, {{ formatSize(incoming.totalBytes) }}
        </span>
        <span class="num">Expire dans {{ left }} s</span>
      </div>
      <div class="time" :class="{ soon: left <= 5 }">
        <i :style="{ transform: `scaleX(${left / DECISION_SECONDS})` }"></i>
      </div>
      <div class="acts">
        <button type="button" class="btn" @click="respond(false)">Refuser</button>
        <button type="button" class="btn primary" @click="respond(true)">Accepter</button>
      </div>
    </template>
  </Dialog>
</template>
