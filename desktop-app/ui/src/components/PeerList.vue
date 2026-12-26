<script setup lang="ts">
// panneau des appareils : sélection multiple, actualisation, ajout par adresse
// IP (quand la découverte est bloquée) et bouton d'envoi, qui dit toujours ce
// qu'il va faire ou ce qui manque
import { computed, nextTick, ref } from "vue";
import { useFilesStore } from "../stores/files";
import { usePeersStore } from "../stores/peers";
import { useTransfersStore } from "../stores/transfers";
import { useUiStore } from "../stores/ui";
import { invoke } from "../tauri";
import { formatSize, plural } from "../utils";
import Icon from "./Icon.vue";
import Rows from "./Rows.vue";

const peersStore = usePeersStore();
const filesStore = useFilesStore();
const transfersStore = useTransfersStore();
const ui = useUiStore();

const manualOpen = ref(false);
const manualIp = ref("");
const manualError = ref("");
const manualInput = ref<HTMLInputElement | null>(null);
const sending = ref(false);

// je marque les appareils ajoutés par IP pour leur proposer un retrait
const isManual = (id: string) => id.startsWith("manual-");

async function openManual() {
  manualOpen.value = true;
  await nextTick();
  manualInput.value?.focus();
}

function closeManual() {
  manualOpen.value = false;
  manualError.value = "";
}

// j'ajoute un appareil par IP : le backend valide l'adresse (IPv4 privé)
async function addManual() {
  const ip = manualIp.value.trim();
  if (!ip) return;
  manualError.value = "";
  try {
    await invoke("add_peer", { ip });
    manualIp.value = "";
    closeManual();
    ui.say(`${ip} ajouté`);
  } catch (e) {
    console.error("add_peer error:", e);
    manualError.value = "Cette adresse n'est pas valide.";
  }
}

// je retire un appareil ajouté manuellement (backend + liste locale, sans
// attendre le polling)
async function removeManual(id: string) {
  try {
    await invoke("remove_peer", { id });
    peersStore.removePeer(id);
  } catch (e) {
    console.error("remove peer error:", e);
  }
}

const total = computed(() => filesStore.files.reduce((sum, f) => sum + (f.size ?? 0), 0));
// la taille d'un dossier n'est connue qu'à l'envoi : je ne montre pas un total
// qui serait faux
const totalKnown = computed(() => filesStore.files.every((f) => !f.isDir && f.size != null));

const canSend = computed(
  () => filesStore.files.length > 0 && peersStore.selectedPeers.length > 0 && !sending.value,
);

// j'envoie la liste vers chaque appareil coché, puis je montre la progression.
// Je ne vide la liste que si tous les envois sont partis.
async function sendFiles() {
  if (!canSend.value) return;
  sending.value = true;
  const paths = filesStore.files.map((f) => f.path);
  const names = filesStore.files.map((f) => f.name);
  const size = totalKnown.value ? total.value : 0;
  let failed = "";
  let started = 0;
  for (const peer of peersStore.selectedPeers) {
    try {
      await transfersStore.send(peer, paths, names, size);
      started++;
    } catch (e) {
      console.error("Erreur envoi vers", peer.id, ":", e);
      failed = peer.id;
    }
  }
  sending.value = false;
  if (failed) ui.say(`L'envoi vers ${failed} a échoué`);
  else filesStore.clearFiles();
  if (started) ui.view = "transfers";
}
</script>

<template>
  <aside class="devices panel appear" aria-label="Appareils">
    <header>
      <h2>
        Appareils<span data-peer-count>{{ peersStore.peers.length }}</span>
      </h2>
      <button
        type="button"
        class="ib"
        :class="{ spin: peersStore.scanning }"
        aria-label="Rafraîchir"
        @click="peersStore.refresh()"
      >
        <Icon name="sync" :size="16" />
      </button>
    </header>

    <Rows v-if="peersStore.peers.length" class="peers">
      <div v-for="p in peersStore.peers" :key="p.id" class="peer-line">
        <button
          type="button"
          class="peer"
          role="checkbox"
          :aria-checked="peersStore.selectedIds.has(p.id)"
          @click="peersStore.toggleSelection(p.id)"
        >
          <span class="avatar" aria-hidden="true">{{
            (p.id.trim().charAt(0) || "?").toUpperCase()
          }}</span>
          <span class="grow">
            <span class="cut">{{ isManual(p.id) ? "Ajouté par IP" : p.id }}</span>
            <span class="muted small num">{{ p.addr }}</span>
          </span>
          <span class="box"><Icon name="check" :size="14" /></span>
        </button>
        <button
          v-if="isManual(p.id)"
          type="button"
          class="ib"
          :aria-label="`Retirer ${p.addr}`"
          @click="removeManual(p.id)"
        >
          <Icon name="close" :size="16" />
        </button>
      </div>
    </Rows>
    <div v-else class="peers">
      <template v-if="peersStore.scanning">
        <div v-for="i in 3" :key="i" class="ghost" aria-hidden="true">
          <i></i><span><b></b><b></b></span>
        </div>
      </template>
      <div v-else class="nobody">
        <Icon name="phonelink-off" :size="28" />
        <p>Aucun appareil détecté</p>
        <p v-if="peersStore.discoveryError" class="ko small">
          La recherche a échoué : {{ peersStore.discoveryError }}
        </p>
        <p v-else class="muted small">Ouvrez Toolé sur une autre machine du même réseau.</p>
      </div>
    </div>

    <div class="byip">
      <button v-if="!manualOpen" type="button" class="quiet" @click="openManual">
        <Icon name="add" :size="16" />Ajouter par IP
      </button>
      <form v-else @submit.prevent="addManual" @keydown.esc="closeManual">
        <input
          ref="manualInput"
          v-model="manualIp"
          inputmode="decimal"
          autocomplete="off"
          spellcheck="false"
          placeholder="192.168.1.42"
          aria-label="Adresse IP de l'appareil"
          :aria-invalid="!!manualError"
        />
        <button type="submit" class="btn">Ajouter</button>
      </form>
      <p v-if="manualError" class="ko small" role="alert">{{ manualError }}</p>
    </div>

    <div class="go">
      <p>
        <template v-if="!filesStore.files.length">Ajoutez d'abord des fichiers</template>
        <template v-else-if="!peersStore.selectedPeers.length">Sélectionnez un appareil</template>
        <template v-else>
          {{ plural(filesStore.files.length, "élément") }}
          <span v-if="totalKnown" class="hide-s">({{ formatSize(total) }})</span>
          vers {{ plural(peersStore.selectedPeers.length, "appareil") }}
        </template>
      </p>
      <button type="button" class="btn primary" :disabled="!canSend" @click="sendFiles">
        <Icon name="send" :size="18" />Transférer
      </button>
    </div>
  </aside>
</template>
