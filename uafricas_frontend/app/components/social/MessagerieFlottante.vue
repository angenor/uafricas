<script setup lang="ts">
import type { MembreLightAPI } from '~/composables/useAmis'
import type { AmiPresenceAPI, ConversationAPI, ResultatRechercheAPI } from '~/composables/useMessagerie'

/**
 * `sansDock` : seuls les services restent (appel entrant, salle d'appel,
 * invitation à un duel) ; la messagerie n'est pas rendue. Le gabarit de jeu
 * s'en sert, le dock recouvrant sa zone d'action en bas d'écran.
 */
defineProps<{ sansDock?: boolean }>()

/**
 * Messagerie ancrée (maquette du fil v2, § 7 ; captures 01 et 15).
 *
 * Ordinateur : une barre en bas à droite, toujours visible (« Messagerie »,
 * « N amis en ligne », visages, non-lus). Ouverte, UNE fenêtre : la liste des
 * amis (214 px) ou un rail de visages (58 px), et la discussion à côté.
 * Téléphone (≤ 760 px) : une bulle brune de 54 px ; liste et discussion en
 * plein écran.
 *
 * Un ami = une ligne, même s'il a plusieurs conversations (celle d'une annonce
 * du marché en plus) : on garde la plus récente. La présence vient du serveur
 * (un flux temps réel ouvert), relue chaque minute.
 */
const {
  conversations, nonLusTotal, listerConversations, fermerConversation, demandeOuverture,
  amisPresence, listerAmisPresence, rechercherMessages,
} = useMessagerie()
/** Amis et inconnus croisés sur « Ma route » (Afroconnect), lus à la première ouverture. */
const { route: maRoute, croisees, lire: lireCroisees } = useCroisees()
const aProposer = computed(() => croisees.value.filter(p => p.relation !== 'ami').length)
const { nbAttenteMoi, compterAttenteMoi } = useRendezVous()
const { appelEntrant, appelActif, accepterAppel, refuserAppel, appeler, erreurAppel } = useAppels()
// Un appel qui n'aboutit pas le dit, puis le message s'efface.
let minuterieErreurAppel: ReturnType<typeof setTimeout> | undefined
watch(erreurAppel, (e) => {
  clearTimeout(minuterieErreurAppel)
  if (e) minuterieErreurAppel = setTimeout(() => { erreurAppel.value = null }, 6000)
})
const { invitation: invitationDuel } = useDuels()
const { t, te } = useI18n()
const { formaterDate, formaterHeure } = useFormatLocale()
const { aUnContenu: lectureMediaActive } = useLecteurMedia()

const ouvert = ref(false)
// La maquette s'ouvre sur le rail des visages ; la liste complète se déplie à la demande.
const mode = ref<'liste' | 'rail'>('rail')
// Sur téléphone, le rail n'existe pas : sans la liste, la messagerie s'ouvrait vide.
watch(ouvert, (o) => { if (o && !window.matchMedia('(min-width: 761px)').matches) mode.value = 'liste' })
const vue = ref<'discussion' | 'membres' | 'rendezvous' | 'ia'>('discussion')
/** Ouvre « Africans IA » à la place de la discussion. */
const ouvrirIA = () => { vue.value = 'ia'; amiSelectionne.value = null }
const amiSelectionne = ref<MembreLightAPI | null>(null)
const recherche = ref('')
const resultats = ref<ResultatRechercheAPI[]>([])
const champRecherche = ref<HTMLInputElement | null>(null)
const chargee = ref(false)

const compteNonLus = computed(() => (nonLusTotal.value > 9 ? '9+' : String(nonLusTotal.value)))
const enLigne = computed(() => amisPresence.value.filter(a => a.en_ligne))

