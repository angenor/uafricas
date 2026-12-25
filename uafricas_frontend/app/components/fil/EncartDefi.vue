<template>
  <!-- Encart « Défi du jour » de la colonne de droite (maquette v2, 6.3) :
       médaille, sens, réponses des amis, le seul bouton plein de la colonne,
       le lien vers un duel ; puis les duels qui attendent quelque chose. -->
  <section v-if="infos" class="rounded-lg border border-af-bordure bg-af-surface p-4" :aria-labelledby="idTitre">
    <p class="text-[12px] font-semibold tracking-wide text-af-chocolat uppercase">{{ t('accueil.africanite.defi.du_jour') }}</p>
    <div class="mt-2 flex items-center gap-3">
      <span class="grid size-14 shrink-0 place-items-center rounded-full border-2 border-dashed border-af-chocolat/50 bg-af-fond">
        <FilAnimal :nom="animalDuDefi(infos.defi)" :taille="44" />
      </span>
      <h2 :id="idTitre" class="text-[20px]/[1.2] text-af-encre">{{ t(`accueil.africanite.defis.${infos.defi}.titre`) }}</h2>
    </div>
    <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ t(`accueil.africanite.defis.${infos.defi}.sens`) }}</p>

    <div v-if="infos.amis.length" class="mt-3 flex items-center gap-2">
      <span class="flex">
        <img v-for="a in infos.amis.filter(x => x.image_url).slice(0, 4)" :key="a.id" :src="resoudreMedia(a.image_url) ?? ''" :alt="t('accueil.africanite.reponse_de', { nom: a.prenom })" class="-me-2 size-9 rounded-sm border-2 border-af-surface object-cover" />
      </span>
      <span class="text-[13px] text-af-atone">{{ t('accueil.africanite.defi.amis', { n: infos.amis.length }, infos.amis.length) }}</span>
    </div>

    <button type="button" class="mt-3 inline-flex min-h-11 w-full items-center justify-center gap-2 rounded bg-af-chocolat font-semibold text-af-surface transition-colors duration-150 hover:bg-af-encre" @click="$emit('relever', infos.defi)">
      {{ infos.moi_releve ? t('accueil.africanite.defi.relever_encore') : t('accueil.africanite.defi.relever') }}
    </button>
    <button type="button" class="mt-1 inline-flex min-h-10 w-full items-center justify-center gap-2 text-[14px] font-semibold text-af-chocolat hover:underline" @click="$emit('duel', infos.defi)">
      <font-awesome-icon icon="fa-solid fa-people-arrows" class="size-4" aria-hidden="true" />
      {{ t('accueil.duel.lancer_avec_ami') }}
    </button>

    <!-- Duels : ceux qui attendent une réponse, en cours ou terminés depuis peu. -->
    <div v-if="visibles.length" class="mt-3 border-t border-af-bordure pt-3">
      <p class="mb-2 flex items-baseline justify-between text-[12px] font-semibold tracking-wide text-af-atone uppercase">
        {{ t('accueil.duel.vos_duels') }}
        <button v-if="tous.length > 3" type="button" class="text-[12px] text-af-chocolat normal-case" @click="toutVoir = !toutVoir">
          {{ toutVoir ? t('accueil.duel.moins') : t('accueil.duel.tout_voir', { n: tous.length }) }}
        </button>
      </p>
      <ul class="grid gap-2">
        <li v-for="d in visibles" :key="d.id" class="flex gap-2.5 rounded p-2" :class="d.a_repondre ? 'bg-af-or/15' : d.phase === 'en_cours' ? 'bg-af-vert/10' : 'bg-af-fond'">
          <AfricansAvatar :nom="nomDe(autre(d))" :src="resoudreMedia(autre(d)?.photo_url)" :taille="32" />
          <div class="grid min-w-0 flex-1 gap-0.5 text-[13px]/[1.35]">
            <b class="font-semibold text-af-encre">{{ titre(d) }}</b>
            <span class="flex items-center gap-1 text-af-corps">
              <FilAnimal :nom="animalDuDefi(d.defi)" :taille="20" />
              {{ t(`accueil.africanite.defis.${d.defi}.titre`) }}<template v-if="jourDe(d)"> · {{ jourDe(d) }}</template>
            </span>
            <em class="text-af-atone not-italic">{{ etat(d) }}</em>
            <span v-if="d.mot" class="text-af-corps italic">« {{ d.mot }} »</span>

            <span v-if="d.a_repondre && autreJour !== d.id" class="mt-1 flex flex-wrap gap-1.5">
              <button type="button" class="min-h-8 rounded border border-af-encre px-3 font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat" @click="decider(d, 'accepter')">
                {{ d.propose_par === d.lanceur.id ? t('accueil.duel.accepte') : t('accueil.duel.d_accord') }}
              </button>
              <button type="button" class="min-h-8 rounded border border-af-chocolat px-3 font-semibold text-af-chocolat" @click="autreJour = d.id">{{ t('accueil.duel.autre_jour') }}</button>
              <button v-if="d.mon_role === 'adversaire'" type="button" class="min-h-8 px-2 text-af-atone hover:underline" @click="decider(d, 'refuser')">{{ t('accueil.duel.decliner') }}</button>
            </span>
            <form v-if="autreJour === d.id" class="mt-1 flex flex-wrap gap-1.5" @submit.prevent="proposer(d)">
              <input v-model="jourAutre" type="date" :min="demain" :max="dansTrenteJours" required class="min-h-8 rounded border border-af-bordure bg-af-surface px-1.5" :aria-label="t('accueil.duel.date')" />
              <select v-model="heureAutre" class="min-h-8 rounded border border-af-bordure bg-af-surface px-1.5" :aria-label="t('accueil.duel.heure')">
                <option v-for="h in HEURES" :key="h" :value="h">{{ h }} h</option>
              </select>
              <button type="submit" class="min-h-8 rounded border border-af-encre px-3 font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat">{{ t('accueil.duel.proposer') }}</button>
            </form>
            <button v-if="d.peut_poster" type="button" class="mt-1 min-h-8 self-start rounded border border-af-encre px-3 font-semibold text-af-encre hover:border-af-chocolat hover:text-af-chocolat" @click="$emit('photo', d)">{{ t('accueil.duel.poster') }}</button>
            <button v-if="d.mon_role === 'lanceur' && d.etat === 'attente'" type="button" class="mt-1 self-start text-af-atone hover:underline" @click="decider(d, 'annuler')">{{ t('accueil.duel.annuler') }}</button>
          </div>
        </li>
      </ul>
    </div>

    <!-- Les duels de deux amis communs : on vote pendant 24 h. -->
    <div v-for="d in aVoter" :key="d.id" class="mt-3 border-t border-af-bordure pt-3">
      <p class="mb-2 text-[13px] font-semibold text-af-encre">{{ t('accueil.duel.a_voter', { a: d.joueurs[0]?.prenom, b: d.joueurs[1]?.prenom, defi: t(`accueil.africanite.defis.${d.defi}.titre`) }) }}</p>
      <div class="grid grid-cols-2 gap-2">
        <button
          v-for="j in d.joueurs"
          :key="j.id"
          type="button"
          class="overflow-hidden rounded border text-start transition-colors duration-150 disabled:cursor-default"
          :class="d.mon_vote === j.id ? 'border-2 border-af-chocolat' : 'border-af-bordure hover:border-af-chocolat'"
          :disabled="!d.peut_voter || !d.joueurs.every(x => x.photo_url_duel)"
          :aria-pressed="d.mon_vote === j.id"
          @click="voter(d, j.id)"
        >
          <img v-if="j.photo_url_duel" :src="resoudreMedia(j.photo_url_duel) ?? ''" :alt="t('accueil.africanite.reponse_de', { nom: j.prenom })" class="h-28 w-full object-cover" />
          <span v-else class="grid h-28 place-items-center bg-af-fond text-[12px] text-af-atone">{{ t('accueil.duel.photo_attendue') }}</span>
          <span class="block px-2 py-1 text-[13px] font-semibold text-af-encre">{{ j.prenom }}</span>
        </button>
      </div>
      <p class="mt-1 text-[12px] text-af-atone">{{ d.mon_vote ? t('accueil.duel.voix_comptee') : t('accueil.duel.votez') }}</p>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { DefiDuJourAPI, DuelAPI, MembreDuel } from '~/composables/useAfricanite'
