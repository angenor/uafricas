<script setup lang="ts">
import {
  useOpportuniteAfrique,
  type FichePaysAPI,
} from '~/composables/useOpportuniteAfrique'

/**
 * Afripulse : territoires africains, porté sur le gabarit de la refonte.
 *
 * Données inchangées : même endpoint, mêmes filtres serveur, même carte SVG.
 * Trois déplacements de présentation :
 *   - la bascule Grille / Carte monte dans la barre de contexte, où la
 *     maquette la pose (le composant `Bascule` avait été relevé sur cet écran) ;
 *   - les filtres et la légende passent dans le rail droit ;
 *   - la carte SVG et ses agrandissements d'îles sortent en composant, la page
 *     faisait 657 lignes dont la moitié de géométrie.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
// Nom de territoire affiché dans la langue courante (code ISO2 de la fiche).
const nomTerritoire = useNomTerritoire()

useHead({
  title: () => t('opportunite.liste.titre_page'),
  meta: [
    { name: 'description', content: () => t('opportunite.liste.meta_description') }],
})

/** Libellé traduit d'une région (valeur brute si inconnue). */
const libRegion = (region: string) => (cleRegion(region) ? t(cleRegion(region)) : region)

const { chargement, listerFiches, listerRegions } = useOpportuniteAfrique()

// Modale de présentation « C'est quoi Afripulse ? »
const presentationOuverte = ref(false)

const paysList = ref<FichePaysAPI[]>([])
// `?recherche=` : la fiche d'un territoire porte le même champ de recherche
// dans son rail (comme la maquette), et il renvoie ici. Sans cette lecture,
// arriver avec la requête dans l'URL afficherait la liste entière.
const route = useRoute()
const searchTerm = ref((route.query.recherche as string) || '')
const selectedRegion = ref('')
const regions = ref<string[]>([])
const totalPays = ref(0)
const viewMode = ref<'grille' | 'carte'>('carte')

// Territoire sélectionné sur la carte
const selectedMapPays = ref<FichePaysAPI | null>(null)
const ficheCarteRef = ref<HTMLElement | null>(null)

/**
 * `block: 'nearest'` ne fait défiler que le strict nécessaire : au-delà de
 * 1280 px la fiche est déjà dans le champ, l'appel ne bouge donc rien. En
 * dessous, où le rail s'empile sous la carte, il l'amène à l'écran.
 */
watch(selectedMapPays, async (pays) => {
  if (!pays) return
  await nextTick()
  ficheCarteRef.value?.scrollIntoView({ block: 'nearest', behavior: 'smooth' })
})

const chargerFiches = async () => {
  const result = await listerFiches({
    recherche: searchTerm.value || undefined,
    region: selectedRegion.value || undefined,
    par_page: 60,
  })

  if (result) {
    paysList.value = result.fiches
    totalPays.value = result.total
  }
}

let searchTimeout: ReturnType<typeof setTimeout> | null = null

watch(searchTerm, () => {
  if (searchTimeout) clearTimeout(searchTimeout)
  searchTimeout = setTimeout(chargerFiches, 500)
})

watch(selectedRegion, () => {
  chargerFiches()
})

const resetFilters = () => {
  searchTerm.value = ''
  selectedRegion.value = ''
}

const aucunFiltreActif = computed(() => !searchTerm.value && !selectedRegion.value)

const navigateToDetail = (id: string) => navigateTo(`/opportunite-afrique/${id}`)

/** Les régions réellement présentes dans la sélection courante : la légende ne
 *  doit décrire que des couleurs visibles sur la carte affichée. */
const regionsAffichees = computed(() => {
  const presentes = new Set(paysList.value.map(f => f.region))
  return Object.keys(COULEURS_REGION).filter(r => presentes.has(r))
})