/** Une ligne par personne : ses conversations fusionnées, puis les amis sans conversation. */
interface Ligne {
  ami: MembreLightAPI
  conversation: ConversationAPI | null
  enLigne: boolean
  vuAt: string | null
  iso2: string | null
  nonLus: number
}
const lignes = computed<Ligne[]>(() => {
  const presence = new Map<string, AmiPresenceAPI>(amisPresence.value.map(a => [a.id, a]))
  const parAmi = new Map<string, Ligne>()
  for (const c of conversations.value) {
    const deja = parAmi.get(c.ami.id)
    const p = presence.get(c.ami.id)
    if (!deja) {
      parAmi.set(c.ami.id, { ami: c.ami, conversation: c, enLigne: p?.en_ligne ?? c.en_ligne ?? false, vuAt: p?.vu_at ?? c.vu_at ?? null, iso2: p?.iso2 ?? c.iso2 ?? null, nonLus: c.non_lus })
      continue
    }
    deja.nonLus += c.non_lus
    const a = deja.conversation?.dernier_message?.created_at ?? ''
    const b = c.dernier_message?.created_at ?? ''
    if (b > a) deja.conversation = c
  }
  const avecMessages = [...parAmi.values()].sort((x, y) => (y.conversation?.dernier_message?.created_at ?? '').localeCompare(x.conversation?.dernier_message?.created_at ?? ''))
  const sans = amisPresence.value
    .filter(a => !parAmi.has(a.id))
    .map(a => ({ ami: a, conversation: null, enLigne: a.en_ligne, vuAt: a.vu_at, iso2: a.iso2, nonLus: 0 }))
  // En tête : ceux qui ont écrit ; puis les amis en ligne, puis les autres.
  return [...avecMessages.filter(l => l.conversation?.dernier_message), ...avecMessages.filter(l => !l.conversation?.dernier_message), ...sans]
    .sort((x, y) => Number(!!y.conversation?.dernier_message) - Number(!!x.conversation?.dernier_message) || (x.conversation?.dernier_message || y.conversation?.dernier_message ? 0 : Number(y.enLigne) - Number(x.enLigne)))
})

const ligneChoisie = computed(() => lignes.value.find(l => l.ami.id === amiSelectionne.value?.id) ?? null)

/** Recherche : un ami par son nom, ou un message par son texte (serveur). */
const lignesFiltrees = computed(() => {
  const q = sansAccents(recherche.value.trim())
  if (!q) return lignes.value
  return lignes.value.filter(l => sansAccents(`${l.ami.prenom} ${l.ami.nom}`).includes(q) || sansAccents(l.conversation?.dernier_message?.extrait ?? '').includes(q))
})
function sansAccents(s: string) {
  return s.normalize('NFD').replace(/[\u0300-\u036F]/g, '').toLowerCase()
}
let minuteurRecherche: ReturnType<typeof setTimeout> | null = null
watch(recherche, (q) => {
  if (minuteurRecherche) clearTimeout(minuteurRecherche)
  if (q.trim().length < 2) { resultats.value = []; return }
  minuteurRecherche = setTimeout(async () => { resultats.value = await rechercherMessages(q) }, 250)
})
const nomDe = (amiId: string) => {
  const l = lignes.value.find(x => x.ami.id === amiId)
  return l ? `${l.ami.prenom} ${l.ami.nom}` : ''
}

/** « Photo », « Message vocal », « Un animal » pour ce qui n'est pas du texte. */
const extraitDe = (d: { extrait: string, genre?: string }) =>
  d.genre ? (d.extrait ? `${t(`social.messagerie.apercu.${d.genre}`)} · ${d.extrait}` : t(`social.messagerie.apercu.${d.genre}`)) : d.extrait

const quand = (iso: string): string => {
  const d = new Date(iso)
  const maintenant = new Date()
  if (d.toDateString() === maintenant.toDateString()) return formaterHeure(d)
  if (d.getFullYear() === maintenant.getFullYear()) return formaterDate(d, { day: 'numeric', month: 'short' })
  return formaterDate(d, { month: 'short', year: 'numeric' })
}

// ── Chargement et présence ──
async function charger() {
  compterAttenteMoi()
  if (!maRoute.value) lireCroisees().catch(() => {})
  await Promise.all([chargee.value ? Promise.resolve() : listerConversations(), listerAmisPresence()])
  chargee.value = true
}
let minuteurPresence: ReturnType<typeof setInterval> | null = null
onMounted(() => {
  listerAmisPresence()
  listerConversations().then(() => { chargee.value = true })
  minuteurPresence = setInterval(() => { if (!document.hidden) listerAmisPresence() }, 60_000)
})
onBeforeUnmount(() => {
  if (minuteurPresence) clearInterval(minuteurPresence)
  if (minuteurRecherche) clearTimeout(minuteurRecherche)
})

