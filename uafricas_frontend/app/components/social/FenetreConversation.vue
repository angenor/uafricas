<script setup lang="ts">
import type { MembreLightAPI } from '~/composables/useAmis'
import type { MessageAPI, TraductionMessageAPI } from '~/composables/useMessagerie'
import { ANIMAUX, type Animal } from '~/utils/reactionsFil'
import { useUserStore } from '~/stores/user'
import { heureDansPays } from '~/utils/fuseauPays'

const props = defineProps<{
  ami: MembreLightAPI
  verrouillee?: boolean
  /** Présence (maquette § 7) : en ligne, ou vu pour la dernière fois. */
  enLigne?: boolean
  vuAt?: string | null
  /** Pays de résidence de l'ami : son heure locale dans l'en-tête. */
  iso2?: string | null
}>()

defineEmits<{ (e: 'retour'): void }>()

const userStore = useUserStore()
const { t, locale } = useI18n()
const { localeIntl, formaterHeure, formaterDateCourte } = useFormatLocale()
const nomTerritoire = useNomTerritoire()
const { appeler } = useAppels()

/** Ce que les deux partagent (Afroconnect) : un lieu aux mêmes années, des amis en commun. */
const { croisees, trace } = useCroisees()
const enCommun = computed(() => {
  const p = croisees.value.find(c => c.ami_id === props.ami.id)
  return p ? [trace(p), p.amis_communs ? t('afroconnect.croisees.amis_communs', { n: p.amis_communs }, p.amis_communs) : ''].filter(Boolean).join(' · ') : ''
})

// « En ligne · 22:19, Sénégal » ou « Actif il y a 12 min ».
const maintenant = ref(Date.now())
let horloge: ReturnType<typeof setInterval> | null = null
onMounted(() => { horloge = setInterval(() => { maintenant.value = Date.now() }, 30_000) })
onBeforeUnmount(() => { if (horloge) clearInterval(horloge) })

const statut = computed(() => {
  if (props.enLigne) return t('social.messagerie.en_ligne')
  if (!props.vuAt) return ''
  const minutes = Math.max(1, Math.round((maintenant.value - new Date(props.vuAt).getTime()) / 60_000))
  if (minutes < 60) return t('social.messagerie.actif_minutes', { n: minutes })
  if (minutes < 24 * 60) return t('social.messagerie.actif_heures', { n: Math.round(minutes / 60) })
  if (minutes < 48 * 60) return t('social.messagerie.actif_hier')
  return t('social.messagerie.actif_le', { date: formaterDateCourte(props.vuAt) })
})
const heureLa = computed(() => {
  void maintenant.value
  const h = heureDansPays(props.iso2, localeIntl.value)
  return h ? `${h}, ${nomTerritoire(props.iso2 ?? '', props.iso2)}` : null
})
const { conversations, messages, chargementMessages, ouvrirConversation, fermerConversation, envoyerMessage, supprimerMessage, reagirMessage, envoyerAnimal, envoyerMedia, ecritPar, signalerEcriture, traductionOuverte, chargerEtatTraduction, traduireMessage } = useMessagerie()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const urlFichier = (m: MessageAPI) => (m.media_url ? `${apiBase}${m.media_url}` : '')

// ── Photo, animal, message vocal (maquette § 7.4 ; migration 93) ──
const erreurEnvoi = ref('')
const panneauAnimaux = ref(false)
const choixPhoto = ref<HTMLInputElement | null>(null)

async function envoyerPhoto(e: Event) {
  const champ = e.target as HTMLInputElement
  const f = champ.files?.[0]
  champ.value = ''
  if (!f || envoiEnCours.value) return
  erreurEnvoi.value = ''
  envoiEnCours.value = true
  const r = await envoyerMedia(props.ami.id, 'photo', f, f.name, brouillon.value.trim())
  envoiEnCours.value = false
  if (typeof r === 'string') erreurEnvoi.value = r || t('social.messagerie.envoi_echec')
  else brouillon.value = ''
  defilerEnBas()
}

async function choisirAnimal(a: Animal) {
  panneauAnimaux.value = false
  if (envoiEnCours.value) return
  envoiEnCours.value = true
  await envoyerAnimal(props.ami.id, a)
  envoiEnCours.value = false
  defilerEnBas()
}

// Enregistrement : MediaRecorder, deux minutes au plus, annulable.
const enreg = ref<number | null>(null)
let enregistreur: MediaRecorder | null = null
let morceaux: Blob[] = []
let minuteurEnreg: ReturnType<typeof setInterval> | null = null
let envoyerALaFin = false
const peutEnregistrer = computed(() => import.meta.client && typeof MediaRecorder !== 'undefined' && !!navigator.mediaDevices?.getUserMedia)

