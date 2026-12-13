<script setup lang="ts">
import {
  useMarcheAfricain,
  CATEGORIES,
  TYPES_ECHANGE,
  mapperTypesVersDb,
  type AnnonceAPI,
  type AnnonceDetailAPI,
  type AnnonceFiltres,
  type FiltresAnnonce,
  type Categorie,
  type TypeEchange,
} from '~/composables/useMarcheAfricain'
import { useUserStore } from '~/stores/user'
import { useZlecaf, type PaysCarteAPI } from '~/composables/useZlecaf'

/**
 * AfroZMarket, volet annonces (`/marche-africain/annonces`) : porté sur le
 * gabarit de la refonte. L'entrée du module est la carte des filières.
 *
 * Filtres pays et ville (un marché panafricain sans filtre de lieu) ; le pays
 * et la recherche se lisent dans l'URL (`?pays=sn`, `?recherche=`), d'où
 * arrivent la page d'un pays et la recherche du bandeau.
 *
 * Filtres, tri, recherche débattue et pagination serveur sont inchangés. Les
 * critères (type d'échange, fourchette de prix) passent dans le rail : ils
 * étaient dupliqués entre une colonne desktop et un tiroir mobile avec voile,
 * que le gabarit rend inutile en empilant le rail sous 64rem.
 *
 * Les catégories étaient offertes DEUX FOIS sur la même page : en pastilles
 * sous la recherche, et par `MarcheCategoryButtons` plus bas. Une seule série
 * subsiste.
 */
definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => t('marche.index.titre_page'),
  meta: [
    {
      name: 'description',
      content: () => t('marche.index.meta_description'),
    }],
})

const ITEMS_PER_PAGE = 12

const { chargement, erreur, listerAnnonces } = useMarcheAfricain()
const { carte } = useZlecaf()
const route = useRoute()
const lireQuery = (cle: string) => (typeof route.query[cle] === 'string' ? (route.query[cle] as string) : '')

/** Les pays d'Afrique, pour le filtre (ceux de la carte d'AfroZMarket). */
const paysCarte = ref<PaysCarteAPI[]>([])
const nomTerritoire = useNomTerritoire()
// Trié sur le nom AFFICHÉ, qui suit la langue de l'interface.
const paysListe = computed(() =>
  paysCarte.value
    .map(p => ({ ...p, affiche: nomTerritoire(p.code_iso2) }))
    .sort((a, b) => a.affiche.localeCompare(b.affiche)))
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()

// ─── État ─────────────────────────────────────────────────────────────────

const annonces = ref<AnnonceAPI[]>([])
const totalAnnonces = ref(0)
const totalPages = ref(1)
const currentPage = ref(1)
const showPublishModal = ref(false)
const decouverteOuverte = ref(false)

const filtres = ref<FiltresAnnonce>({
  categorie: 'Tout',
  typesEchange: [],
  prixMin: null,
  prixMax: null,
  recherche: lireQuery('recherche'),
  tri: 'recent',
})
const pays = ref(lireQuery('pays').toLowerCase())
const ville = ref('')

// `libelle` = clé i18n, traduite à l'affichage
const TRIS = [
  { valeur: 'recent' as const, libelle: 'marche.index.tri_recentes' },
  { valeur: 'price-asc' as const, libelle: 'marche.filtres.tri_prix_asc' },
  { valeur: 'price-desc' as const, libelle: 'marche.filtres.tri_prix_desc' }]

let rechercheTimer: ReturnType<typeof setTimeout> | null = null

// ─── Chargement ───────────────────────────────────────────────────────────

const buildApiFiltres = (): AnnonceFiltres => {
  const f: AnnonceFiltres = {
    page: currentPage.value,
    par_page: ITEMS_PER_PAGE,
    tri: filtres.value.tri,
  }
  if (filtres.value.recherche.trim()) f.recherche = filtres.value.recherche.trim()
  if (filtres.value.categorie !== 'Tout') f.categorie = filtres.value.categorie
  if (filtres.value.typesEchange.length > 0) {
    f.type_operation = mapperTypesVersDb(filtres.value.typesEchange)
  }
  if (filtres.value.prixMin != null) f.prix_min = filtres.value.prixMin
  if (filtres.value.prixMax != null) f.prix_max = filtres.value.prixMax
  if (pays.value) f.pays = pays.value
  if (ville.value.trim()) f.ville = ville.value.trim()
  return f
}

