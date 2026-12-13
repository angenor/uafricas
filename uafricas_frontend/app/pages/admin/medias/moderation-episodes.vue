<script setup lang="ts">
/**
 * File de modération des **épisodes** (feature 009, US1, FR-040 à FR-043).
 *
 * Triée par **échéance** et non par ancienneté : un épisode attendu à l'antenne
 * samedi ne doit pas être traité au même rang qu'un contenu sans date. Les
 * épisodes non programmés viennent ensuite, par ordre d'arrivée.
 *
 * À ne pas confondre avec `/admin/medias/propositions` : là-bas ce sont des
 * brouillons soumis par des contributeurs extérieurs, ici de vraies lignes
 * `episode_*` déjà rattachées à leur programme.
 *
 * Lot 3 du back-office : tableau commun, lecture dans un panneau latéral,
 * décisions groupées (chaque épisode passe par sa route unitaire, donc garde
 * sa transaction, sa notification et son audit).
 */
import type { TableColumn, FilterDefinition } from '~/types/admin'
import { MOTIF_REJET_MIN, type EpisodeAModerer } from '~/composables/useAdminMediaModeration'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Épisodes à valider, Administration' })

const {
  file, pagination, filtres, loading, error,
  charger, valider, rejeter, delaiLisible, urgence,
} = useAdminMediaModeration()
const { rafraichir: rafraichirFiles } = useAdminATraiter()
lireFiltresAdresse(useRoute().query, filtres, ['etat', 'type', 'tri'])

// ── Filtres et colonnes ───────────────────────────────────────
const definitionsFiltres: FilterDefinition[] = [
  { key: 'etat', label: 'État', type: 'select', defaultValue: 'en_attente', options: [
    { label: 'En attente', value: 'en_attente' },
    { label: 'Refusés', value: 'rejete' },
    { label: 'Publiés', value: 'publie' },
  ] },
  { key: 'type', label: 'Famille', type: 'select', placeholder: 'télé et radio', options: [
    { label: 'Télévision', value: 'tele' },
    { label: 'Radio', value: 'radio' },
  ] },
  { key: 'tri', label: 'Tri', type: 'select', defaultValue: 'echeance', options: [
    { label: 'Par échéance', value: 'echeance' },
    { label: 'Par ancienneté', value: 'anciennete' },
  ] },
]

const colonnes: TableColumn[] = [
  { key: 'titre', label: 'Épisode' },
  { key: 'emission', label: 'Programme' },
  { key: 'auteur', label: 'Auteur', width: 'w-40' },
  { key: 'anciennete_heures', label: 'Attente', width: 'w-24', align: 'right' },
  { key: 'heures_avant_echeance', label: 'Diffusion', width: 'w-44' },
]

const enAttente = computed(() => !filtres.etat || filtres.etat === 'en_attente')

const relire = () => {
  pagination.page = 1
  charger()
}

// ── Messages ──────────────────────────────────────────────────
const messageAction = ref<string | null>(null)
const erreurAction = ref<string | null>(null)
const annoncer = (message: string) => {
  messageAction.value = message
  setTimeout(() => { messageAction.value = null }, 4500)
}

// ── Panneau de lecture ────────────────────────────────────────
const ouvert = ref<EpisodeAModerer | null>(null)

const suivantApres = (id: string) => {
  const i = file.value.findIndex(e => e.id === id)
  return file.value[i + 1] ?? file.value[i - 1] ?? null
}

const validerUn = async (episode: EpisodeAModerer) => {
  erreurAction.value = null
  const suivant = suivantApres(episode.id)
  try {
    await valider(episode.id)
    annoncer(`« ${episode.titre} » est publié.`)
    // Après une décision, l'épisode suivant s'affiche seul.
    if (ouvert.value?.id === episode.id) ouvert.value = suivant
    rafraichirFiles(true)
  }
  catch (e: any) {
    erreurAction.value = e?.data?.error || e?.message || 'Validation impossible'
  }
}

// ── Sélection et décisions groupées ───────────────────────────
const selection = ref<string[]>([])
const enCours = ref(false)

