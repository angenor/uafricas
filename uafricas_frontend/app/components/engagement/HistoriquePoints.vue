<script setup lang="ts">
/**
 * `<component :is="'NuxtLink'">` ne résout PAS le composant : la chaîne est
 * rendue telle quelle, et le navigateur reçoit une balise `<NuxtLink>` inerte
 * un lien qui n'en est pas un. `resolveComponent` le résout pour de bon.
 */
const LienNuxt = resolveComponent('NuxtLink')

/**
 * Historique des points : liste paginée, filtres catégorie + période.
 * Tailwind v4 pur (Principe VI).
 *
 * Aucun libellé du barème n'est écrit ici : `libelle` vient de la règle, la
 * catégorie du mouvement lui-même. Le composant charge son propre journal parce
 * que ses filtres et sa pagination lui sont propres.
 */
import { computed, ref, onMounted } from 'vue'
import {
  useEngagement,
  type MouvementPoints,
  type CategorieVentilation,
} from '~/composables/useEngagement'

const props = defineProps<{
  /** Catégories réellement présentes dans le journal (alimente le filtre). */
  categories: CategorieVentilation[]
}>()

const { t } = useI18n()
const { formaterDate: formaterDateLocale, formaterNombre } = useFormatLocale()
const { listerMonJournal } = useEngagement()

const mouvements = ref<MouvementPoints[]>([])
const total = ref(0)
const page = ref(1)
const taille = 20
const chargement = ref(true)

const filtreCategorie = ref('')
const filtreDepuis = ref('')
const filtreJusquA = ref('')

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / taille)))

const charger = async (p = 1) => {
  chargement.value = true
  try {
    const res = await listerMonJournal(p, taille, {
      categorie: filtreCategorie.value || undefined,
      depuis: filtreDepuis.value || undefined,
      jusquA: filtreJusquA.value || undefined,
    })
    if (res) {
      mouvements.value = res.elements
      total.value = res.total
      page.value = res.page
    }
  } catch {
    mouvements.value = []
    total.value = 0
  } finally {
    chargement.value = false
  }
}

/** Tout changement de filtre ramène à la première page. */
const appliquerFiltres = () => charger(1)

const reinitialiser = () => {
  filtreCategorie.value = ''
  filtreDepuis.value = ''
  filtreJusquA.value = ''
  charger(1)
}

const changerPage = (p: number) => {
  if (p < 1 || p > totalPages.value) return
  charger(p)
}

onMounted(() => charger(1))

const auMoinsUnFiltre = computed(
  () => !!(filtreCategorie.value || filtreDepuis.value || filtreJusquA.value),
)

const formaterDate = (iso: string) =>
  formaterDateLocale(iso, { day: '2-digit', month: 'short', year: 'numeric' })

const signe = (n: number) => (n > 0 ? `+${formaterNombre(n)}` : formaterNombre(n))

/**
 * Mention d'écrêtage (R14). `plafond_atteint` couvre deux situations très
 * différentes pour le membre : les confondre ferait croire à une perte de points
 * là où il n'y en a pas, ou l'inverse.
 */
/**
 * Familles de contenus telles qu'elles sont écrites sur le mouvement, rendues
 * lisibles (clés de traduction). Une famille absente de cette table s'affiche brute plutôt que de
 * disparaître : mieux vaut un `type_objet` technique qu'une ligne muette.
 */
const LIBELLE_FAMILLE: Record<string, string> = {
  codimoi: 'engagement.familles.codimoi',
  factcheck: 'engagement.familles.factcheck',
  biblio_humaine: 'engagement.familles.biblio_humaine',
  video: 'engagement.familles.video',
  fiche_pays: 'engagement.familles.fiche_pays',
  profil: 'engagement.familles.profil',
  chaine_tv: 'engagement.familles.chaine_tv',
  station_radio: 'engagement.familles.station_radio',
  emission_tele: 'engagement.familles.emission_tele',
  emission_radio: 'engagement.familles.emission_radio',
  episode_tele: 'engagement.familles.episode_tele',
  episode_radio: 'engagement.familles.episode_radio',
  personnalite_connue: 'engagement.familles.personnalite_connue',
  recette_culinaire: 'engagement.familles.recette_culinaire',
  cadeau: 'engagement.familles.cadeau',
}