// Ouverture demandée ailleurs (« Écrire » sur un profil, une annonce…).
watch(demandeOuverture, async (ami) => {
  if (!ami) return
  ouvert.value = true
  vue.value = 'discussion'
  await charger()
  amiSelectionne.value = lignes.value.find(l => l.ami.id === ami.id)?.ami ?? ami
  demandeOuverture.value = null
})

async function ouvrir() {
  ouvert.value = true
  await charger()
  choisirParDefaut()
}

/**
 * Sur ordinateur, la fenêtre n'est jamais vide (maquette : une discussion est
 * toujours ouverte à côté de la liste) : la plus récente, sinon le premier
 * ami, sinon « Africans IA ».
 */
function choisirParDefaut() {
  if (amiSelectionne.value || vue.value !== 'discussion') return
  if (!window.matchMedia('(min-width: 761px)').matches) return
  const premiere = lignes.value.find(l => l.conversation?.dernier_message) ?? lignes.value[0]
  if (premiere) amiSelectionne.value = premiere.ami
  else if (chargee.value) vue.value = 'ia'
}
watch(lignes, () => { if (ouvert.value) choisirParDefaut() })
function reduire() {
  ouvert.value = false
}
function choisir(l: Ligne) {
  vue.value = 'discussion'
  if (amiSelectionne.value?.id !== l.ami.id) fermerConversation()
  amiSelectionne.value = l.ami
}
function retourListe() {
  amiSelectionne.value = null
  vue.value = 'discussion'
  fermerConversation()
}
async function chercher() {
  mode.value = 'liste'
  await nextTick()
  champRecherche.value?.focus()
}
function nouveauMessage() {
  vue.value = vue.value === 'membres' ? 'discussion' : 'membres'
  if (vue.value === 'membres') { amiSelectionne.value = null; fermerConversation() }
}

const surEchap = (e: KeyboardEvent) => {
  if (e.key === 'Escape' && ouvert.value && !appelActif.value) reduire()
}
onMounted(() => document.addEventListener('keydown', surEchap))
onBeforeUnmount(() => document.removeEventListener('keydown', surEchap))

const libelleEnLigne = computed(() => t('social.messagerie.amis_en_ligne', { n: enLigne.value.length }, enLigne.value.length))
</script>

