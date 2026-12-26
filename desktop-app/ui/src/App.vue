<script setup lang="ts">
// composant racine : il assemble la fenêtre (barre de titre, navigation, page,
// appareils), lance la découverte au montage et branche les événements Rust
import { onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "./tauri";
import { useFirewallStore } from "./stores/firewall";
import { usePeersStore } from "./stores/peers";
import { useSettingsStore } from "./stores/settings";
import { useTransfersStore } from "./stores/transfers";
import { useUiStore } from "./stores/ui";
import { useUpdaterStore } from "./stores/updater";
import HistoryPage from "./components/HistoryPage.vue";
import HomePage from "./components/HomePage.vue";
import IncomingTransferModal from "./components/IncomingTransferModal.vue";
import PeerList from "./components/PeerList.vue";
import SettingsPage from "./components/SettingsPage.vue";
import SidebarNav from "./components/SidebarNav.vue";
import TitleBar from "./components/TitleBar.vue";
import ToastBar from "./components/ToastBar.vue";
import TransferPage from "./components/TransferPage.vue";

const ui = useUiStore();
const peersStore = usePeersStore();
const transfersStore = useTransfersStore();
const settings = useSettingsStore();
const deviceId = ref("");

// les notifications partent de Rust : je lui transmets le réglage au démarrage
// puis à chaque changement
watch(
  () => settings.notifications,
  (enabled) => {
    invoke("set_notifications", { enabled }).catch(console.error);
  },
  { immediate: true },
);

onMounted(async () => {
  // je m'abonne d'abord : une demande peut arriver pendant le démarrage
  try {
    await transfersStore.startListening();
  } catch (e) {
    console.error("startListening error:", e);
  }
  try {
    await peersStore.startListening();
  } catch (e) {
    console.error("peers startListening error:", e);
  }
  try {
    deviceId.value = await invoke<string>("get_device_id");
  } catch (e) {
    console.error("get_device_id error:", e);
  }
  peersStore.markScanning();
  try {
    await invoke("start_discovery");
    peersStore.startPolling();
  } catch (e) {
    console.error("start_discovery error:", e);
  }
  // je vérifie silencieusement les mises à jour au lancement : si une nouvelle
  // version existe, l'utilisateur la verra dans Paramètres
  useUpdaterStore().checkForUpdate(false).catch(console.error);
  // je détecte un pare-feu qui bloquerait les ports UDP
  useFirewallStore().check();
});

// je coupe le polling et la découverte quand je quitte
function shutdown() {
  peersStore.stopPolling();
  invoke("stop_discovery").catch(console.error);
}

window.addEventListener("beforeunload", shutdown);
onUnmounted(() => {
  window.removeEventListener("beforeunload", shutdown);
  shutdown();
});
</script>

<template>
  <div class="window">
    <div class="shell" :inert="ui.dialogs > 0">
      <TitleBar />
      <div class="body">
        <SidebarNav />
        <main class="main panel">
          <TransferPage v-if="ui.view === 'transfers'" />
          <HistoryPage v-else-if="ui.view === 'history'" />
          <SettingsPage v-else-if="ui.view === 'settings'" />
          <HomePage v-else :hostname="deviceId" />
        </main>
        <PeerList v-if="ui.view === 'home'" />
      </div>
    </div>
    <ToastBar />
    <div id="overlay"></div>
    <IncomingTransferModal />
  </div>
</template>