const ICONE_FAMILLE: Record<string, string> = {
  codimoi: 'comments',
  factcheck: 'magnifying-glass-chart',
  biblio_humaine: 'book-open',
  video: 'video',
  fiche_pays: 'earth-africa',
  profil: 'user',
  chaine_tv: 'tv',
  station_radio: 'radio',
  emission_tele: 'layer-group',
  emission_radio: 'layer-group',
  episode_tele: 'photo-film',
  episode_radio: 'microphone',
  personnalite_connue: 'user-tie',
  recette_culinaire: 'utensils',
  cadeau: 'gift',
}

/**
 * Lien vers le contenu concerné, `undefined` quand aucune page de détail
 * n'existe. Codi-moi et le fact-check vivent dans des cartes et des modales,
 * pas sur une route dédiée : y renvoyer produirait un 404. Un cadeau pointe sur
 * la transaction, qui n'a pas non plus de page.
 */
const lienContenu = (m: MouvementPoints): string | undefined => {
  if (!m.objet_id) return undefined
  switch (m.type_objet) {
    case 'video': return `/vidafrica/${m.objet_id}`
    case 'profil':
    case 'biblio_humaine': return `/profil/${m.objet_id}`
    case 'fiche_pays': return `/opportunite-afrique/${m.objet_id}`
    default: return undefined
  }
}

const mentionPlafond = (m: MouvementPoints): string | null => {
  if (!m.plafond_atteint) return null
  return m.points > 0
    ? t('engagement.historique.ecrete', { nb: formaterNombre(m.points) }, m.points)
    : t('engagement.historique.plafond_atteint')
}

</script>