<template>
  <div>
    <SocialAppelEntrantPrompt v-if="appelEntrant" :appel="appelEntrant" @accepter="accepterAppel" @refuser="refuserAppel" />
    <JeuInvitationDuelPrompt v-if="invitationDuel && !appelEntrant" :invitation="invitationDuel" />
    <SocialAppelDirectSalle v-if="appelActif" :salle="appelActif" />
    <p
      v-if="erreurAppel"
      role="alert"
      class="fixed inset-x-3 top-20 z-[995] mx-auto flex max-w-md items-start gap-3 rounded-lg border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.4] text-af-encre shadow-md"
    >
      <font-awesome-icon icon="fa-solid fa-phone-slash" class="mt-0.5 text-af-faux" aria-hidden="true" />
      <span class="flex-1">{{ te(erreurAppel) ? t(erreurAppel) : erreurAppel }}</span>
      <button type="button" class="text-af-atone hover:text-af-encre" :aria-label="t('commun.actions.fermer')" @click="erreurAppel = null">
        <font-awesome-icon icon="fa-solid fa-xmark" aria-hidden="true" />
      </button>
    </p>
    <SocialFenetreProfil />

    <template v-if="!sansDock">
      <!-- La bulle flotte au-dessus du bas de page : sans cet espace, la fin de
           chaque page restait cachée dessous. Il vaut le haut de la bulle
           (80 + 54 px, ou 144 + 54 px avec la barre de lecture) moins ce que le
           gabarit réserve déjà pour sa barre du bas (`--af-reserve-bas`). -->
      <div
        v-if="!ouvert"
        class="min-[761px]:hidden"
        :class="lectureMediaActive ? 'h-[calc(198px-var(--af-reserve-bas,0px))]' : 'h-[calc(134px-var(--af-reserve-bas,0px))]'"
        aria-hidden="true"
      />
      <!-- ── Fermée, téléphone : la bulle ── -->
      <button
        v-if="!ouvert"
        type="button"
        class="fixed end-4 z-[950] grid size-[54px] place-items-center rounded-full bg-af-chocolat text-af-surface shadow-md min-[761px]:hidden"
        :class="lectureMediaActive ? 'bottom-36' : 'bottom-20'"
        :aria-label="nonLusTotal > 0 ? t('social.messagerie.ouvrir_non_lus', { n: nonLusTotal }) : t('social.messagerie.ouvrir')"
        @click="ouvrir"
      >
        <font-awesome-icon icon="fa-solid fa-comment-dots" class="text-[22px]" />
        <span v-if="nonLusTotal > 0" class="absolute -end-0.5 -top-0.5 grid h-5 min-w-5 place-items-center rounded-full border-2 border-af-fond bg-af-chocolat-fonce px-1 text-[11px] font-bold tabular-nums">{{ compteNonLus }}</span>
      </button>

      <!-- ── Fermée, ordinateur : la barre ── -->
      <button
        v-if="!ouvert"
        type="button"
        class="fixed end-3 z-[950] hidden w-[340px] items-center gap-3 rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-start shadow-md min-[761px]:flex"
        :class="lectureMediaActive ? 'bottom-24' : 'bottom-3'"
        :aria-label="t('social.messagerie.ouvrir')"
        aria-expanded="false"
        @click="ouvrir"
      >
        <span class="relative grid size-10 shrink-0 place-items-center rounded-full bg-af-chocolat text-af-surface">
          <font-awesome-icon icon="fa-solid fa-comment-dots" class="text-[18px]" />
          <span v-if="nonLusTotal > 0" class="absolute -end-1 -top-1 grid h-5 min-w-5 place-items-center rounded-full border-2 border-af-surface bg-af-chocolat-fonce px-1 text-[11px] font-bold tabular-nums">{{ compteNonLus }}</span>
        </span>
        <span class="min-w-0 flex-1">
          <span class="block font-af-titre text-[18px]/[1.2] text-af-encre">{{ t('social.messagerie.titre') }}</span>
          <span class="block text-[13px]/[1.3] font-semibold text-af-vert">{{ libelleEnLigne }}</span>
        </span>
        <span v-if="enLigne.length" class="flex shrink-0 -space-x-1.5 rtl:space-x-reverse" aria-hidden="true">
          <span v-for="a in enLigne.slice(0, 3)" :key="a.id" class="rounded-full border-2 border-af-surface">
            <AfricansAvatar :nom="`${a.prenom} ${a.nom}`" :src="urlMedia(a.photoUrl)" :taille="26" />
          </span>
          <span v-if="enLigne.length > 3" class="grid size-[30px] place-items-center rounded-full border-2 border-af-surface bg-af-fond text-[11px] font-bold text-af-corps">+{{ enLigne.length - 3 }}</span>
        </span>
        <font-awesome-icon icon="fa-solid fa-chevron-up" class="shrink-0 text-af-corps" aria-hidden="true" />
      </button>

      <!-- ── Ouverte : une seule fenêtre ── -->
      <section
        v-if="ouvert"
        class="fixed z-[960] flex flex-col overflow-hidden bg-af-surface max-[760px]:inset-0 min-[761px]:end-3 min-[761px]:h-[min(430px,calc(100svh-140px))] min-[761px]:rounded-lg min-[761px]:border min-[761px]:border-af-bordure min-[761px]:shadow-md"
        :class="[lectureMediaActive ? 'min-[761px]:bottom-24' : 'min-[761px]:bottom-3', mode === 'liste' ? 'min-[761px]:w-[600px]' : 'min-[761px]:w-[420px]']"
        :aria-label="t('social.messagerie.titre')"
        role="dialog"
      >
        <header class="flex shrink-0 items-center gap-3 border-b border-af-bordure px-3 py-2">
          <span class="relative grid size-10 shrink-0 place-items-center rounded-full bg-af-chocolat text-af-surface">
            <font-awesome-icon icon="fa-solid fa-comment-dots" class="text-[18px]" aria-hidden="true" />
            <span v-if="nonLusTotal > 0" class="absolute -end-1 -top-1 grid h-5 min-w-5 place-items-center rounded-full border-2 border-af-surface bg-af-chocolat-fonce px-1 text-[11px] font-bold text-af-surface tabular-nums">{{ compteNonLus }}</span>
          </span>
          <span class="min-w-0 flex-1">
            <span class="block font-af-titre text-[18px]/[1.2] text-af-encre">{{ t('social.messagerie.titre') }}</span>
            <span class="block text-[13px]/[1.3] font-semibold text-af-vert">{{ libelleEnLigne }}</span>
          </span>
          <button
            type="button"
            class="hidden size-9 place-items-center rounded-full text-af-corps hover:bg-af-fond hover:text-af-chocolat min-[761px]:grid"
            :aria-pressed="mode === 'liste'"
            :aria-label="mode === 'liste' ? t('social.messagerie.masquer_liste_amis') : t('social.messagerie.afficher_liste_amis')"
            :title="mode === 'liste' ? t('social.messagerie.masquer_liste_amis') : t('social.messagerie.afficher_liste_amis')"
            :class="mode === 'liste' && 'bg-af-sable text-af-chocolat'"
            @click="mode = mode === 'liste' ? 'rail' : 'liste'"
          >
            <AfricansIconeMenu nom="list" class="size-5 rtl:-scale-x-100" />
          </button>
          <button
            type="button"
            class="grid size-9 place-items-center rounded-full hover:bg-af-fond hover:text-af-chocolat"
            :class="vue === 'membres' ? 'text-af-chocolat' : 'text-af-corps'"
            :aria-pressed="vue === 'membres'"
            :aria-label="t('social.messagerie.nouveau_message')"
            :title="t('social.messagerie.nouveau_message')"
            @click="nouveauMessage"
          >
            <font-awesome-icon icon="fa-solid fa-pen-to-square" />
          </button>
          <button
            type="button"
            class="grid size-9 place-items-center rounded-full text-af-corps hover:bg-af-fond hover:text-af-chocolat"
            :aria-label="t('social.messagerie.reduire')"
            :title="t('social.messagerie.reduire')"
            @click="reduire"
          >
            <font-awesome-icon icon="fa-solid fa-chevron-down" />
          </button>
        </header>

        <div class="flex min-h-0 flex-1">
          <!-- ── Rail de visages (58 px) ── -->
          <nav
            v-if="mode === 'rail'"
            class="flex w-[58px] shrink-0 flex-col items-center gap-2 overflow-y-auto border-e border-af-bordure py-2 max-[760px]:hidden"
            :aria-label="t('social.messagerie.amis')"
          >
            <button type="button" class="grid size-10 shrink-0 place-items-center rounded-full bg-af-fond text-af-corps hover:text-af-chocolat" :aria-label="t('social.messagerie.rechercher')" @click="chercher">
              <font-awesome-icon icon="fa-solid fa-magnifying-glass" />
            </button>
            <button
              type="button"
              class="grid size-10 shrink-0 place-items-center rounded-full border-2 bg-af-surface"
              :class="vue === 'ia' ? 'border-af-chocolat' : 'border-[#2B2D6E]'"
              :aria-label="t('social.guide.ouvrir')"
              :title="t('social.guide.titre')"
              :aria-current="vue === 'ia' ? 'true' : undefined"
              @click="ouvrirIA"
            >
              <img src="/icons/app/favicon-96x96.png" alt="" class="size-7" width="28" height="28">
            </button>
            <button
              v-for="l in lignes"
              :key="l.ami.id"
              type="button"
              class="relative shrink-0 rounded-full p-0.5"
              :class="amiSelectionne?.id === l.ami.id ? 'ring-2 ring-af-chocolat' : ''"
              :aria-label="`${l.ami.prenom} ${l.ami.nom}${l.enLigne ? `, ${t('social.messagerie.en_ligne')}` : ''}${l.nonLus ? `, ${t('social.messagerie.non_lus', { n: l.nonLus })}` : ''}`"
              :aria-current="amiSelectionne?.id === l.ami.id ? 'true' : undefined"
              @click="choisir(l)"
            >
              <AfricansAvatar :nom="`${l.ami.prenom} ${l.ami.nom}`" :src="urlMedia(l.ami.photoUrl)" :taille="40" />
              <span v-if="l.enLigne" class="absolute end-0 bottom-0 size-3 rounded-full border-2 border-af-surface bg-af-vert" aria-hidden="true" />
              <span v-if="l.nonLus" class="absolute -end-1 -top-1 grid h-[18px] min-w-[18px] place-items-center rounded-full border-2 border-af-surface bg-af-chocolat px-1 text-[10px] font-bold text-af-surface tabular-nums" aria-hidden="true">{{ l.nonLus > 9 ? '9+' : l.nonLus }}</span>
            </button>
          </nav>

          <!-- ── Liste (214 px ; tout l'écran sur téléphone) ── -->
          <div
            v-else
            class="flex min-h-0 shrink-0 flex-col border-e border-af-bordure max-[760px]:w-full min-[761px]:w-[214px]"
            :class="(amiSelectionne || vue !== 'discussion') && 'max-[760px]:hidden'"
          >
            <label class="relative m-2 block shrink-0">
              <span class="sr-only">{{ t('social.messagerie.rechercher_ami_message') }}</span>
              <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="pointer-events-none absolute start-3 top-1/2 -translate-y-1/2 text-[13px] text-af-atone" />
              <input
                ref="champRecherche"
                v-model="recherche"
                type="search"
                :placeholder="t('social.messagerie.rechercher_ami_message')"
                class="h-9 w-full rounded-lg border border-af-bordure bg-af-fond ps-8 pe-2 text-[13px]/[1.3] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none"
              >
            </label>

            <div class="min-h-0 flex-1 overflow-y-auto">
              <p v-if="chargee && !lignes.length" class="px-3 py-6 text-center text-[13px]/[1.4] text-af-atone">
                {{ t('social.messagerie.aucun_ami') }}
              </p>
              <!-- Amis en ligne (maquette : visages et prénoms, un clic ouvre la discussion). -->
              <div v-if="enLigne.length && !recherche" class="flex gap-1 overflow-x-auto px-2 pb-2" role="group" :aria-label="t('social.messagerie.amis_en_ligne_titre')">
                <button
                  v-for="a in enLigne"
                  :key="a.id"
                  type="button"
                  class="grid w-12 shrink-0 justify-items-center gap-0.5 rounded py-1 hover:bg-af-fond"
                  :title="t('social.messagerie.ecrire_a', { prenom: a.prenom })"
                  @click="choisir(lignes.find(l => l.ami.id === a.id) ?? { ami: a, conversation: null, enLigne: true, vuAt: null, iso2: a.iso2, nonLus: 0 })"
                >
                  <span class="relative">
                    <AfricansAvatar :nom="`${a.prenom} ${a.nom}`" :src="urlMedia(a.photoUrl)" :taille="38" />
                    <i class="absolute end-0 bottom-0 size-2.5 rounded-full bg-af-vert ring-2 ring-af-surface" aria-hidden="true" />
                  </span>
                  <small class="w-full truncate text-center text-[11px] text-af-corps">{{ a.prenom }}</small>
                </button>
              </div>
              <!-- « Africans IA » en premier (maquette, annexe § 7.3). -->
              <button
                type="button"
                class="mx-1.5 mb-1.5 flex w-[calc(100%-12px)] items-center gap-2.5 rounded-lg bg-[#2B2D6E] px-2.5 py-2 text-start text-af-surface hover:bg-af-encre"
                :class="vue === 'ia' && 'outline-2 outline-offset-1 outline-af-chocolat'"
                :aria-current="vue === 'ia' ? 'true' : undefined"
                @click="ouvrirIA"
              >
                <span class="grid size-9 shrink-0 place-items-center rounded-full bg-af-surface"><img src="/icons/app/favicon-96x96.png" alt="" class="size-7" width="28" height="28"></span>
                <span class="min-w-0 flex-1">
                  <b class="block font-af-titre text-[15px]/[1.15] font-normal">{{ t('social.guide.titre') }}</b>
                  <small class="block truncate text-[11.5px] opacity-85">{{ t('social.guide.entree') }}</small>
                </span>
                <span aria-hidden="true" class="rtl:-scale-x-100">→</span>
              </button>
              <button v-if="aProposer && !recherche" type="button" class="flex w-full items-center gap-2.5 px-3 py-2 text-start hover:bg-af-fond" @click="nouveauMessage">
                <span class="grid size-9 shrink-0 place-items-center rounded-full bg-af-sable text-[14px] font-bold text-af-chocolat tabular-nums" aria-hidden="true">{{ aProposer }}</span>
                <span class="min-w-0 flex-1 text-[13px]/[1.3] font-semibold text-af-encre">{{ t('afroconnect.avis.peut_etre') }}</span>
              </button>
              <ul>
                <li v-for="l in lignesFiltrees" :key="l.ami.id" class="group relative">
                  <button
                    type="button"
                    class="flex w-full items-center gap-2.5 px-3 py-2 text-start hover:bg-af-fond"
                    :class="amiSelectionne?.id === l.ami.id && 'bg-af-sable'"
                    :aria-current="amiSelectionne?.id === l.ami.id ? 'true' : undefined"
                    @click="choisir(l)"
                  >
                    <span class="relative shrink-0">
                      <AfricansAvatar :nom="`${l.ami.prenom} ${l.ami.nom}`" :src="urlMedia(l.ami.photoUrl)" :taille="36" />
                      <span v-if="l.enLigne" class="absolute end-0 bottom-0 size-2.5 rounded-full border-2 border-af-surface bg-af-vert" :aria-label="t('social.messagerie.en_ligne')" />
                    </span>
                    <span class="min-w-0 flex-1">
                      <span class="flex items-baseline justify-between gap-1">
                        <span class="truncate text-[14px]/[1.3] font-bold text-af-encre">{{ l.ami.prenom }} {{ l.ami.nom }}</span>
                        <span v-if="l.conversation?.dernier_message" class="shrink-0 text-[11px] text-af-atone">{{ quand(l.conversation.dernier_message.created_at) }}</span>
                      </span>
                      <span class="block truncate text-[12px]/[1.35]" :class="l.nonLus ? 'font-bold text-af-encre' : 'text-af-atone'">
                        <template v-if="l.conversation?.verrouillee">{{ t('social.messagerie.conversation_verrouillee') }}</template>
                        <template v-else-if="l.conversation?.dernier_message">{{ l.conversation.dernier_message.de_moi ? t('social.messagerie.vous_extrait', { extrait: extraitDe(l.conversation.dernier_message) }) : extraitDe(l.conversation.dernier_message) }}</template>
                        <template v-else>{{ l.enLigne ? t('social.messagerie.en_ligne') : t('social.messagerie.ecrire_a', { prenom: l.ami.prenom }) }}</template>
                      </span>
                    </span>
                    <span v-if="l.nonLus" class="grid h-5 min-w-5 shrink-0 place-items-center rounded-full bg-af-chocolat px-1 text-[11px] font-bold text-af-surface tabular-nums">{{ l.nonLus > 9 ? '9+' : l.nonLus }}</span>
                  </button>
                  <span class="absolute end-1.5 top-1/2 hidden -translate-y-1/2 gap-0.5 rounded-full bg-af-surface p-0.5 shadow-sm group-hover:flex group-focus-within:flex">
                    <button type="button" class="grid size-7 place-items-center rounded-full text-af-encre hover:bg-af-fond hover:text-af-chocolat" :aria-label="t('social.messagerie.appel_vocal', { prenom: l.ami.prenom })" :title="t('social.messagerie.appel_vocal', { prenom: l.ami.prenom })" @click="appeler(l.ami.id, false)">
                      <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6.5 4h3l1.5 4-2 1.5a10 10 0 0 0 5.5 5.5l1.5-2 4 1.5v3a2 2 0 0 1-2 2A15 15 0 0 1 4.5 6a2 2 0 0 1 2-2z" /></svg>
                    </button>
                    <button type="button" class="grid size-7 place-items-center rounded-full text-af-encre hover:bg-af-fond hover:text-af-chocolat" :aria-label="t('social.messagerie.appel_video', { prenom: l.ami.prenom })" :title="t('social.messagerie.appel_video', { prenom: l.ami.prenom })" @click="appeler(l.ami.id, true)">
                      <svg viewBox="0 0 24 24" class="size-4 fill-none stroke-current" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3.5" y="6.5" width="12" height="11" rx="2" /><path d="M15.5 10.5l5-3v9l-5-3" /></svg>
                    </button>
                  </span>
                </li>
              </ul>

              <template v-if="resultats.length">
                <p class="mt-2 px-3 text-[11px] font-bold tracking-widest text-af-chocolat uppercase">{{ t('social.messagerie.dans_les_messages') }}</p>
                <ul>
                  <li v-for="r in resultats" :key="r.message_id">
                    <button type="button" class="block w-full px-3 py-2 text-start hover:bg-af-fond" @click="choisir(lignes.find(l => l.ami.id === r.ami_id) ?? { ami: { id: r.ami_id, prenom: nomDe(r.ami_id), nom: '' } as MembreLightAPI, conversation: null, enLigne: false, vuAt: null, iso2: null, nonLus: 0 })">
                      <span class="block truncate text-[13px] font-semibold text-af-encre">{{ nomDe(r.ami_id) }}</span>
                      <span class="block truncate text-[12px] text-af-atone">{{ r.extrait }}</span>
                    </button>
                  </li>
                </ul>
              </template>
              <p v-else-if="recherche.trim().length >= 2 && !lignesFiltrees.length" class="px-3 py-4 text-center text-[12px] text-af-atone">
                {{ t('social.messagerie.aucune_conversation_pour', { terme: recherche }) }}
              </p>
            </div>

            <button
              type="button"
              class="flex shrink-0 items-center gap-2 border-t border-af-bordure px-3 py-2 text-[12px] font-semibold hover:text-af-chocolat"
              :class="vue === 'rendezvous' ? 'text-af-chocolat' : 'text-af-corps'"
              :aria-pressed="vue === 'rendezvous'"
              @click="vue = vue === 'rendezvous' ? 'discussion' : 'rendezvous'; if (vue === 'rendezvous') amiSelectionne = null"
            >
              <font-awesome-icon icon="fa-solid fa-video" />
              {{ t('social.messagerie.rendez_vous') }}
              <span v-if="nbAttenteMoi > 0" class="ms-auto grid h-5 min-w-5 place-items-center rounded-full bg-af-chocolat px-1 text-[11px] text-af-surface tabular-nums">{{ nbAttenteMoi > 9 ? '9+' : nbAttenteMoi }}</span>
            </button>
          </div>

          <!-- ── La discussion, l'annuaire ou les rendez-vous ── -->
          <div class="min-h-0 min-w-0 flex-1" :class="!amiSelectionne && vue === 'discussion' && 'max-[760px]:hidden'">
            <SocialFenetreConversation
              v-if="amiSelectionne && vue === 'discussion'"
              :key="amiSelectionne.id"
              :ami="amiSelectionne"
              :verrouillee="ligneChoisie?.conversation?.verrouillee ?? false"
              :en-ligne="ligneChoisie?.enLigne ?? false"
              :vu-at="ligneChoisie?.vuAt ?? null"
              :iso2="ligneChoisie?.iso2 ?? null"
              @retour="retourListe"
            />
            <SocialGuideIA v-else-if="vue === 'ia'" @discussions="vue = 'discussion'" />
            <div v-else-if="vue === 'membres'" class="flex h-full flex-col">
              <button type="button" class="flex shrink-0 items-center gap-2 border-b border-af-bordure px-3 py-2 text-[13px] font-semibold text-af-corps hover:text-af-chocolat min-[761px]:hidden" @click="retourListe">
                <font-awesome-icon icon="fa-solid fa-chevron-left" class="rtl:-scale-x-100" />{{ t('social.messagerie.revenir_liste') }}
              </button>
              <div class="min-h-0 flex-1 overflow-y-auto">
                <SocialPeutEtre />
                <SocialAnnuaireMembres />
              </div>
            </div>
            <div v-else-if="vue === 'rendezvous'" class="flex h-full flex-col">
              <button type="button" class="flex shrink-0 items-center gap-2 border-b border-af-bordure px-3 py-2 text-[13px] font-semibold text-af-corps hover:text-af-chocolat min-[761px]:hidden" @click="retourListe">
                <font-awesome-icon icon="fa-solid fa-chevron-left" class="rtl:-scale-x-100" />{{ t('social.messagerie.revenir_liste') }}
              </button>
              <SocialRendezVousListe class="min-h-0 flex-1" />
            </div>
            <div v-else class="grid h-full place-items-center bg-af-fond px-6 text-center">
              <div>
                <font-awesome-icon icon="fa-solid fa-comments" class="text-3xl text-af-atone" />
                <p class="mt-3 text-[14px]/[1.4] font-semibold text-af-encre">{{ t('social.messagerie.choisir_ami') }}</p>
                <p class="mt-1 text-[12px]/[1.4] text-af-atone">{{ t('social.messagerie.choisir_ami_aide') }}</p>
              </div>
            </div>
          </div>
        </div>
      </section>
    </template>
  </div>
</template>
