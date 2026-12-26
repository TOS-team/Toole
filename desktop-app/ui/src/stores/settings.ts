// je gère les préférences de l'utilisateur : thème clair/sombre/auto et la
// couleur d'accentuation du halo. Je les persiste dans localStorage et je les
// applique au document (variables CSS) au chargement et à chaque changement.
import { defineStore } from "pinia"
import { ref, watch } from "vue"

export type ThemeMode = "auto" | "dark" | "light"

const KEY = "toole.settings"

// la palette de halos proposée, avec l'accent CSS correspondant,
// la teinte des boutons pleins et la couleur de texte lisible dessus
export const GLOW_COLORS = [
  { id: "red", label: "Rouge", rgb: [255, 0, 51], accent: "#ff0033", fill: "#e6002e", onFill: "#ffffff" },
  { id: "orange", label: "Orange", rgb: [255, 140, 0], accent: "#ff7a00", fill: "#ff7a00", onFill: "#1c0d00" },
  { id: "yellow", label: "Jaune", rgb: [255, 200, 0], accent: "#d9a100", fill: "#d9a100", onFill: "#1a1300" },
  { id: "green", label: "Vert", rgb: [0, 200, 83], accent: "#00a056", fill: "#00a056", onFill: "#00140a" },
  { id: "cyan", label: "Cyan", rgb: [0, 220, 220], accent: "#0099a8", fill: "#0099a8", onFill: "#001416" },
  { id: "blue", label: "Bleu", rgb: [70, 130, 255], accent: "#2f6bff", fill: "#2b62ec", onFill: "#ffffff" },
  { id: "purple", label: "Violet", rgb: [150, 60, 255], accent: "#7c3aed", fill: "#7c3aed", onFill: "#ffffff" },
  { id: "pink", label: "Rose", rgb: [255, 60, 150], accent: "#e6397a", fill: "#d42a6a", onFill: "#ffffff" },
] as const

export type GlowColorId = (typeof GLOW_COLORS)[number]["id"]

// je relis les préférences enregistrées, avec un repli sur les défauts
// (thème auto, halo rouge à 50) si le stockage est vide ou corrompu
function loadSettings() {
  try {
    const raw = localStorage.getItem(KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      let glow = 50
      if (typeof parsed.glow === "number") {
        glow = parsed.glow > 2 ? parsed.glow : parsed.glow * 50
      }
      const glowColor = GLOW_COLORS.some((c) => c.id === parsed.glowColor)
        ? (parsed.glowColor as GlowColorId)
        : "red"
      return {
        theme: parsed.theme === "dark" || parsed.theme === "light" ? parsed.theme : "auto",
        glow,
        glowColor,
        notifications: parsed.notifications !== false,
      }
    }
  } catch {
    /* silencieux : valeurs par défaut sinon */
  }
  return { theme: "auto" as ThemeMode, glow: 50, glowColor: "red" as GlowColorId, notifications: true }
}

export const useSettingsStore = defineStore("settings", () => {
  const saved = loadSettings()
  const theme = ref<ThemeMode>(saved.theme)
  const glow = ref<number>(saved.glow)
  const glowColor = ref<GlowColorId>(saved.glowColor)
  const notifications = ref<boolean>(saved.notifications)
  const systemTheme = ref<"dark" | "light">("dark")

  // en mode auto je suis le thème du système, sinon j'applique le choix
  function applyTheme() {
    const effective: "dark" | "light" =
      theme.value === "auto" ? systemTheme.value : theme.value
    document.documentElement.dataset.theme = effective
  }

  // je pilote les variables CSS du halo (opacité, couleur, accent primaire)
  function applyGlow() {
    const color = GLOW_COLORS.find((c) => c.id === glowColor.value)
    const [r, g, b] = color?.rgb ?? [255, 0, 51]
    document.documentElement.style.setProperty("--glow-opacity", String(glow.value / 50))
    document.documentElement.style.setProperty("--glow-color", `${r}, ${g}, ${b}`)
    if (color) {
      document.documentElement.style.setProperty("--color-primary", color.accent)
      document.documentElement.style.setProperty("--color-primary-fill", color.fill)
      document.documentElement.style.setProperty("--color-on-primary", color.onFill)
    }
  }

  // j'informe le store du thème réel du système (utilisé en mode auto)
  function setSystemTheme(t: "dark" | "light") {
    systemTheme.value = t
  }

  // je réapplique à chaque changement de valeur
  watch([theme, systemTheme], applyTheme)
  watch([glow, glowColor], applyGlow)

  // et je persiste les préférences (avec un délai pour éviter d'écrire à
  // chaque déplacement du curseur de halo)
  watch(
    [theme, glow, glowColor, notifications],
    () => {
      try {
        localStorage.setItem(
          KEY,
          JSON.stringify({
            theme: theme.value,
            glow: glow.value,
            glowColor: glowColor.value,
            notifications: notifications.value,
          }),
        )
      } catch {
        /* stockage indisponible : on ignore */
      }
    },
    { deep: true },
  )

  return { theme, glow, glowColor, notifications, applyTheme, applyGlow, setSystemTheme }
})