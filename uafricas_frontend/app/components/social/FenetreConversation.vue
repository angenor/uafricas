<script setup lang="ts">
import type { MembreLightAPI } from '~/composables/useAmis'
import type { MessageAPI } from '~/composables/useMessagerie'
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
const { formaterHeure, formaterDateCourte } = useFormatLocale()
const nomTerritoire = useNomTerritoire()
const { appeler } = useAppels()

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
  const h = heureDansPays(props.iso2, locale.value)
  return h ? `${h}, ${nomTerritoire(props.iso2 ?? '', props.iso2)}` : null
})
const { conversations, messages, chargementMessages, ouvrirConversation, fermerConversation, envoyerMessage, supprimerMessage, reagirMessage } = useMessagerie()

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

const envoyer = async () => {
  if (!peutEnvoyer.value || envoiEnCours.value) return
  const contenu = brouillon.value
  brouillon.value = ''
  envoiEnCours.value = true
  await envoyerMessage(props.ami.id, contenu)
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

            <div class="flex min-w-0 flex-col" :class="m.expediteur_id === moi ? 'items-end' : 'items-start'">
              <div
                class="rounded-lg px-3.5 py-2 text-sm break-words select-text"
                :class="m.expediteur_id === moi
                  ? 'bg-af-chocolat text-af-surface rounded-ee-sm'
                  : 'bg-af-sable text-af-encre rounded-es-sm'"
                @touchstart.passive="appuiLong(m)"
                @touchend="annulerAppui"
                @touchmove.passive="annulerAppui"
              >
                <span v-if="m.supprime" class="italic opacity-70">
                  <font-awesome-icon icon="fa-solid fa-ban" class="me-1 text-[11px]" />{{ t('social.messagerie.message_supprime') }}
                </span>
                <template v-else>
                  <span v-if="m.africanite" class="mb-1 block border-s-2 border-current ps-2 text-[12px] opacity-80">
                    {{ m.africanite.defi ? t('social.messagerie.reponse_statut_defi', { defi: t(`accueil.africanite.defis.${m.africanite.defi}.titre`) }) : t('social.messagerie.reponse_statut') }}
                  </span>
                  <span>{{ m.contenu }}</span>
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
      <form v-else class="flex items-end gap-2" @submit.prevent="envoyer">
        <div class="flex-1">
          <textarea
            v-model="brouillon"
            rows="1"
            :maxlength="CONTENU_MAX"
            :placeholder="t('social.messagerie.ecrire_a', { prenom: ami.prenom })"
            class="max-h-28 min-h-11 w-full resize-none rounded-lg border border-transparent bg-af-sable px-3.5 py-2.5 text-[15px] text-af-encre transition-colors placeholder:text-af-atone focus:border-af-chocolat focus:bg-af-surface focus:outline-none"
            @keydown.enter.exact.prevent="envoyer"
          />
          <p v-if="brouillon.length > CONTENU_MAX * 0.9" class="text-[10px] text-af-atone text-end mt-0.5">
            {{ brouillon.length }}/{{ CONTENU_MAX }}
          </p>
        </div>
        <button
          type="submit"
          :disabled="!peutEnvoyer || envoiEnCours"
          class="flex size-11 shrink-0 items-center justify-center rounded-full bg-af-chocolat text-af-surface transition-colors hover:bg-af-chocolat-fonce disabled:cursor-not-allowed disabled:bg-af-sable disabled:text-af-atone"
          :aria-label="t('commun.actions.envoyer')"
        >
          <font-awesome-icon :icon="envoiEnCours ? 'fa-solid fa-spinner' : 'fa-solid fa-paper-plane'" :class="{ 'animate-spin': envoiEnCours }" />
        </button>
      </form>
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
