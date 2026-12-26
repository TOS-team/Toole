<script setup lang="ts">
// page des paramètres : apparence, notifications, réseau et version installée
import { onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { useSettingsStore, GLOW_COLORS, type ThemeMode } from "../stores/settings";
import { useFirewallStore } from "../stores/firewall";
import { useUpdaterStore } from "../stores/updater";
import AboutModal from "./AboutModal.vue";
import FirewallCommands from "./FirewallCommands.vue";
import Icon from "./Icon.vue";
import UpdatePanel from "./UpdatePanel.vue";

const settings = useSettingsStore();
const firewall = useFirewallStore();
const updater = useUpdaterStore();
const about = ref(false);
const version = ref("");

// le guide de dépannage du site officiel, section pare-feu
const DEPANNAGE_URL = "https://toole-site.web.app/guide/index.html#/depannage";

const themes: { id: ThemeMode; label: string }[] = [
  { id: "auto", label: "Système" },
  { id: "dark", label: "Sombre" },
  { id: "light", label: "Clair" },
];

onMounted(async () => {
  // je lis la version de la release (tauri.conf.json), jamais en dur
  try {
    version.value = await getVersion();
  } catch (e) {
    console.error("get version error:", e);
  }
  // l'app analyse le pare-feu au démarrage ; je couvre l'ouverture directe
  firewall.check();
});
</script>

<template>
  <section class="pg">
    <header>
      <div>
        <h1>Paramètres</h1>
        <p class="sub">Apparence, notifications et réseau</p>
      </div>
    </header>

    <div class="content">
      <div v-if="firewall.needsAction" class="sect warn" role="alert">
        <h2>Le pare-feu empêche Toolé de recevoir</h2>
        <p class="muted">
          Lancez ces commandes dans un terminal{{
            firewall.status!.os === "windows" ? " administrateur" : ""
          }}
          pour ouvrir les ports.
        </p>
        <FirewallCommands :commands="firewall.status!.commands" />
        <p class="muted small mt-3">
          Toujours bloqué ?
          <a href="#" @click.prevent="openUrl(DEPANNAGE_URL)">Consultez le guide de dépannage</a>
        </p>
      </div>

      <UpdatePanel />

      <div class="sect">
        <div class="line">
          <h2>Thème</h2>
          <div class="seg">
            <button
              v-for="t in themes"
              :key="t.id"
              type="button"
              :aria-pressed="settings.theme === t.id"
              @click="settings.theme = t.id"
            >
              {{ t.label }}
            </button>
          </div>
        </div>
        <div class="line">
          <h2>Couleur</h2>
          <div class="sw">
            <button
              v-for="c in GLOW_COLORS"
              :key="c.id"
              type="button"
              :aria-label="c.label"
              :title="c.label"
              :aria-pressed="settings.glowColor === c.id"
              :style="{ background: c.accent }"
              @click="settings.glowColor = c.id"
            ></button>
          </div>
        </div>
        <div class="line">
          <h2>Lueur du fond</h2>
          <input v-model.number="settings.glow" type="range" min="0" max="100" aria-label="Lueur du fond" />
        </div>
      </div>

      <div class="sect">
        <div class="line">
          <div class="grow">
            <h2 id="notif-title">Notifications</h2>
            <p class="muted small">Quand Toolé n'est pas au premier plan</p>
          </div>
          <button
            type="button"
            class="tog"
            role="switch"
            aria-labelledby="notif-title"
            :aria-checked="settings.notifications"
            @click="settings.notifications = !settings.notifications"
          ></button>
        </div>
      </div>

      <div v-if="!firewall.needsAction" class="sect">
        <div class="line">
          <div>
            <h2>Réseau</h2>
            <p class="muted small">Ports UDP 58199 et 58200</p>
          </div>
          <span v-if="firewall.status" class="state ok">
            <Icon name="check" :size="15" />{{ firewall.status.active ? "Autorisés" : "Aucun pare-feu" }}
          </span>
          <span v-else class="muted small">
            {{ firewall.checked ? "État inconnu" : "Vérification…" }}
          </span>
        </div>
      </div>

      <div class="sect">
        <div class="line">
          <div class="grow">
            <h2>Toolé {{ version }}</h2>
            <p v-if="updater.status === 'error'" class="ko small" role="alert">{{ updater.error }}</p>
            <p v-else class="muted small">
              {{
                updater.status === "up-to-date"
                  ? "Dernière version installée"
                  : "Transfert de fichiers sur le réseau local"
              }}
            </p>
          </div>
          <div class="acts">
            <span v-if="updater.status === 'up-to-date'" class="state ok pop">
              <Icon name="check" :size="15" />À jour
            </span>
            <button type="button" class="btn" @click="about = true">À propos</button>
            <button
              v-if="['idle', 'checking', 'error'].includes(updater.status)"
              type="button"
              class="btn"
              :disabled="updater.busy"
              @click="updater.checkForUpdate(true)"
            >
              {{ updater.status === "checking" ? "Recherche…" : "Rechercher une mise à jour" }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <AboutModal :open="about" :version="version" @close="about = false" />
  </section>
</template>