<template>
  <section class="space-y-4">
    <h2 class="font-oswald text-xl font-bold text-af-encre">{{ t('engagement.historique.titre') }}</h2>

    <!-- Filtres -->
    <div class="flex flex-wrap items-end gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
      <label class="flex min-w-40 flex-1 flex-col gap-1">
        <span class="text-xs font-medium text-af-atone">{{ t('engagement.historique.categorie') }}</span>
        <select
          v-model="filtreCategorie"
          class="rounded-lg border border-af-bordure px-3 py-2 text-sm focus:border-custom-green focus:outline-none"
          @change="appliquerFiltres"
        >
          <option value="">{{ t('engagement.historique.toutes_categories') }}</option>
          <option v-for="c in props.categories" :key="c.code || 'autres'" :value="c.code || ''">
            {{ c.libelle }}
          </option>
        </select>
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-xs font-medium text-af-atone">{{ t('engagement.historique.du') }}</span>
        <input
          v-model="filtreDepuis"
          type="date"
          class="rounded-lg border border-af-bordure px-3 py-2 text-sm focus:border-custom-green focus:outline-none"
          @change="appliquerFiltres"
        >
      </label>

      <label class="flex flex-col gap-1">
        <span class="text-xs font-medium text-af-atone">{{ t('engagement.historique.au') }}</span>
        <input
          v-model="filtreJusquA"
          type="date"
          class="rounded-lg border border-af-bordure px-3 py-2 text-sm focus:border-custom-green focus:outline-none"
          @change="appliquerFiltres"
        >
      </label>

      <button
        v-if="auMoinsUnFiltre"
        type="button"
        class="rounded-lg px-3 py-2 text-sm text-af-atone transition hover:bg-af-fond hover:text-af-encre"
        @click="reinitialiser"
      >
        <font-awesome-icon icon="fa-solid fa-xmark" /> {{ t('commun.actions.reinitialiser') }}
      </button>
    </div>

    <!-- Liste -->
    <div class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
      <p v-if="chargement" class="px-5 py-10 text-center text-sm text-af-atone">
        <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin" /> {{ t('commun.etats.chargement') }}
      </p>

      <p v-else-if="mouvements.length === 0" class="px-5 py-10 text-center text-sm text-af-atone">
        {{ auMoinsUnFiltre
          ? t('engagement.historique.aucun_filtre')
          : t('engagement.historique.aucun') }}
      </p>

      <ul v-else class="divide-y divide-af-bordure">
        <li
          v-for="m in mouvements"
          :key="m.id"
          class="flex items-start justify-between gap-3 px-5 py-3.5"
        >
          <div class="min-w-0">
            <p class="truncate text-sm font-medium text-af-encre">
              {{ m.libelle || m.type_action }}
            </p>
            <div class="mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
              <span class="text-af-atone">{{ formaterDate(m.created_at) }}</span>
              <!--
                Depuis le recadrage, un mouvement dit « J'aime reçu sur un
                contenu » sans dire lequel : trois j'aime le même jour
                deviendraient indiscernables. La famille est donc rendue
                lisible, avec un lien quand la page de détail existe.
              -->
              <component
                :is="lienContenu(m) ? LienNuxt : 'span'"
                v-if="m.type_objet"
                :to="lienContenu(m)"
                class="inline-flex items-center gap-1 rounded-full bg-af-fond px-2 py-0.5 text-af-corps"
                :class="lienContenu(m) ? 'transition hover:bg-af-bordure hover:text-af-encre' : ''"
              >
                <font-awesome-icon :icon="`fa-solid fa-${ICONE_FAMILLE[m.type_objet] || 'circle-nodes'}`" />
                {{ LIBELLE_FAMILLE[m.type_objet] ? t(LIBELLE_FAMILLE[m.type_objet]!) : m.type_objet }}
              </component>
              <span
                v-if="m.categorie_libelle"
                class="rounded-full bg-af-fond px-2 py-0.5 text-af-corps"
              >{{ m.categorie_libelle }}</span>
              <span v-if="mentionPlafond(m)" class="font-medium text-af-chocolat">
                <font-awesome-icon icon="fa-solid fa-circle-info" />
                {{ mentionPlafond(m) }}
              </span>
            </div>
          </div>

          <div class="shrink-0 ps-2 text-end">
            <span
              class="font-oswald text-base font-bold"
              :class="m.points > 0 ? 'text-custom-green' : m.points < 0 ? 'text-af-faux' : 'text-af-atone'"
            >{{ signe(m.points) }}</span>
            <span v-if="m.reputation_delta !== 0" class="block text-[11px] text-custom-chocolat">
              {{ t('engagement.historique.reputation', { valeur: signe(m.reputation_delta) }) }}
            </span>
            <span class="block text-[11px] text-af-atone">{{ t('engagement.historique.solde', { n: formaterNombre(m.solde_apres) }) }}</span>
          </div>
        </li>
      </ul>

      <div
        v-if="totalPages > 1"
        class="flex items-center justify-between border-t border-af-bordure px-5 py-3"
      >
        <button
          type="button"
          class="text-sm text-af-atone transition hover:text-af-encre disabled:opacity-40"
          :disabled="page <= 1"
          @click="changerPage(page - 1)"
        >
          <font-awesome-icon icon="fa-solid fa-chevron-left" /> {{ t('commun.actions.precedent') }}
        </button>
        <span class="text-xs text-af-atone">{{ t('engagement.historique.pagination', { page, pages: totalPages, nb: formaterNombre(total) }, total) }}</span>
        <button
          type="button"
          class="text-sm text-af-atone transition hover:text-af-encre disabled:opacity-40"
          :disabled="page >= totalPages"
          @click="changerPage(page + 1)"
        >
          {{ t('commun.actions.suivant') }} <font-awesome-icon icon="fa-solid fa-chevron-right" />
        </button>
      </div>
    </div>
  </section>
</template>