onMounted(async () => {
  const regionsResult = await listerRegions()
  if (regionsResult) regions.value = regionsResult
  await chargerFiches()
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        titre="Afripulse"
        image="/images/africans/heros/hero-afripulse.jpg"
        :aide="t('opportunite.liste.aide')"
        @aide="presentationOuverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africarise', vers: '/codi-moi' }, { libelle: 'Afripulse' }]">
        <template #centre>
          <p class="text-base font-bold text-af-encre">
            {{ t('opportunite.liste.accroche') }}
          </p>
        </template>
        <template #action>
          <AfricansBascule
            v-model="viewMode"
            :libelle="t('opportunite.liste.mode_affichage')"
            :options="[
              { valeur: 'grille', libelle: t('opportunite.liste.grille'), icone: 'fa-solid fa-table-cells-large' },
              { valeur: 'carte', libelle: t('opportunite.liste.carte'), icone: 'fa-solid fa-earth-africa' }]"
          />
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <!-- Chargement : squelettes aux dimensions réelles des cartes. -->
      <div v-if="chargement" class="grid gap-5 sm:grid-cols-2">
        <div v-for="i in 4" :key="i" class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
          <div class="aspect-[16/10] w-full animate-pulse bg-af-bordure" />
          <div class="flex flex-col gap-3 p-4">
            <div class="h-4 w-2/3 animate-pulse rounded bg-af-bordure" />
            <div class="h-3 w-1/2 animate-pulse rounded bg-af-bordure" />
          </div>
        </div>
      </div>

      <template v-else-if="viewMode === 'grille'">
        <div v-if="paysList.length" class="grid gap-5 sm:grid-cols-2">
          <AfricansCarteTerritoire
            v-for="pays in paysList"
            :key="pays.id"
            :nom="nomTerritoire(pays.nom, pays.code)"
            :region="libRegion(pays.region)"
            :devise="pays.slogan || undefined"
            :capitale="pays.capitale || undefined"
            :population="pays.population || undefined"
            :drapeau-url="pays.drapeau_url"
            :image="pays.image_couverture"
            :contributions="pays.nombre_contributions"
            :vers="`/opportunite-afrique/${pays.id}`"
          />
        </div>

        <!-- Deux vides distincts : « rien ne correspond » n'est pas « rien
             n'existe », et la sortie proposée n'est pas la même. -->
        <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
          <font-awesome-icon icon="fa-solid fa-earth-africa" class="text-4xl text-af-atone-2" />
          <p class="mt-4 text-[16px]/[1.4] font-bold">
            {{ aucunFiltreActif ? t('opportunite.liste.aucun_territoire') : t('opportunite.liste.aucune_correspondance') }}
          </p>
          <AfricansBouton
            v-if="!aucunFiltreActif"
            class="mt-5"
            variante="secondaire"
            icone="fa-solid fa-rotate-right"
            @click="resetFilters"
          >
            {{ t('opportunite.liste.reinitialiser_filtres') }}
          </AfricansBouton>
        </div>
      </template>

      <OpportuniteAfriqueCarteAfrique
        v-else
        :fiches="paysList"
        :selection="selectedMapPays"
        @selectionner="selectedMapPays = $event"
      />
    </div>

    <!-- Zone `filtres` du gabarit, pas le rail : sous 1280 px le rail passe
         sous la grille, et les filtres arrivaient après les territoires filtrés. -->
    <template #filtres>
      <AfricansRecherche v-model="searchTerm" :placeholder="t('opportunite.liste.recherche_placeholder')" />

      <!-- La maquette montre aussi un filtre « Langues » : `listerFiches` n'a
           pas de paramètre correspondant, et le poser ici ne filtrerait rien.
           Il est omis plutôt que rendu inerte. -->
      <AfricansPanneau :titre="t('opportunite.liste.filtres')" icone="fa-solid fa-sliders" :action-libelle="t('commun.actions.reinitialiser')" en-ligne-sous-xl @action="resetFilters">
        <div class="flex flex-wrap items-center gap-3">
          <AfricansChamp v-model="selectedRegion" :libelle="t('opportunite.liste.regions')" type="select" libelle-discret class="max-xl:w-48 xl:w-full">
            <option value="">{{ t('opportunite.liste.toutes_regions') }}</option>
            <option v-for="region in regions" :key="region" :value="region">{{ libRegion(region) }}</option>
          </AfricansChamp>
          <!-- En barre compacte, l'en-tête du panneau et son action sont masqués. -->
          <button type="button" class="text-[12px]/[1.4] font-bold text-af-chocolat transition hover:opacity-70 xl:hidden" @click="resetFilters">
            {{ t('commun.actions.reinitialiser') }}
          </button>
        </div>
      </AfricansPanneau>
    </template>

    <template #rail>
      <!-- Territoire cliqué sur la carte. Il vivait SOUS la carte, laquelle
           occupe 70 % de la hauteur d'écran : la fiche naissait hors champ, et
           rien ne signalait que le clic avait produit quelque chose. Dans le
           rail elle est à hauteur de regard, et la carte reste visible.
           Le rail ne devient une vraie colonne latérale qu'à partir de 1280 px ;
           en dessous il s'empile, d'où le `scrollIntoView` ci-dessous. -->
      <div v-if="viewMode === 'carte'" ref="ficheCarteRef" class="scroll-mt-24">
        <AfricansPanneau :titre="t('opportunite.liste.territoire_selectionne')" icone="fa-solid fa-map-pin">
          <Transition name="af-glisser" mode="out-in">
            <div v-if="selectedMapPays" :key="selectedMapPays.id" class="flex flex-col gap-3">
              <AfricansCarteTerritoire
                :nom="nomTerritoire(selectedMapPays.nom, selectedMapPays.code)"
                :region="libRegion(selectedMapPays.region)"
                :devise="selectedMapPays.slogan || undefined"
                :capitale="selectedMapPays.capitale || undefined"
                :population="selectedMapPays.population || undefined"
                :drapeau-url="selectedMapPays.drapeau_url"
                :image="selectedMapPays.image_couverture"
                :contributions="selectedMapPays.nombre_contributions"
              />
              <AfricansBouton
                pleine-largeur
                icone="fa-solid fa-arrow-right"
                @click="navigateToDetail(selectedMapPays.id)"
              >
                {{ t('opportunite.liste.voir_fiche') }}
              </AfricansBouton>
            </div>

            <p v-else class="text-[14px]/[1.4] text-af-atone">
              {{ t('opportunite.liste.aide_carte') }}
            </p>
          </Transition>
        </AfricansPanneau>
      </div>

      <AfricansPanneau v-if="viewMode === 'carte'" :titre="t('opportunite.liste.legende')" icone="fa-solid fa-map-pin">
        <ul class="flex flex-col gap-2">
          <li v-for="region in regionsAffichees" :key="region" class="flex items-center gap-2 text-[12px]/[1.4]">
            <span class="size-3 shrink-0 rounded-full" :style="{ backgroundColor: COULEURS_REGION[region] }" />
            {{ libRegion(region) }}
          </li>
          <li class="flex items-center gap-2 text-[12px]/[1.4]">
            <span class="size-3 shrink-0 rounded-full" :style="{ backgroundColor: COULEUR_SELECTION }" />
            {{ t('opportunite.liste.selectionne') }}
          </li>
          <li class="flex items-center gap-2 text-[12px]/[1.4]">
            <span class="size-3 shrink-0 rounded-full" :style="{ backgroundColor: COULEUR_SANS_FICHE }" />
            {{ t('opportunite.liste.fiche_non_disponible') }}
          </li>
        </ul>
      </AfricansPanneau>

      <AfricansPanneau :titre="t('opportunite.liste.statistiques')" icone="fa-solid fa-chart-line">
        <dl class="flex flex-col">
          <div class="flex items-baseline justify-between gap-4 pb-3">
            <dt class="text-[14px]/[1.4] font-bold">{{ t('opportunite.liste.stat_territoires') }}</dt>
            <dd class="text-[14px]/[1.4] font-bold text-af-chocolat">{{ totalPays }}</dd>
          </div>
          <div class="flex items-baseline justify-between gap-4 border-t border-af-bordure py-3">
            <dt class="text-[14px]/[1.4] font-bold">{{ t('opportunite.liste.stat_contributions') }}</dt>
            <dd class="text-[14px]/[1.4] font-bold text-af-chocolat">
              {{ paysList.reduce((n, p) => n + (Number(p.nombre_contributions) || 0), 0) }}
            </dd>
          </div>
        </dl>
      </AfricansPanneau>

      <!-- Point d'entrée des activités ludiques du module (feature 013). -->
      <JeuPanneauActivites module="afripulse" />
    </template>

    <OpportuniteAfriqueDecouverteModale v-model="presentationOuverte" />
  </NuxtLayout>
</template>

<style scoped>
.af-glisser-enter-active {
  transition: all 0.3s ease-out;
}
.af-glisser-leave-active {
  transition: all 0.2s ease-in;
}
.af-glisser-enter-from,
.af-glisser-leave-to {
  opacity: 0;
  transform: translateX(24px);
}
</style>