import { animalDuDefi } from '~/utils/defisAfricanite'

const emit = defineEmits<{ relever: [defi: DefiDuJourAPI['defi']], duel: [defi: DefiDuJourAPI['defi']], photo: [duel: DuelAPI], message: [texte: string] }>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const userStore = useUserStore()
const { defiDuJour, duels, deciderDuel, voterDuel, resoudreMedia, messageDe } = useAfricanite()

const HEURES = [8, 10, 12, 14, 16, 18, 20, 21]
const idTitre = useId()
const infos = ref<DefiDuJourAPI | null>(null)
const tous = ref<DuelAPI[]>([])
const aVoter = ref<DuelAPI[]>([])
const toutVoir = ref(false)
const autreJour = ref<string | null>(null)
const jourIso = (d: number) => new Date(Date.now() + d * 86_400_000).toISOString().slice(0, 10)
const demain = jourIso(1)
const dansTrenteJours = jourIso(30)
const jourAutre = ref(demain)
const heureAutre = ref(18)

const visibles = computed(() => (toutVoir.value ? tous.value : tous.value.slice(0, 3)))
const moi = computed(() => userStore.user?.id)
const nomDe = (m: MembreDuel | null | undefined) => (m ? `${m.prenom ?? ''} ${m.nom ?? ''}`.trim() : t('accueil.duel.tous'))
const autre = (d: DuelAPI) => (d.lanceur.id === moi.value ? d.adversaire : d.lanceur)