const bilanEnPhrase = (bilan: { reussis: string[], echecs: { erreur: string }[] }, verbe: string) => {
  const ok = bilan.reussis.length
  const ko = bilan.echecs.length
  const debut = `${ok} épisode${ok > 1 ? 's' : ''} ${verbe}${ok > 1 ? 's' : ''}`
  return ko ? `${debut} ; ${ko} refusé${ko > 1 ? 's' : ''} par le serveur (${bilan.echecs[0]!.erreur}).` : `${debut}.`
}

const validerGroupe = async (ids: string[]) => {
  enCours.value = true
  erreurAction.value = null
  const bilan = await appliquerAChacun(ids, id => valider(id))
  enCours.value = false
  selection.value = []
  ;(bilan.echecs.length ? (m: string) => { erreurAction.value = m } : annoncer)(bilanEnPhrase(bilan, 'publié'))
  rafraichirFiles(true)
  if (!file.value.length) charger()
}

// ── Rejet motivé (un ou plusieurs) ────────────────────────────
const MOTIFS_PRETS = [
  'Le média ne se lit pas ou le lien est mort.',
  "Le contenu ne correspond pas au programme annoncé.",
  'Le son ou l\'image est de trop mauvaise qualité pour la diffusion.',
  'Le titre ou la description est incomplet.',
]
const cibleRejet = ref<EpisodeAModerer[] | null>(null)
const motif = ref('')
const motifValide = computed(() => motif.value.trim().length >= MOTIF_REJET_MIN)

const ouvrirRejet = (episodes: EpisodeAModerer[]) => {
  cibleRejet.value = episodes
  motif.value = ''
  erreurAction.value = null
}

const executerRejet = async () => {
  const cibles = cibleRejet.value
  if (!cibles?.length || !motifValide.value) return
  enCours.value = true
  const suivant = cibles.length === 1 ? suivantApres(cibles[0]!.id) : null
  const bilan = await appliquerAChacun(cibles.map(e => e.id), id => rejeter(id, motif.value.trim()))
  enCours.value = false
  cibleRejet.value = null
  selection.value = []
  if (cibles.length === 1 && !bilan.echecs.length) {
    annoncer(`« ${cibles[0]!.titre} » est refusé. Son auteur reçoit le motif et peut corriger.`)
    if (ouvert.value?.id === cibles[0]!.id) ouvert.value = suivant
  }
  else if (bilan.echecs.length) {
    erreurAction.value = bilanEnPhrase(bilan, 'refusé')
  }
  else {
    annoncer(`${bilanEnPhrase(bilan, 'refusé')} Leurs auteurs reçoivent le motif.`)
  }
  rafraichirFiles(true)
  if (!file.value.length) charger()
}

const episodesDe = (ids: string[]) => file.value.filter(e => ids.includes(e.id))

// ── Affichage ─────────────────────────────────────────────────
const classeUrgence = (heures: number | null) => ({
  depassee: 'text-error font-semibold',
  proche: 'text-warning font-semibold',
  normale: 'text-base-content/70',
}[urgence(heures)])

const ancienneteLisible = (heures: number) =>
  heures < 24 ? `${heures} h` : `${Math.floor(heures / 24)} j`

const auteur = (episode: EpisodeAModerer) => episode.auteur_nom_complet || 'Membre'

const estVideo = (url?: string | null) => !!url && /\.(mp4|webm|mov)(\?|$)/i.test(url)
const estAudio = (url?: string | null) => !!url && /\.(mp3|ogg|wav|m4a|aac)(\?|$)/i.test(url)

watch([() => pagination.page, () => pagination.parPage], charger)
onMounted(charger)
</script>