async function commencerVoix() {
  erreurEnvoi.value = ''
  try {
    const flux = await navigator.mediaDevices.getUserMedia({ audio: true })
    morceaux = []
    envoyerALaFin = false
    enregistreur = new MediaRecorder(flux)
    enregistreur.ondataavailable = (ev) => { if (ev.data.size) morceaux.push(ev.data) }
    enregistreur.onstop = async () => {
      flux.getTracks().forEach(p => p.stop())
      if (minuteurEnreg) clearInterval(minuteurEnreg)
      enreg.value = null
      if (!envoyerALaFin || !morceaux.length) return
      const type = enregistreur?.mimeType || 'audio/webm'
      const blob = new Blob(morceaux, { type })
      envoiEnCours.value = true
      const r = await envoyerMedia(props.ami.id, 'voix', blob, type.includes('mp4') ? 'voix.m4a' : 'voix.webm')
      envoiEnCours.value = false
      if (typeof r === 'string') erreurEnvoi.value = r || t('social.messagerie.envoi_echec')
      defilerEnBas()
    }
    enregistreur.start()
    enreg.value = 0
    minuteurEnreg = setInterval(() => {
      enreg.value = (enreg.value ?? 0) + 1
      if (enreg.value >= 120) terminerVoix(true)
    }, 1000)
  }
  catch {
    erreurEnvoi.value = t('social.messagerie.micro_refuse')
  }
}
function terminerVoix(envoyer: boolean) {
  envoyerALaFin = envoyer
  if (enregistreur?.state === 'recording') enregistreur.stop()
}
onBeforeUnmount(() => terminerVoix(false))
const duree = (s: number) => `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`

// Lecture d'un message vocal : un seul à la fois.
const lecteur = ref<HTMLAudioElement | null>(null)
const enLecture = ref<string | null>(null)
const avance = ref(0)
function ecouter(m: MessageAPI) {
  if (enLecture.value === m.id) { lecteur.value?.pause(); enLecture.value = null; return }
  lecteur.value?.pause()
  const a = new Audio(urlFichier(m))
  a.ontimeupdate = () => { avance.value = a.duration ? a.currentTime / a.duration : 0 }
  a.onended = () => { enLecture.value = null; avance.value = 0 }
  a.play().catch(() => { enLecture.value = null })
  lecteur.value = a
  enLecture.value = m.id
  avance.value = 0
}
onBeforeUnmount(() => lecteur.value?.pause())
/** Barres de l'onde, fixes pour un message donné. */
const onde = (id: string) => Array.from({ length: 22 }, (_, k) => 30 + ((id.charCodeAt(k % id.length) * 7 + k * 13) % 8) * 9)

// ── Réagir à un message (fil v2, étape 8) ──
const RAPIDES: Animal[] = ['jaime', 'jadore', 'rire', 'emerveille', 'tendresse', 'bravo']
const palette = ref<string | null>(null)
const tousLesAnimaux = ref(false)
const nomAnimal = (a: string) => t(`accueil.animaux.noms.${a}`)
const maReaction = (m: MessageAPI) => m.reactions?.find(r => r.membre_id === moi.value)?.animal ?? null
const basculerPalette = (id: string) => {
  tousLesAnimaux.value = false
  palette.value = palette.value === id ? null : id
}
const reagir = async (id: string, animal: Animal | null) => {
  palette.value = null
  await reagirMessage(id, animal)
}
let minuteurAppui: ReturnType<typeof setTimeout> | null = null
const appuiLong = (m: MessageAPI) => {
  if (m.supprime) return
  annulerAppui()
  minuteurAppui = setTimeout(() => basculerPalette(m.id), 450)
}
const annulerAppui = () => {
  if (minuteurAppui) clearTimeout(minuteurAppui)
  minuteurAppui = null
}
onBeforeUnmount(annulerAppui)

// Contexte annonce : conversation née d'un contact du Marché Africain
const conversationCourante = computed(() =>
  conversations.value.find(c => c.ami.id === props.ami.id),
)

const CONTENU_MAX = 2000
const brouillon = ref('')
const envoiEnCours = ref(false)
const filRef = ref<HTMLElement | null>(null)

const moi = computed(() => userStore.user?.id)
const peutEnvoyer = computed(() =>
  !props.verrouillee && brouillon.value.trim().length > 0 && brouillon.value.length <= CONTENU_MAX,
)

const defilerEnBas = async () => {
  await nextTick()
  if (filRef.value) filRef.value.scrollTop = filRef.value.scrollHeight
}

// ── Répondre à un message (maquette : « citer ») ──
const cite = ref<MessageAPI | null>(null)
const champ = ref<HTMLTextAreaElement | null>(null)
const extraitDe = (genre: string | undefined, contenu: string | null | undefined): string => {
  if (genre === 'photo') return t('social.messagerie.apercu.photo')
  if (genre === 'voix') return t('social.messagerie.apercu.voix')
  if (genre === 'animal') return t('social.messagerie.apercu.animal')
  if (genre === 'supprime') return t('social.messagerie.message_supprime')
  return contenu ?? ''
}
const auteurDe = (id: string) => id === moi.value ? t('social.messagerie.vous') : props.ami.prenom
const citer = (m: MessageAPI) => {
  cite.value = m
  palette.value = null
  nextTick(() => champ.value?.focus())
}