const titre = (d: DuelAPI) => d.ouvert_a_tous && d.mon_role === 'lanceur'
  ? t('accueil.duel.ouvert_amis')
  : t('accueil.duel.avec', { nom: nomDe(autre(d)) })

const jourDe = (d: DuelAPI) => {
  const q = d.debut_at ?? d.quand
  return q ? new Intl.DateTimeFormat(localeIntl.value, { weekday: 'long', day: 'numeric', month: 'long', hour: 'numeric' }).format(new Date(q)) : ''
}

function etat(d: DuelAPI): string {
  if (d.phase === 'en_cours') return d.peut_poster ? t('accueil.duel.etats.a_toi') : t('accueil.duel.etats.en_cours')
  if (d.phase === 'a_venir') return t('accueil.duel.etats.fixe')
  if (d.phase === 'termine') {
    const [a, b] = d.joueurs
    if (!a || !b) return ''
    if ((a.voix ?? 0) === (b.voix ?? 0)) return t('accueil.duel.etats.egalite', { n: a.voix ?? 0 })
    const g = (a.voix ?? 0) > (b.voix ?? 0) ? a : b
    const p = g === a ? b : a
    return t('accueil.duel.etats.gagne', { nom: g.prenom, a: g.voix ?? 0, b: p.voix ?? 0 })
  }
  if (d.a_repondre) return d.propose_par === d.lanceur.id ? t('accueil.duel.etats.recu') : t('accueil.duel.etats.contre_ami')
  return d.propose_par === moi.value && d.mon_role === 'adversaire' ? t('accueil.duel.etats.contre_moi') : t('accueil.duel.etats.attente')
}

async function charger() {
  try {
    const [i, d] = await Promise.all([defiDuJour(), duels()])
    infos.value = i
    // D'abord ce qui attend ma réponse, puis les duels en cours.
    tous.value = d.mes
      .filter(x => x.etat === 'attente' || x.etat === 'fixe')
      .sort((a, b) => Number(b.a_repondre) - Number(a.a_repondre) || Number(b.phase === 'en_cours') - Number(a.phase === 'en_cours'))
    aVoter.value = d.a_voter
  }
  catch { /* encart muet en cas d'échec */ }
}

async function decider(d: DuelAPI, action: 'accepter' | 'refuser' | 'annuler') {
  try {
    await deciderDuel(d.id, action)
    emit('message', t(`accueil.duel.toasts.${action}`))
    await charger()
  }
  catch (e) { emit('message', messageDe(e, t('accueil.duel.erreur'))) }
}

async function proposer(d: DuelAPI) {
  const [a, m, j] = jourAutre.value.split('-').map(Number)
  try {
    await deciderDuel(d.id, 'autre_jour', new Date(a!, m! - 1, j!, heureAutre.value).toISOString())
    autreJour.value = null
    emit('message', t('accueil.duel.toasts.autre_jour'))
    await charger()
  }
  catch (e) { emit('message', messageDe(e, t('accueil.duel.erreur'))) }
}

async function voter(d: DuelAPI, pour: string) {
  try {
    await voterDuel(d.id, pour)
    d.mon_vote = pour
  }
  catch (e) { emit('message', messageDe(e, t('accueil.duel.erreur'))) }
}

onMounted(charger)
defineExpose({ recharger: charger })
</script>