const chargerAnnonces = async () => {
  const resultat = await listerAnnonces(buildApiFiltres())
  if (resultat) {
    annonces.value = resultat.annonces
    totalAnnonces.value = resultat.total
    totalPages.value = resultat.total_pages
  }
}

// Tous les filtres sauf la recherche, qui a son propre délai.
watch(
  () => ({
    categorie: filtres.value.categorie,
    typesEchange: [...filtres.value.typesEchange],
    prixMin: filtres.value.prixMin,
    prixMax: filtres.value.prixMax,
    tri: filtres.value.tri,
  }),
  () => {
    currentPage.value = 1
    chargerAnnonces()
  },
  { deep: true },
)

// Le pays se garde dans l'URL : la page d'un pays mène à ses annonces.
watch(pays, (valeur) => {
  navigateTo({ query: { ...route.query, pays: valeur || undefined } }, { replace: true })
  currentPage.value = 1
  chargerAnnonces()
})

// La recherche du bandeau peut arriver alors qu'on est déjà sur cette page.
watch(() => route.query.recherche, (valeur) => {
  if (typeof valeur === 'string' && valeur !== filtres.value.recherche) filtres.value.recherche = valeur
})

watch(() => [filtres.value.recherche, ville.value], () => {
  if (rechercheTimer) clearTimeout(rechercheTimer)
  rechercheTimer = setTimeout(() => {
    currentPage.value = 1
    chargerAnnonces()
  }, 300)
})

onMounted(async () => {
  chargerAnnonces()
  paysCarte.value = (await carte()) ?? []
})

// ─── Pagination ───────────────────────────────────────────────────────────

const visiblePages = computed(() => {
  const pages: (number | string)[] = []
  const total = totalPages.value
  const current = currentPage.value

  if (total <= 7) {
    for (let i = 1; i <= total; i++) pages.push(i)
  }
  else {
    pages.push(1)
    if (current > 3) pages.push('…')
    const debut = Math.max(2, current - 1)
    const fin = Math.min(total - 1, current + 1)
    for (let i = debut; i <= fin; i++) pages.push(i)
    if (current < total - 2) pages.push('…')
    pages.push(total)
  }

  return pages
})

const goToPage = (page: number) => {
  if (page < 1 || page > totalPages.value) return
  currentPage.value = page
  chargerAnnonces()
  window.scrollTo({ top: 0, behavior: 'smooth' })
}

// ─── Actions ──────────────────────────────────────────────────────────────

const nombreFiltresActifs = computed(() => {
  let n = 0
  if (filtres.value.categorie !== 'Tout') n++
  if (filtres.value.typesEchange.length > 0) n++
  if (filtres.value.prixMin !== null) n++
  if (filtres.value.prixMax !== null) n++
  if (filtres.value.recherche.trim() !== '') n++
  if (pays.value) n++
  if (ville.value.trim() !== '') n++
  return n
})

const basculerType = (type: TypeEchange) => {
  const liste = filtres.value.typesEchange
  filtres.value.typesEchange = liste.includes(type)
    ? liste.filter(t => t !== type)
    : [...liste, type]
}

const resetFilters = () => {
  filtres.value = {
    categorie: 'Tout',
    typesEchange: [],
    prixMin: null,
    prixMax: null,
    recherche: '',
    tri: 'recent',
  }
  pays.value = ''
  ville.value = ''
  currentPage.value = 1
}

const handlePublish = () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  showPublishModal.value = true
}