// ── Traduire un message reçu (maquette : « Traduire du wolof ») ──
// Le serveur ne garde rien : la traduction vit le temps de cette fenêtre.
const traductions = ref<Record<string, TraductionMessageAPI>>({})
const montreTraduit = ref<Record<string, boolean>>({})
const enTraduction = ref<string | null>(null)
const echecTraduction = ref<{ id: string, texte: string } | null>(null)
chargerEtatTraduction()
const traduisible = (m: MessageAPI) => traductionOuverte.value === true && m.expediteur_id !== moi.value
  && !m.supprime && (m.genre ?? 'texte') === 'texte' && !!m.contenu?.trim()
async function traduire(m: MessageAPI) {
  const deja = traductions.value[m.id]
  if (deja) {
    if (!deja.deja_traduit) montreTraduit.value[m.id] = !montreTraduit.value[m.id]
    return
  }
  if (enTraduction.value) return
  enTraduction.value = m.id
  echecTraduction.value = null
  const r = await traduireMessage(m.id, locale.value)
  enTraduction.value = null
  if (r && r !== 'plafond') {
    traductions.value[m.id] = r
    montreTraduit.value[m.id] = !r.deja_traduit
  }
  else {
    echecTraduction.value = { id: m.id, texte: t(r === 'plafond' ? 'social.messagerie.traduction_plafond' : 'social.messagerie.traduction_echec') }
  }
}
const libelleTraduction = (m: MessageAPI) => {
  if (enTraduction.value === m.id) return t('social.messagerie.traduction_en_cours')
  const tr = traductions.value[m.id]
  if (!tr) return t('social.messagerie.traduire')
  if (tr.deja_traduit) return t('social.messagerie.deja_votre_langue')
  return montreTraduit.value[m.id] ? t('social.messagerie.traduit_de', { source: tr.langue_source }) : t('social.messagerie.voir_traduction')
}

// « … écrit » : signalé à l'ami pendant la frappe, au plus toutes les 3 s.
watch(brouillon, (v) => { if (v.trim()) signalerEcriture(props.ami.id) })
const amiEcrit = computed(() => !!ecritPar.value[props.ami.id])
watch(amiEcrit, (v) => { if (v) defilerEnBas() })

// « Vu » : sous mon dernier message, s'il est lu et que l'ami n'a pas répondu depuis.
const vuDernier = computed(() => {
  const d = messages.value[messages.value.length - 1]
  return !!d && d.expediteur_id === moi.value && !!d.lu_at && !d.supprime
})

const envoyer = async () => {
  if (!peutEnvoyer.value || envoiEnCours.value) return
  const contenu = brouillon.value
  const reponseA = cite.value?.id
  brouillon.value = ''
  cite.value = null
  envoiEnCours.value = true
  await envoyerMessage(props.ami.id, contenu, reponseA)
  envoiEnCours.value = false
  defilerEnBas()
}

const heure = (iso: string): string =>
  formaterHeure(iso)

// Charger la conversation à l'ouverture et défiler en bas dès l'arrivée de messages
onMounted(async () => {
  await ouvrirConversation(props.ami.id)
  defilerEnBas()
})

onBeforeUnmount(() => fermerConversation())

watch(() => messages.value.length, defilerEnBas)

// ── La fiche de l'ami, ouverte dans la fenêtre (maquette : clic sur l'en-tête) ──
const profilOuvert = ref(false)

// ── Séparateurs de jour : « Aujourd'hui », « Hier », puis la date ──
const jourDe = (iso: string) => new Date(iso).toDateString()
const jourChange = (i: number) => i === 0 || jourDe(messages.value[i]!.created_at) !== jourDe(messages.value[i - 1]!.created_at)
const libelleJour = (iso: string) => {
  const d = new Date(iso)
  const n = new Date()
  if (d.toDateString() === n.toDateString()) return t('social.messagerie.aujourdhui')
  const hier = new Date(n)
  hier.setDate(n.getDate() - 1)
  if (d.toDateString() === hier.toDateString()) return t('social.messagerie.hier')
  return formaterDateCourte(iso)
}

// ── Réponses rapides : seulement quand le dernier mot est celui de l'ami ──
const rapides = computed(() => {
  const d = messages.value[messages.value.length - 1]
  if (!d || d.expediteur_id === moi.value || d.supprime || props.verrouillee) return []
  return ['a', 'b', 'c'].map(k => t(`social.messagerie.rapides.${k}`))
})
const direRapide = async (texte: string) => {
  if (envoiEnCours.value) return
  envoiEnCours.value = true
  await envoyerMessage(props.ami.id, texte)
  envoiEnCours.value = false
  defilerEnBas()
}
</script>

