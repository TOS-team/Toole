// je gère l'historique et l'état des transferts. Chaque événement émis par le
// processus Rust (progression, erreur, annulation...) met à jour un transfert,
// et je persiste dans localStorage l'historique ainsi que de quoi reprendre un
// envoi interrompu, même après un redémarrage.
import { defineStore } from "pinia"
import { ref, computed, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { invoke } from '../tauri'
import { formatSize, batchTitle } from '../utils'
import { usePeersStore } from './peers'
import { useUiStore } from './ui'

export interface Transfer {
  id: string
  status: 'pending' | 'incoming' | 'running' | 'done' | 'error' | 'cancelled' | 'refused'
  percent: number
  bytesSent: number
  totalBytes: number
  speed: string
  error?: string
  startTime: number
  peer?: string
  files?: string[]
  fileProgress?: FileProgress[]
  // sens du transfert : seul un envoi peut être repris depuis cette machine
  dir?: 'in' | 'out'
  // débit récent en octets/s, pour estimer le temps restant
  rate?: number
  // de quoi reprendre un envoi interrompu : les chemins choisis, l'adresse du
  // pair et les fichiers déjà arrivés, à ne pas renvoyer
  paths?: string[]
  addr?: string
  doneFiles?: string[]
  // visible sur la page Transferts : vrai depuis sa création jusqu'à ce que
  // l'utilisateur quitte la page une fois le transfert fini
  live?: boolean
}

export interface FileProgress {
  name: string
  bytesSent: number
  totalBytes: number
  percent: number
}

const KEY = 'toole.transfers'
const MAX_HISTORY = 200

// ancienneté maximale des mesures de débit : assez court pour suivre la
// réalité, assez long pour que l'affichage ne tremble pas
const RATE_WINDOW_MS = 3000

const strings = (v: unknown): string[] | undefined =>
  Array.isArray(v) ? v.filter((x): x is string => typeof x === 'string') : undefined

const TERMINAL: Transfer['status'][] = ['done', 'error', 'cancelled', 'refused']

// je relis l'historique persisté et je le valide entrée par entrée : les
// statuts inconnus deviennent des erreurs et les champs manquants ont des
// valeurs par défaut. Je tronque à MAX_HISTORY pour éviter de stocker trop.
function loadHistory(): Transfer[] {
  try {
    const raw = localStorage.getItem(KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    const loaded: Transfer[] = []
    for (const t of parsed) {
      if (!t || typeof t.id !== 'string') continue
      const status = TERMINAL.includes(t.status) ? t.status : 'error'
      loaded.push({
        id: t.id,
        status,
        percent: typeof t.percent === 'number' ? t.percent : 0,
        bytesSent: typeof t.bytesSent === 'number' ? t.bytesSent : 0,
        totalBytes: typeof t.totalBytes === 'number' ? t.totalBytes : 0,
        speed: status === 'error' ? 'Erreur' : typeof t.speed === 'string' ? t.speed : 'Terminé',
        error:
          !TERMINAL.includes(t.status)
            ? 'Interrompu par la fermeture de Toolé'
            : typeof t.error === 'string'
              ? t.error
              : undefined,
        startTime: typeof t.startTime === 'number' ? t.startTime : Date.now(),
        peer: typeof t.peer === 'string' ? t.peer : undefined,
        files: strings(t.files),
        dir: t.dir === 'in' || t.dir === 'out' ? t.dir : undefined,
        paths: strings(t.paths),
        addr: typeof t.addr === 'string' ? t.addr : undefined,
        doneFiles: strings(t.doneFiles),
        fileProgress: Array.isArray(t.fileProgress)
          ? t.fileProgress
              .filter(
                (f: unknown) =>
                  f &&
                  typeof f === 'object' &&
                  typeof (f as FileProgress).name === 'string',
              )
              .map((f: FileProgress) => ({
                name: f.name,
                bytesSent: typeof f.bytesSent === 'number' ? f.bytesSent : 0,
                totalBytes: typeof f.totalBytes === 'number' ? f.totalBytes : 0,
                percent: typeof f.percent === 'number' ? f.percent : 0,
              }))
          : undefined,
      })
    }
    return loaded.slice(-MAX_HISTORY)
  } catch {
    return []
  }
}

export const useTransfersStore = defineStore('transfers', () => {
  const transfers = ref<Transfer[]>(loadHistory())

  let saveTimer: ReturnType<typeof setTimeout> | null = null
  // je persiste les transferts terminés (l'historique) et les envois en cours :
  // si l'app se ferme au milieu, je les retrouve « interrompus » et reprenables
  function save() {
    saveTimer = null
    try {
      const kept = transfers.value
        .filter(t => TERMINAL.includes(t.status) || (t.dir === 'out' && t.paths?.length))
        .map(({ live: _live, rate: _rate, ...t }) => t)
      localStorage.setItem(KEY, JSON.stringify(kept.slice(-MAX_HISTORY)))
    } catch {
      /* stockage indisponible : on ignore */
    }
  }

  // pendant un transfert les changements sont continus : j'écris au plus une
  // fois par seconde. Au repos, je regroupe les changements sur 300 ms.
  watch(
    transfers,
    () => {
      const busy = transfers.value.some(t => t.status === 'running')
      if (saveTimer) {
        if (busy) return
        clearTimeout(saveTimer)
      }
      saveTimer = setTimeout(save, busy ? 1000 : 300)
    },
    { deep: true },
  )

  // je mesure le débit sur les dernières secondes : une moyenne depuis le début
  // compterait l'attente d'acceptation et les octets déjà là d'une reprise
  const samples = new Map<string, { at: number; bytes: number }[]>()
  function measure(id: string, bytes: number): number | undefined {
    const now = Date.now()
    const list = samples.get(id) ?? []
    list.push({ at: now, bytes })
    while (list.length > 2 && now - list[0].at > RATE_WINDOW_MS) list.shift()
    samples.set(id, list)
    const span = now - list[0].at
    if (span < 300) return undefined
    return Math.max(0, ((bytes - list[0].bytes) * 1000) / span)
  }

  const find = (id: string) => transfers.value.find(t => t.id === id)

  // je termine un transfert. Une annulation déjà affichée l'emporte sur
  // l'erreur réseau qu'elle provoque. Je ne garde de quoi reprendre que pour
  // un échec : le récepteur efface son fichier partiel après une annulation.
  function settle(id: string, status: Transfer['status'], patch: Partial<Transfer>): boolean {
    samples.delete(id)
    const before = find(id)?.status
    if (status !== 'done' && before && TERMINAL.includes(before)) return false
    const rest = status === 'error' ? {} : { paths: undefined, doneFiles: undefined }
    upsert(id, { status, rate: undefined, ...rest, ...patch })
    return true
  }

  // je crée le transfert s'il n'existe pas (en pending) puis j'applique le
  // patch des champs reçus de l'événement
  function upsert(id: string, patch: Partial<Transfer>) {
    const idx = transfers.value.findIndex(t => t.id === id)
    if (idx >= 0) {
      Object.assign(transfers.value[idx], patch)
    } else {
      transfers.value.push({
        id,
        status: 'pending',
        percent: 0,
        bytesSent: 0,
        totalBytes: 0,
        speed: '0 o/s',
        startTime: Date.now(),
        live: true,
        ...patch,
      })
    }
  }

  function remove(id: string) {
    transfers.value = transfers.value.filter(t => t.id !== id)
  }

  // j'efface l'historique mais je garde les transferts toujours en cours,
  // y compris les demandes d'acceptation encore affichées (sinon la carte
  // Accepter/Refuser disparaît sous les pieds de l'utilisateur)
  function clearHistory() {
    transfers.value = transfers.value.filter(
      t => t.status === 'pending' || t.status === 'running' || t.status === 'incoming',
    )
  }

  // je remets une entrée retirée par erreur, à sa place d'origine
  function restore(entry: Transfer, index: number) {
    if (find(entry.id)) return
    transfers.value.splice(index, 0, entry)
  }

  // une fois la page quittée, les transferts finis ne restent que dans
  // l'historique
  function dismissSettled() {
    for (const t of transfers.value) if (TERMINAL.includes(t.status)) t.live = false
  }

  let receiverPort: number | null = null

  // je lance un envoi et je mémorise de quoi le reprendre. `skip` contient les
  // fichiers déjà arrivés lors d'une tentative précédente.
  async function send(
    peer: { id: string; addr: string },
    paths: string[],
    files: string[],
    totalBytes = 0,
    skip: string[] = [],
  ): Promise<string> {
    // le port vient du backend : une seule constante, jamais recopiée ici
    receiverPort ??= await invoke<number>('get_receiver_port')
    const id = await invoke<string>('send_files', {
      paths,
      peerAddr: `${peer.addr}:${receiverPort}`,
      peerId: peer.id,
      skip,
    })
    // les premiers événements ont pu arriver avant la réponse : je complète la
    // carte sans écraser ce qu'ils ont déjà apporté
    const seen = find(id)
    upsert(id, {
      dir: 'out',
      peer: peer.id,
      addr: peer.addr,
      files,
      paths,
      doneFiles: [...new Set([...skip, ...(seen?.doneFiles ?? [])])],
      totalBytes: seen?.totalBytes || totalBytes,
    })
    return id
  }

  const canResume = (t: Transfer) => t.status === 'error' && t.dir === 'out' && !!t.paths?.length

  const resuming = new Set<string>()

  // je reprends un envoi interrompu : la nouvelle tentative remplace l'ancienne
  // carte et repart de la progression déjà acquise
  async function resume(id: string) {
    const old = find(id)
    if (!old || !canResume(old) || resuming.has(id)) return
    // l'appareil a pu changer d'adresse depuis : je préfère celle du moment
    const addr = usePeersStore().peers.find(p => p.id === old.peer)?.addr ?? old.addr
    if (!old.peer || !addr) return
    resuming.add(id)
    try {
      const next = await send(
        { id: old.peer, addr },
        old.paths!,
        old.files ?? [],
        old.totalBytes,
        old.doneFiles,
      )
      if (!find(next)?.bytesSent) {
        upsert(next, { bytesSent: old.bytesSent, percent: old.percent, totalBytes: old.totalBytes })
      }
      remove(id)
    } catch (e) {
      console.error('resume error:', e)
      useUiStore().say('La reprise a échoué')
    } finally {
      resuming.delete(id)
    }
  }

  // je demande l'annulation au processus Rust. Je mets d'abord la carte à jour
  // (optimiste) pour éviter un double clic ; en cas d'erreur je restaure.
  async function cancel(id: string) {
    const before = find(id)
    if (!before) return
    const { status, speed, paths, doneFiles } = before
    settle(id, 'cancelled', { speed: 'Annulé' })
    try {
      await invoke('cancel_transfer', { transferId: id })
      useUiStore().say('Transfert annulé')
    } catch (e) {
      console.error('cancel error:', e)
      upsert(id, { status, speed, paths, doneFiles })
    }
  }

  // je m'abonne aux événements de transfert émis par le processus Rust
  async function startListening() {
    const ui = useUiStore()
    const title = (id: string) => batchTitle(find(id)?.files, id)
    const settled = (id: string) => {
      const s = find(id)?.status
      return !!s && TERMINAL.includes(s)
    }

    await listen<string>('tool://transfer/start', (event) => {
      if (settled(event.payload)) return
      upsert(event.payload, { status: 'running' })
    })

    // un transfert entrant attend la validation de l'utilisateur : je crée la
    // carte en statut 'incoming' avec les infos du lot (émetteur, taille,
    // fichiers) pour afficher les boutons accepter / refuser
    await listen<{
      transfer_id: string
      sender: string
      total_bytes: number
      files: string[]
    }>('tool://transfer/incoming', (event) => {
      const { transfer_id, sender, total_bytes, files } = event.payload
      upsert(transfer_id, {
        status: 'incoming',
        dir: 'in',
        peer: sender,
        totalBytes: total_bytes,
        files,
        percent: 0,
        bytesSent: 0,
        speed: 'En attente de validation…',
      })
    })

    await listen<string>('tool://transfer/refused', (event) => {
      // si la demande était encore affichée, personne n'a répondu à temps
      const t = find(event.payload)
      const expired = t?.status === 'incoming'
      if (!settle(event.payload, 'refused', { speed: 'Refusé' })) return
      if (expired) ui.say('La demande a expiré')
      else if (t?.dir === 'out') ui.say(`${t.peer} a refusé le transfert`)
    })

    await listen<{ transfer_id: string; bytes_sent: number; total_bytes: number; percent: number }>(
      'tool://transfer/progress',
      (event) => {
        const { transfer_id, bytes_sent, total_bytes, percent } = event.payload
        // un dernier événement peut suivre l'annulation : je ne ranime rien
        if (settled(transfer_id)) return
        const rate = measure(transfer_id, bytes_sent) ?? find(transfer_id)?.rate

        upsert(transfer_id, {
          status: 'running',
          bytesSent: bytes_sent,
          totalBytes: total_bytes,
          percent,
          rate,
          speed: rate ? `${formatSize(rate)}/s` : '',
        })
      }
    )

    // je mets à jour la barre de progression du fichier en cours, en la
    // créant si on ne l'a pas encore vue
    await listen<{
      transfer_id: string
      file_name: string
      file_bytes_sent: number
      file_total_bytes: number
      percent: number
    }>('tool://transfer/file_progress', (event) => {
      const { transfer_id, file_name, file_bytes_sent, file_total_bytes, percent } = event.payload
      const t = transfers.value.find(x => x.id === transfer_id)
      if (!t || settled(transfer_id)) return
      const list = t.fileProgress ?? []
      const idx = list.findIndex(f => f.name === file_name)
      const entry = { name: file_name, bytesSent: file_bytes_sent, totalBytes: file_total_bytes, percent }
      if (idx >= 0) list[idx] = entry
      else list.push(entry)
      upsert(transfer_id, { status: 'running', fileProgress: [...list] })
    })

    // je note chaque fichier arrivé : une reprise ne le renverra pas
    await listen<{ transfer_id: string; path: string }>('tool://transfer/file_done', (event) => {
      const { transfer_id, path } = event.payload
      upsert(transfer_id, { doneFiles: [...(find(transfer_id)?.doneFiles ?? []), path] })
    })

    await listen<string>('tool://transfer/done', (event) => {
      const total = find(event.payload)?.totalBytes ?? 0
      settle(event.payload, 'done', { percent: 100, bytesSent: total, speed: 'Terminé' })
      if (ui.view !== 'transfers') ui.say(`${title(event.payload)} : envoi terminé`)
    })

    await listen<string>('tool://transfer/cancel', (event) => {
      if (settle(event.payload, 'cancelled', { speed: 'Annulé' }))
        ui.say("Transfert annulé par l'autre appareil")
    })

    await listen<{ transfer_id: string; error: string }>('tool://transfer/error', (event) => {
      const id = event.payload.transfer_id
      if (!settle(id, 'error', { error: event.payload.error, speed: 'Erreur' })) return
      if (ui.view !== 'transfers') ui.say(`${title(id)} : transfert interrompu`)
    })

    await listen<{ transfer_id: string; peer: string; bytes: number; files: string[] }>(
      'tool://transfer/received',
      (event) => {
        settle(event.payload.transfer_id, 'done', {
          dir: 'in',
          percent: 100,
          bytesSent: event.payload.bytes,
          totalBytes: event.payload.bytes,
          speed: 'Terminé',
          peer: event.payload.peer,
          files: event.payload.files,
        })
        if (ui.view !== 'transfers')
          ui.say(`${title(event.payload.transfer_id)} : réception terminée`)
      },
    )
  }

  // je réponds à une demande d'acceptation (accepter / refuser le transfert)
  async function respond(id: string, accepted: boolean) {
    await invoke("respond_transfer", { transferId: id, accepted })
  }

  // je compte les transferts encore actifs (badge de la barre latérale) :
  // les envois en attente de validation et les demandes entrantes comptent
  const activeCount = computed(
    () =>
      transfers.value.filter(t =>
        t.status === 'running' || t.status === 'pending' || t.status === 'incoming',
      ).length,
  )

  // la page Transferts montre le plus récent en premier ; les demandes
  // entrantes ont leur propre dialogue
  const liveTransfers = computed(() =>
    transfers.value.filter(t => t.live && !['incoming', 'cancelled', 'refused'].includes(t.status)).reverse(),
  )
  const history = computed(() =>
    transfers.value.filter(t => TERMINAL.includes(t.status)).reverse(),
  )

  return {
    transfers,
    liveTransfers,
    history,
    send,
    resume,
    canResume,
    cancel,
    restore,
    dismissSettled,
    upsert,
    remove,
    clearHistory,
    startListening,
    respond,
    activeCount,
  }
})