<template>
  <div>
    <AdminPageHeader titre="Épisodes à valider" sous-titre="Épisodes versés par les co-détenteurs des supports">
      <template #actions>
        <NuxtLink to="/admin/medias/emissions" class="btn btn-ghost btn-sm">
          <font-awesome-icon icon="film" class="me-1" /> Programmes
        </NuxtLink>
      </template>
    </AdminPageHeader>

    <AdminFilters :filtres="definitionsFiltres" :model-value="filtres" @rechercher="relire" @reinitialiser="relire" />

    <div v-if="erreurAction" role="alert" class="alert alert-error mb-3">
      <font-awesome-icon icon="circle-exclamation" />
      <span>{{ erreurAction }}</span>
      <button type="button" class="btn btn-ghost btn-xs" aria-label="Fermer" @click="erreurAction = null">
        <font-awesome-icon icon="xmark" />
      </button>
    </div>
    <div v-if="messageAction" role="status" class="alert alert-success mb-3">
      <font-awesome-icon icon="circle-check" />
      <span>{{ messageAction }}</span>
    </div>

    <AdminDataTable
      v-model:selection="selection"
      :colonnes="colonnes"
      :donnees="file"
      :pagination="pagination"
      :loading="loading"
      :erreur="error"
      :selectable="enAttente"
      cliquable
      :vide="enAttente ? 'Aucun épisode n\'attend de validation.' : 'Aucun épisode dans cet état.'"
      @aller-page="(p: number) => (pagination.page = p)"
      @ouvrir="(e: EpisodeAModerer) => (ouvert = e)"
      @reessayer="charger"
    >
      <template #cell-titre="{ item }">
        <div class="font-semibold">
          <span v-if="item.numero_episode" class="text-base-content/50">{{ item.numero_episode }}. </span>
          {{ item.titre }}
        </div>
        <div v-if="!item.media_url" class="text-xs text-error">Média manquant</div>
        <div v-else-if="item.motif_rejet" class="max-w-80 truncate text-xs text-base-content/60" :title="item.motif_rejet">
          Refus : {{ item.motif_rejet }}
        </div>
      </template>
      <template #cell-emission="{ item }">
        <div>{{ item.emission?.nom || '–' }}</div>
        <div class="text-xs text-base-content/60">
          {{ item.support?.nom || '–' }} · {{ item.type_support === 'chaine_tv' ? 'Télé' : 'Radio' }}
        </div>
      </template>
      <template #cell-auteur="{ item }">
        {{ auteur(item) }}
      </template>
      <template #cell-anciennete_heures="{ item }">
        {{ ancienneteLisible(item.anciennete_heures) }}
      </template>
      <template #cell-heures_avant_echeance="{ item }">
        <span :class="classeUrgence(item.heures_avant_echeance)">{{ delaiLisible(item.heures_avant_echeance) }}</span>
      </template>

      <template #actions="{ item }">
        <template v-if="item.etat === 'en_attente'">
          <button type="button" class="btn btn-ghost btn-xs text-success" :title="`Valider « ${item.titre} »`" @click="validerUn(item)">
            <font-awesome-icon icon="check" />
            <span class="sr-only">Valider</span>
          </button>
          <button type="button" class="btn btn-ghost btn-xs text-error" :title="`Refuser « ${item.titre} »`" @click="ouvrirRejet([item])">
            <font-awesome-icon icon="xmark" />
            <span class="sr-only">Refuser</span>
          </button>
        </template>
      </template>

      <template #actions-groupees="{ ids }">
        <button type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="validerGroupe(ids)">
          <font-awesome-icon icon="check" /> Valider
        </button>
        <button type="button" class="btn btn-sm" :disabled="enCours" @click="ouvrirRejet(episodesDe(ids))">
          <font-awesome-icon icon="xmark" /> Refuser…
        </button>
        <span v-if="enCours" class="loading loading-spinner loading-sm" />
      </template>
    </AdminDataTable>

    <!-- Lecture d'un épisode -->
    <AdminPanneau
      :ouvert="!!ouvert"
      :titre="ouvert?.titre"
      :sous-titre="ouvert ? `${ouvert.emission?.nom || 'Programme'} · ${ouvert.support?.nom || ''}` : ''"
      largeur="lg"
      @fermer="ouvert = null"
    >
      <template v-if="ouvert">
        <div v-if="ouvert.media_url" class="mb-4 overflow-hidden rounded-box border border-base-300 bg-base-200">
          <video v-if="estVideo(ouvert.media_url)" :src="ouvert.media_url" controls preload="metadata" class="w-full" />
          <audio v-else-if="estAudio(ouvert.media_url)" :src="ouvert.media_url" controls preload="metadata" class="w-full" />
          <a v-else :href="ouvert.media_url" target="_blank" rel="noopener" class="flex items-center gap-2 p-3 link">
            <font-awesome-icon icon="arrow-up-right-from-square" /> Ouvrir le média
          </a>
        </div>
        <p v-else class="alert alert-warning mb-4">Aucun média n'est joint à cet épisode.</p>

        <dl class="grid grid-cols-[8rem_1fr] gap-x-4 gap-y-2 text-sm">
          <dt class="text-base-content/60">Auteur</dt>
          <dd>{{ auteur(ouvert) }}</dd>
          <dt class="text-base-content/60">Attend</dt>
          <dd>depuis {{ ancienneteLisible(ouvert.anciennete_heures) }}</dd>
          <dt class="text-base-content/60">Diffusion</dt>
          <dd :class="classeUrgence(ouvert.heures_avant_echeance)">{{ delaiLisible(ouvert.heures_avant_echeance) }}</dd>
          <template v-if="ouvert.motif_rejet">
            <dt class="text-base-content/60">Motif du refus</dt>
            <dd>{{ ouvert.motif_rejet }}</dd>
          </template>
        </dl>

        <h3 class="mt-5 mb-1 text-sm font-semibold text-base-content/70">Description</h3>
        <p class="whitespace-pre-line text-sm">{{ ouvert.description || 'Aucune description.' }}</p>
      </template>

      <template #pied>
        <NuxtLink v-if="ouvert" :to="`/admin/medias/emissions/${ouvert.emission_id}`" class="btn btn-ghost btn-sm">
          Voir le programme
        </NuxtLink>
        <template v-if="ouvert?.etat === 'en_attente'">
          <button type="button" class="btn btn-outline btn-sm ms-auto" @click="ouvrirRejet([ouvert])">
            Refuser…
          </button>
          <button type="button" class="btn btn-primary btn-sm" @click="validerUn(ouvert)">
            <font-awesome-icon icon="check" /> Valider
          </button>
        </template>
      </template>
    </AdminPanneau>

    <!-- Rejet : le motif est obligatoire, il part dans la notification -->
    <dialog class="modal" :open="!!cibleRejet">
      <div v-if="cibleRejet" class="modal-box">
        <h3 class="font-display text-lg mb-2">
          {{ cibleRejet.length === 1 ? `Refuser « ${cibleRejet[0]!.titre} »` : `Refuser ${cibleRejet.length} épisodes` }}
        </h3>
        <p class="text-sm text-base-content/70 mb-3">
          Le motif est transmis {{ cibleRejet.length === 1 ? 'à son auteur, qui pourra' : 'à chaque auteur, qui pourra' }}
          corriger et resoumettre. Un refus sans explication serait une impasse.
        </p>
        <div class="mb-2 flex flex-wrap gap-1.5">
          <button
            v-for="m in MOTIFS_PRETS"
            :key="m"
            type="button"
            class="btn btn-xs btn-outline"
            @click="motif = m"
          >
            {{ m }}
          </button>
        </div>
        <textarea
          v-model="motif"
          class="textarea w-full h-28"
          aria-label="Motif du refus"
          :placeholder="`Motif du refus (${MOTIF_REJET_MIN} caractères au moins)`"
        />
        <p class="text-xs mt-1" :class="motifValide ? 'text-base-content/60' : 'text-warning'">
          {{ motif.trim().length }} / {{ MOTIF_REJET_MIN }} caractères au moins
        </p>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost" @click="cibleRejet = null">Annuler</button>
          <button type="button" class="btn btn-error" :disabled="!motifValide || enCours" @click="executerRejet">
            {{ cibleRejet.length === 1 ? "Refuser l'épisode" : `Refuser les ${cibleRejet.length} épisodes` }}
          </button>
        </div>
      </div>
      <div class="modal-backdrop" @click="cibleRejet = null" />
    </dialog>
  </div>
</template>