const onPublicationReussie = async (detail: AnnonceDetailAPI) => {
  showPublishModal.value = false
  await chargerAnnonces()
  navigateTo(`/marche-africain/${detail.id}`)
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <MarcheBandeau @aide="decouverteOuverte = true" />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'AfroZMarket', vers: '/marche-africain' }, { libelle: t('marche.bandeau.annonces_titre') }]">
        <template #centre><MarcheVolets /></template>
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="handlePublish">
            {{ t('marche.hero.publier') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <label class="relative block">
        <span class="sr-only">{{ t('marche.index.rechercher') }}</span>
        <font-awesome-icon
          icon="fa-solid fa-magnifying-glass"
          class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-af-atone-2"
        />
        <input
          v-model="filtres.recherche"
          type="search"
          :placeholder="t('marche.index.recherche_placeholder')"
          class="h-11 w-full rounded-lg border border-af-bordure bg-af-surface pe-4 ps-11 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
        />
      </label>

      <!-- Le lieu d'abord : un marché panafricain se parcourt par pays. -->
      <div class="grid gap-3 sm:grid-cols-2">
        <label class="flex flex-col gap-1.5">
          <span class="text-[14px]/[1.4] font-semibold text-af-encre">{{ t('marche.bandeau.filtre_pays') }}</span>
          <select
            v-model="pays"
            class="h-11 rounded border border-af-bordure bg-af-surface px-3 text-[16px]/[1.4] text-af-encre focus:outline-2 focus:outline-af-chocolat"
          >
            <option value="">{{ t('marche.bandeau.tous_pays') }}</option>
            <option v-for="p in paysListe" :key="p.id" :value="p.code_iso2.toLowerCase()">{{ p.affiche }}</option>
          </select>
        </label>
        <label class="flex flex-col gap-1.5">
          <span class="text-[14px]/[1.4] font-semibold text-af-encre">{{ t('marche.bandeau.filtre_ville') }}</span>
          <input
            v-model="ville"
            type="search"
            :placeholder="t('marche.bandeau.ville_placeholder')"
            class="h-11 rounded border border-af-bordure bg-af-surface px-3 text-[16px]/[1.4] text-af-encre placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
          />
        </label>
      </div>

      <!-- Catégories : une seule série, ici. -->
      <div class="flex flex-wrap gap-2">
        <button
          v-for="cat in CATEGORIES"
          :key="cat.key"
          type="button"
          class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-bold transition"
          :class="filtres.categorie === cat.key ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
          :aria-pressed="filtres.categorie === cat.key"
          @click="filtres.categorie = cat.key as Categorie | 'Tout'"
        >
          {{ t(cat.label) }}
        </button>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-[14px]/[1.4] text-af-atone">
          <span class="font-bold text-af-encre">{{ totalAnnonces }}</span>
          {{ t('marche.index.annonces_mot', totalAnnonces) }}
          <span v-if="nombreFiltresActifs > 0">
            ({{ t('marche.index.filtres_actifs', nombreFiltresActifs) }})
          </span>
        </p>
        <label class="flex items-center gap-2">
          <span class="text-[14px]/[1.4] text-af-corps">{{ t('marche.filtres.trier_par') }}</span>
          <select
            v-model="filtres.tri"
            class="h-10 rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
          >
            <option v-for="tri in TRIS" :key="tri.valeur" :value="tri.valeur">{{ t(tri.libelle) }}</option>
          </select>
        </label>
      </div>

      <div v-if="chargement" class="grid gap-5 sm:grid-cols-2">
        <div v-for="n in 4" :key="n" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="erreur" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="text-4xl text-af-live" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('marche.index.erreur_chargement') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ erreur }}</p>
        <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-left" @click="chargerAnnonces">
          {{ t('commun.actions.reessayer') }}
        </AfricansBouton>
      </div>

      <template v-else-if="annonces.length">
        <div class="grid gap-5 sm:grid-cols-2">
          <MarcheAnnonceCard v-for="annonce in annonces" :key="annonce.id" :annonce="annonce" />
        </div>

        <nav v-if="totalPages > 1" class="flex flex-wrap items-center justify-center gap-2">
          <button
            type="button"
            :disabled="currentPage === 1"
            class="grid size-10 place-items-center rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat disabled:opacity-40"
            :aria-label="t('marche.index.page_precedente')"
            @click="goToPage(currentPage - 1)"
          >
            <font-awesome-icon icon="fa-solid fa-chevron-left" />
          </button>

          <template v-for="(page, i) in visiblePages" :key="`${page}-${i}`">
            <span v-if="typeof page === 'string'" class="px-1 text-af-atone">{{ page }}</span>
            <button
              v-else
              type="button"
              class="size-10 rounded-lg text-[14px]/[1.4] font-bold transition"
              :class="page === currentPage ? 'bg-af-chocolat text-white' : 'border border-af-bordure bg-af-surface hover:border-af-chocolat'"
              :aria-current="page === currentPage ? 'page' : undefined"
              @click="goToPage(page)"
            >
              {{ page }}
            </button>
          </template>

          <button
            type="button"
            :disabled="currentPage === totalPages"
            class="grid size-10 place-items-center rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat disabled:opacity-40"
            :aria-label="t('marche.index.page_suivante')"
            @click="goToPage(currentPage + 1)"
          >
            <font-awesome-icon icon="fa-solid fa-chevron-right" />
          </button>
        </nav>
      </template>

      <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-store" class="text-4xl text-af-atone-2" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('marche.index.vide_titre') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">
          {{ t('marche.index.vide_texte') }}
        </p>
        <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-left" @click="resetFilters">
          {{ t('marche.filtres.reinitialiser') }}
        </AfricansBouton>
      </div>
    </div>

    <template #rail>
      <!-- Concours rattachés à ce module (feature 014) -->
      <JeuPanneauConcours rattachement="afromarket" />
      <AfricansPanneau :titre="t('marche.filtres.titre')" icone="fa-solid fa-sliders" :action-libelle="t('commun.actions.reinitialiser')" @action="resetFilters">
        <div class="flex flex-col gap-5">
          <div class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('marche.filtres.type_echange') }}</p>
            <label
              v-for="type in TYPES_ECHANGE"
              :key="type.value"
              class="flex cursor-pointer items-center gap-3 text-[14px]/[1.4] text-af-corps"
            >
              <input
                type="checkbox"
                class="size-4 accent-af-chocolat"
                :checked="filtres.typesEchange.includes(type.value)"
                @change="basculerType(type.value)"
              />
              {{ t(type.label) }}
            </label>
          </div>

          <div class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('marche.index.fourchette_prix') }}</p>
            <div class="flex items-center gap-2">
              <input
                v-model.number="filtres.prixMin"
                type="number"
                min="0"
                :placeholder="t('marche.filtres.min')"
                class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
              />
              <span class="text-af-atone">–</span>
              <input
                v-model.number="filtres.prixMax"
                type="number"
                min="0"
                :placeholder="t('marche.filtres.max')"
                class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
              />
            </div>
          </div>
        </div>
      </AfricansPanneau>

      <AfricansPanneau v-if="userStore.isAuthenticated" :titre="t('marche.index.mon_espace')" icone="fa-solid fa-store">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-list" vers="/marche-africain/mes-annonces">
            {{ t('marche.mes_annonces.titre') }}
          </AfricansBouton>
          <AfricansBouton variante="secondaire" icone="fa-solid fa-heart" vers="/marche-africain/favoris">
            {{ t('marche.favoris.titre') }}
          </AfricansBouton>
        </div>
      </AfricansPanneau>
    </template>

    <!-- Publication d'une annonce -->
    <AfricansModale
      v-model="showPublishModal"
      :titre="t('marche.hero.publier')"
      :sous-titre="t('marche.modale_sous_titre')"
      icone="fa-solid fa-plus"
      taille="large"
    >
      <MarcheAnnonceForm @success="onPublicationReussie" @cancel="showPublishModal = false" />
    </AfricansModale>

    <MarcheDecouverteModale v-model="decouverteOuverte" />
  </NuxtLayout>
</template>