<template>
  <div class="relative flex h-full flex-col">
    <!-- En-tête (maquette § 7.3) : visage, nom, présence et heure locale ;
         appel vocal et vidéo. Le retour n'existe que sur téléphone. -->
    <header class="flex min-h-14 shrink-0 items-center gap-0.5 border-b border-af-bordure ps-2 pe-1.5">
      <button
        type="button"
        class="grid size-10 place-items-center rounded-full text-af-encre hover:bg-af-fond min-[761px]:hidden"
        :aria-label="t('social.messagerie.revenir_liste')"
        @click="$emit('retour')"
      >
        <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current rtl:-scale-x-100" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 6l-6 6 6 6" /></svg>
      </button>
      <button type="button" class="flex min-w-0 flex-1 items-center gap-2.5 rounded-lg px-1.5 py-1 text-start hover:bg-af-fond" :title="t('social.messagerie.voir_profil', { nom: `${ami.prenom} ${ami.nom}` })" :aria-label="t('social.messagerie.voir_profil', { nom: `${ami.prenom} ${ami.nom}` })" @click="profilOuvert = true">
        <span class="relative shrink-0">
          <AfricansAvatar :nom="`${ami.prenom} ${ami.nom}`" :src="urlMedia(ami.photoUrl)" :taille="34" />
          <i v-if="enLigne" class="absolute -end-0.5 -bottom-0.5 size-2.5 rounded-full bg-af-vert ring-2 ring-af-surface" aria-hidden="true" />
        </span>
        <span class="grid min-w-0">
          <b class="truncate text-[15px]/[1.2] font-bold text-af-encre">{{ ami.prenom }} {{ ami.nom }}<AfricansPointIdentification :membre="ami.id" class="ms-1" /></b>
          <small class="truncate text-[12.5px] text-af-atone">
            <span :class="enLigne && 'font-semibold text-af-vert'">{{ statut }}</span><template v-if="heureLa"><template v-if="statut"> · </template>{{ heureLa }}</template>
          </small>
        </span>
      </button>
      <button type="button" class="grid size-10 place-items-center rounded-full text-af-encre hover:bg-af-fond" :aria-label="t('social.messagerie.appel_vocal', { prenom: ami.prenom })" :title="t('social.messagerie.appel_vocal', { prenom: ami.prenom })" @click="appeler(ami.id, false)">
        <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 4h4l2 5-2.5 1.5a11 11 0 0 0 5 5L15 13l5 2v4a2 2 0 0 1-2 2A16 16 0 0 1 3 6a2 2 0 0 1 2-2" /></svg>
      </button>
      <button type="button" class="grid size-10 place-items-center rounded-full text-af-encre hover:bg-af-fond" :aria-label="t('social.messagerie.appel_video', { prenom: ami.prenom })" :title="t('social.messagerie.appel_video', { prenom: ami.prenom })" @click="appeler(ami.id, true)">
        <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 10l4.55-2.28A1 1 0 0 1 21 8.62v6.76a1 1 0 0 1-1.45.9L15 14M3 8a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" /></svg>
      </button>
    </header>

    <!-- Contexte annonce (Marché Africain) -->
    <NuxtLink
      v-if="conversationCourante?.annonce"
      :to="`/marche-africain/${conversationCourante.annonce.id}`"
      class="flex shrink-0 items-center gap-2 border-b border-af-bordure bg-af-fond px-3 py-1.5 text-xs text-af-chocolat transition-colors hover:bg-af-sable"
    >
      <font-awesome-icon icon="fa-solid fa-tag" class="w-3 h-3" />
      <span class="truncate">{{ t('social.messagerie.a_propos_de', { titre: conversationCourante.annonce.titre }) }}</span>
    </NuxtLink>

    <NuxtLink v-if="enCommun" to="/retrouve-amis/route" class="flex shrink-0 items-center gap-2 border-b border-af-bordure bg-af-fond px-3 py-1.5 text-[12px]/[1.35] text-af-corps hover:bg-af-sable">
      <font-awesome-icon icon="fa-solid fa-location-dot" class="shrink-0 text-af-chocolat" aria-hidden="true" />
      <span><b class="font-semibold text-af-encre">{{ t('afroconnect.messagerie.en_commun') }}</b> {{ enCommun }}</span>
    </NuxtLink>

    <!-- Fil de messages -->
    <div ref="filRef" class="flex-1 space-y-2 overflow-y-auto bg-af-surface px-3 py-3">
      <div v-if="chargementMessages" class="flex justify-center py-8">
        <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin text-xl text-af-chocolat" />
      </div>

      <template v-else>
        <p v-if="messages.length === 0" class="text-center text-xs text-af-atone py-8">
          {{ t('social.messagerie.aucun_message_bonjour', { prenom: ami.prenom }) }}
        </p>

        <template v-for="(m, i) in messages" :key="m.id">
        <p v-if="jourChange(i)" class="py-1 text-center text-[11.5px] font-semibold text-af-atone">{{ libelleJour(m.created_at) }}</p>
        <div
          class="flex group"
          :class="m.expediteur_id === moi ? 'justify-end' : 'justify-start'"
        >
          <div class="relative flex items-end gap-1 max-w-[78%]" :class="m.expediteur_id === moi ? 'flex-row' : 'flex-row-reverse'">
            <!-- Bouton supprimer (ses propres messages, non supprimés) -->
            <button
              v-if="m.expediteur_id === moi && !m.supprime"
              type="button"
              class="opacity-0 group-hover:opacity-100 focus:opacity-100 p-1 text-af-atone-2 hover:text-af-faux transition shrink-0"
              :aria-label="t('social.messagerie.supprimer_message')"
              @click="supprimerMessage(m.id)"
            >
              <font-awesome-icon icon="fa-solid fa-trash" class="text-[11px]" />
            </button>
            <!-- Réagir : au survol, ou par un appui long sur téléphone -->
            <button
              v-if="!m.supprime"
              type="button"
              class="opacity-0 group-hover:opacity-100 focus:opacity-100 p-1 text-af-atone-2 hover:text-af-chocolat transition shrink-0"
              :class="palette === m.id && 'opacity-100'"
              :aria-label="t('accueil.animaux.reagir')"
              :aria-expanded="palette === m.id"
              @click="basculerPalette(m.id)"
            >
              <font-awesome-icon icon="fa-solid fa-face-smile" class="text-[13px]" />
            </button>
            <!-- Répondre en citant ce message -->
            <button
              v-if="!m.supprime && !verrouillee"
              type="button"
              class="opacity-0 group-hover:opacity-100 focus:opacity-100 p-1 text-af-atone-2 hover:text-af-chocolat transition shrink-0"
              :aria-label="t('social.messagerie.repondre')"
              :title="t('social.messagerie.repondre')"
              @click="citer(m)"
            >
              <font-awesome-icon icon="fa-solid fa-reply" class="text-[12px] rtl:-scale-x-100" />
            </button>

            <div class="flex min-w-0 flex-col" :class="m.expediteur_id === moi ? 'items-end' : 'items-start'">
              <div
                class="rounded-lg px-3.5 py-2 text-sm break-words select-text"
                :class="m.genre === 'animal' && !m.supprime
                  ? 'bg-transparent px-0! py-0! text-af-atone'
                  : m.expediteur_id === moi
                    ? 'bg-af-chocolat text-af-surface rounded-ee-sm'
                    : 'bg-af-sable text-af-encre rounded-es-sm'"
                @touchstart.passive="appuiLong(m)"
                @touchend="annulerAppui"
                @touchmove.passive="annulerAppui"
              >
                <span v-if="m.reponse_a && !m.supprime" class="mb-1 block rounded-sm border-s-2 border-current bg-af-encre/[0.06] py-0.5 ps-2 pe-1.5 text-[12px] opacity-85">
                  <b class="block font-semibold">{{ auteurDe(m.reponse_a.expediteur_id) }}</b>
                  <span class="line-clamp-2">{{ extraitDe(m.reponse_a.genre, m.reponse_a.extrait) }}</span>
                </span>
                <span v-if="m.supprime" class="italic opacity-70">
                  <font-awesome-icon icon="fa-solid fa-ban" class="me-1 text-[11px]" />{{ t('social.messagerie.message_supprime') }}
                </span>
                <template v-else-if="m.genre === 'photo'">
                  <a :href="urlFichier(m)" target="_blank" rel="noopener" class="-mx-2 -mt-1 mb-1 block overflow-hidden rounded">
                    <img :src="urlFichier(m)" :alt="t('social.messagerie.photo')" class="max-h-64 w-full max-w-60 object-cover" loading="lazy">
                  </a>
                  <SocialTexteMessage v-if="m.contenu" :texte="m.contenu" />
                </template>
                <template v-else-if="m.genre === 'voix'">
                  <span class="flex min-w-48 items-center gap-2">
                    <button
                      type="button"
                      class="grid size-8 shrink-0 place-items-center rounded-full"
                      :class="m.expediteur_id === moi ? 'bg-af-surface text-af-chocolat' : 'bg-af-chocolat text-af-surface'"
                      :aria-label="enLecture === m.id ? t('social.messagerie.pause') : t('social.messagerie.ecouter_vocal')"
                      @click="ecouter(m)"
                    >
                      <svg viewBox="0 0 24 24" class="size-4 fill-current" aria-hidden="true"><path v-if="enLecture === m.id" d="M7 5h4v14H7zM13 5h4v14h-4z" /><path v-else d="M8 5v14l11-7z" /></svg>
                    </button>
                    <span class="flex h-6 flex-1 items-center gap-[2px]" aria-hidden="true">
                      <i
                        v-for="(b, k) in onde(m.id)"
                        :key="k"
                        class="w-[3px] rounded-full bg-current"
                        :class="enLecture === m.id && k / 22 <= avance ? 'opacity-100' : 'opacity-45'"
                        :style="{ height: b + '%' }"
                      />
                    </span>
                    <small class="shrink-0 tabular-nums">{{ duree(m.duree_s ?? 0) }}</small>
                  </span>
                </template>
                <template v-else-if="m.genre === 'animal' && m.animal">
                  <FilAnimal :nom="m.animal as Animal" :taille="60" />
                </template>
                <template v-else>
                  <span v-if="m.africanite" class="mb-1 block border-s-2 border-current ps-2 text-[12px] opacity-80">
                    {{ m.africanite.defi ? t('social.messagerie.reponse_statut_defi', { defi: t(`accueil.africanite.defis.${m.africanite.defi}.titre`) }) : t('social.messagerie.reponse_statut') }}
                  </span>
                  <SocialTexteMessage :texte="(montreTraduit[m.id] ? traductions[m.id]?.traduction : m.contenu) ?? ''" />
                </template>
                <span
                  class="block text-[10px] mt-0.5 text-end"
                  :class="m.expediteur_id === moi ? 'text-af-surface/80' : 'text-af-atone'"
                >{{ heure(m.created_at) }}</span>
              </div>

              <!-- Les réactions, sous le message ; la sienne se retire d'un clic. -->
              <div v-if="m.reactions?.length && !m.supprime" class="-mt-1.5 flex gap-0.5 rounded-full border border-af-bordure bg-af-surface px-1 py-0.5">
                <component
                  :is="r.membre_id === moi ? 'button' : 'span'"
                  v-for="r in m.reactions"
                  :key="r.membre_id"
                  :type="r.membre_id === moi ? 'button' : undefined"
                  class="grid place-items-center"
                  :title="nomAnimal(r.animal)"
                  :aria-label="r.membre_id === moi ? t('accueil.animaux.choisie', { animal: nomAnimal(r.animal) }) : nomAnimal(r.animal)"
                  @click="r.membre_id === moi && reagir(m.id, null)"
                >
                  <FilAnimal :nom="r.animal as Animal" :taille="20" />
                </component>
              </div>

              <!-- Traduire : au survol (toujours visible sans souris), puis « Voir l'original ». -->
              <button
                v-if="traduisible(m)"
                type="button"
                class="mt-0.5 inline-flex items-center gap-1 text-[12px] font-semibold transition-opacity duration-150 ease-out hover:underline focus:opacity-100 disabled:no-underline"
                :class="[
                  traductions[m.id] || enTraduction === m.id ? 'opacity-100' : 'opacity-0 group-hover:opacity-100 [@media(hover:none)]:opacity-100',
                  traductions[m.id] && montreTraduit[m.id] ? 'text-af-atone' : 'text-af-indigo',
                ]"
                :disabled="enTraduction === m.id || traductions[m.id]?.deja_traduit"
                :aria-pressed="traductions[m.id] && !traductions[m.id]?.deja_traduit ? !!montreTraduit[m.id] : undefined"
                :title="traductions[m.id] ? undefined : t('social.messagerie.traduire_note')"
                @click="traduire(m)"
              >
                <FilIcone nom="langues" class="size-[15px]" />{{ libelleTraduction(m) }}
              </button>
              <p v-if="echecTraduction?.id === m.id" class="mt-0.5 text-[11.5px] text-af-faux" role="status">{{ echecTraduction.texte }}</p>
            </div>

            <!-- Six animaux, puis « + » pour les douze. -->
            <div
              v-if="palette === m.id"
              role="group"
              :aria-label="t('accueil.animaux.ronde')"
              class="absolute bottom-full z-20 mb-1 grid grid-cols-6 gap-0.5 rounded-lg border border-af-bordure bg-af-surface p-1 shadow-md"
              :class="m.expediteur_id === moi ? 'end-0' : 'start-0'"
              @keydown.esc="palette = null"
            >
              <button
                v-for="a in (tousLesAnimaux ? ANIMAUX : RAPIDES)"
                :key="a"
                type="button"
                class="grid size-9 place-items-center rounded transition-colors duration-150 hover:bg-af-fond"
                :class="maReaction(m) === a && 'bg-af-fond'"
                :aria-pressed="maReaction(m) === a"
                :aria-label="nomAnimal(a)"
                :title="nomAnimal(a)"
                @click="reagir(m.id, maReaction(m) === a ? null : a)"
              >
                <FilAnimal :nom="a" :taille="26" />
              </button>
              <button
                v-if="!tousLesAnimaux"
                type="button"
                class="col-span-6 mt-0.5 inline-flex min-h-8 items-center justify-center gap-1 rounded text-[12px] font-semibold text-af-chocolat hover:bg-af-fond"
                @click="tousLesAnimaux = true"
              >
                <font-awesome-icon icon="fa-solid fa-plus" class="size-3" aria-hidden="true" />{{ t('accueil.animaux.tous') }}
              </button>
            </div>
          </div>
        </div>
        </template>

        <p v-if="vuDernier && !amiEcrit" class="flex items-center justify-end gap-1.5 pe-1 text-[11.5px] text-af-atone">
          <AfricansAvatar :nom="`${ami.prenom} ${ami.nom}`" :src="urlMedia(ami.photoUrl)" :taille="14" />{{ t('social.messagerie.vu') }}
        </p>
        <div v-if="amiEcrit" class="flex items-end gap-2" role="status" :aria-label="t('social.messagerie.ecrit', { prenom: ami.prenom })">
          <AfricansAvatar :nom="`${ami.prenom} ${ami.nom}`" :src="urlMedia(ami.photoUrl)" :taille="22" />
          <span class="inline-flex items-center gap-1 rounded-lg rounded-es-sm bg-af-sable px-3.5 py-3" aria-hidden="true">
            <i v-for="k in 3" :key="k" class="size-1.5 animate-pulse rounded-full bg-af-atone" :style="{ animationDelay: `${k * 150}ms` }" />
          </span>
        </div>
      </template>
    </div>

    <!-- Réponses rapides (maquette) -->
    <div v-if="rapides.length" class="flex shrink-0 gap-1.5 overflow-x-auto px-2.5 pt-2" role="group" :aria-label="t('social.messagerie.reponses_rapides')">
      <button
        v-for="r in rapides"
        :key="r"
        type="button"
        class="min-h-8 shrink-0 rounded-full border border-af-chocolat/40 bg-af-surface px-3 text-[13px] font-semibold text-af-chocolat transition-colors duration-150 ease-out hover:bg-af-sable"
        @click="direRapide(r)"
      >
        {{ r }}
      </button>
    </div>

    <!-- Saisie -->
    <footer class="border-t border-af-bordure p-2.5 shrink-0">
      <div v-if="verrouillee" class="text-center text-xs text-af-atone italic py-2">
        <font-awesome-icon icon="fa-solid fa-ban" class="me-1" />
        {{ t('social.messagerie.verrouillee_explication') }}
      </div>
      <template v-else>
        <p v-if="erreurEnvoi" class="mb-1.5 text-[12.5px] text-af-faux" role="alert">{{ erreurEnvoi }}</p>

        <!-- Les douze animaux, envoyés seuls (maquette : panneau d'émoticônes). -->
        <div v-if="panneauAnimaux" class="mb-2 grid grid-cols-6 gap-1 rounded-lg border border-af-bordure bg-af-surface p-1.5" role="group" :aria-label="t('social.messagerie.animaux')">
          <button
            v-for="a in ANIMAUX"
            :key="a"
            type="button"
            class="grid justify-items-center gap-0.5 rounded py-1 hover:bg-af-fond"
            :title="nomAnimal(a)"
            @click="choisirAnimal(a)"
          >
            <FilAnimal :nom="a" :taille="30" />
            <small class="w-full truncate text-center text-[10.5px] text-af-atone">{{ nomAnimal(a) }}</small>
          </button>
        </div>

        <!-- Enregistrement en cours : corbeille, minuteur, envoyer. -->
        <div v-if="enreg !== null" class="flex items-center gap-2" role="status" aria-live="polite">
          <button type="button" class="grid size-10 place-items-center rounded-full text-af-corps hover:bg-af-fond hover:text-af-faux" :aria-label="t('social.messagerie.annuler_vocal')" @click="terminerVoix(false)">
            <font-awesome-icon icon="fa-solid fa-trash" />
          </button>
          <span class="flex flex-1 items-center gap-2 rounded-lg bg-af-sable px-3.5 py-2.5 text-[15px] text-af-encre">
            <i class="size-2.5 animate-pulse rounded-full bg-af-faux" aria-hidden="true" />
            <span class="tabular-nums">{{ duree(enreg) }}</span>
            <span class="text-[13px] text-af-atone">{{ t('social.messagerie.enregistrement') }}</span>
          </span>
          <button type="button" class="flex size-11 shrink-0 items-center justify-center rounded-full bg-af-chocolat text-af-surface hover:bg-af-chocolat-fonce" :aria-label="t('social.messagerie.envoyer_vocal')" @click="terminerVoix(true)">
            <font-awesome-icon icon="fa-solid fa-paper-plane" />
          </button>
        </div>

        <div v-if="cite && enreg === null" class="mb-2 flex items-center gap-2 rounded-lg border-s-2 border-af-chocolat bg-af-fond py-1.5 ps-2.5 pe-1">
          <font-awesome-icon icon="fa-solid fa-reply" class="text-[12px] text-af-chocolat rtl:-scale-x-100" aria-hidden="true" />
          <span class="min-w-0 flex-1 text-[12.5px]/[1.35] text-af-corps">
            <b class="font-semibold text-af-encre">{{ t('social.messagerie.reponse_a', { nom: auteurDe(cite.expediteur_id) }) }}</b>
            <span class="block truncate">{{ extraitDe(cite.genre, cite.contenu) }}</span>
          </span>
          <button type="button" class="grid size-8 place-items-center rounded-full text-af-atone hover:bg-af-surface hover:text-af-encre" :aria-label="t('social.messagerie.annuler_reponse')" @click="cite = null">
            <font-awesome-icon icon="fa-solid fa-xmark" />
          </button>
        </div>

        <form v-if="enreg === null" class="flex items-end gap-1.5" @submit.prevent="envoyer">
          <label class="grid size-10 shrink-0 cursor-pointer place-items-center rounded-full text-af-chocolat hover:bg-af-fond" :title="t('social.messagerie.envoyer_photo')">
            <svg viewBox="0 0 24 24" class="size-[22px] fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="5" width="18" height="15" rx="2" /><circle cx="12" cy="12.5" r="3.5" /><path d="M8 5l1.5-2h5L16 5" /></svg>
            <span class="sr-only">{{ t('social.messagerie.envoyer_photo') }}</span>
            <input ref="choixPhoto" type="file" accept="image/*" class="sr-only" :disabled="envoiEnCours" @change="envoyerPhoto">
          </label>
          <button
            type="button"
            class="grid size-10 shrink-0 place-items-center rounded-full hover:bg-af-fond"
            :class="panneauAnimaux ? 'bg-af-sable text-af-chocolat' : 'text-af-chocolat'"
            :aria-expanded="panneauAnimaux"
            :aria-label="t('social.messagerie.animaux')"
            :title="t('social.messagerie.animaux')"
            @click="panneauAnimaux = !panneauAnimaux"
          >
            <svg viewBox="0 0 24 24" class="size-[22px] fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="9" /><path d="M8.5 14.5c1 1.3 2.2 2 3.5 2s2.5-.7 3.5-2M9 9.5h.01M15 9.5h.01" /></svg>
          </button>
          <div class="min-w-0 flex-1">
            <textarea
              ref="champ"
              v-model="brouillon"
              rows="1"
              :maxlength="CONTENU_MAX"
              :placeholder="t('social.messagerie.ecrire_a', { prenom: ami.prenom })"
              class="max-h-28 min-h-11 w-full resize-none rounded-lg border border-transparent bg-af-sable px-3.5 py-2.5 text-[15px] text-af-encre transition-colors placeholder:text-af-atone focus:border-af-chocolat focus:bg-af-surface focus:outline-none"
              @keydown.enter.exact.prevent="envoyer"
            />
            <p v-if="brouillon.length > CONTENU_MAX * 0.9" class="mt-0.5 text-end text-[10px] text-af-atone">
              {{ brouillon.length }}/{{ CONTENU_MAX }}
            </p>
          </div>
          <button
            v-if="brouillon.trim() || !peutEnregistrer"
            type="submit"
            :disabled="!peutEnvoyer || envoiEnCours"
            class="flex size-11 shrink-0 items-center justify-center rounded-full bg-af-chocolat text-af-surface transition-colors hover:bg-af-chocolat-fonce disabled:cursor-not-allowed disabled:bg-af-sable disabled:text-af-atone"
            :aria-label="t('commun.actions.envoyer')"
          >
            <font-awesome-icon :icon="envoiEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'" :class="{ 'animate-spin': envoiEnCours }" />
          </button>
          <button
            v-else
            type="button"
            :disabled="envoiEnCours"
            class="flex size-11 shrink-0 items-center justify-center rounded-full bg-af-sable text-af-chocolat transition-colors hover:bg-af-chocolat hover:text-af-surface"
            :aria-label="t('social.messagerie.enregistrer_vocal')"
            :title="t('social.messagerie.enregistrer_vocal')"
            @click="commencerVoix"
          >
            <font-awesome-icon :icon="envoiEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-microphone'" :class="{ 'animate-spin': envoiEnCours }" />
          </button>
        </form>
      </template>
    </footer>

    <SocialProfilFenetre
      v-if="profilOuvert"
      :ami="ami"
      :en-ligne="enLigne"
      @fermer="profilOuvert = false"
      @appeler="(v) => { profilOuvert = false; appeler(ami.id, v) }"
    />
  </div>
</template>
