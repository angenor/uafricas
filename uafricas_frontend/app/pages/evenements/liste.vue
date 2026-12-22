<script setup lang="ts">
import World from '@svg-maps/world'
import { nomTerritoireLocalise } from '~/utils/carteAfrique'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { THEME_AUTRE } from '~/utils/themesAfricalive'
import {
  useEvenements,
  ANNEES,
  TYPES_EVENEMENT,
  PAYS_AFRICAINS,
  type EvenementAPI,
  type EvenementFiltres,
} from '~/composables/useEvenements'

/**
 * Africalive : porté sur le gabarit de la refonte.
 *
 * Les deux modes (grille et carte) et tous les filtres sont conservés, ainsi
 * que la règle qui les lie : la carte d'Afrique n'a de sens qu'en zone
 * « Afrique », et quitter cette zone rebascule en grille.
 *
 * Les filtres passent dans le rail, écrits sur les jetons communs : la barre
 * `EvenementFilters` était horizontale, bordée de `custom-chocolat`, et portait
 * un second bouton « Proposer un événement » que le fil d'Ariane porte déjà.
 *
 * Trois tables recopiées disparaissent au profit de `utils/carteAfrique.ts`,
 * qui les portait déjà pour Retrouv'Amis et Afripulse : `NOMS_PAYS_FR`,
 * `PETITES_ILES` et `AFRICA_VIEWBOX`. Trois copies d'une même liste de 54
 * territoires divergent au premier ajout.
 */
definePageMeta({ layout: false })

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom fr.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()
const paysAfricainsTries = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

useHead({
  title: () => t('evenements.liste.titre_page'),
  meta: [
    {
      name: 'description',
      content: () => t('evenements.liste.meta_description'),
    }],
})

const { listerEvenements, creerEvenement, chargement, erreur } = useEvenements()

// ─── État ─────────────────────────────────────────────────────────────────

const showModal = ref(false)
const decouverteOuverte = ref(false)
const viewMode = ref<'grille' | 'carte'>('grille')
const anneeSelected = ref(new Date().getFullYear().toString())
const filtreType = ref('')
const route = useRoute()
const { themes, estTheme } = useThemesAfricalive()
/** `?theme=` : thème choisi sur la page des thèmes, qui ouvre aussi le formulaire (`?proposer=1`). */
const themeAdresse = estTheme(route.query.theme as string) ? String(route.query.theme) : ''
const filtreTheme = ref(route.query.proposer ? '' : themeAdresse)
const filtrePays = ref('')
// 'tout' = aucun filtre de zone (valeur par défaut, non transmise à l'API).
const filtreZone = ref<'afrique' | 'hors_afrique' | 'tout'>('tout')
const evenements = ref<EvenementAPI[]>([])

/** Zones proposées. « Tout » d'abord : c'est le choix le plus large. */
const ZONES = [
  { valeur: 'tout' as const, libelle: 'evenements.zones.mondial' },
  { valeur: 'afrique' as const, libelle: 'evenements.zones.afrique' },
  { valeur: 'hors_afrique' as const, libelle: 'evenements.zones.hors_afrique' }]

const chargerEvenements = async () => {
  const filtres: EvenementFiltres = {
    annee: parseInt(anneeSelected.value),
    theme: filtreTheme.value || undefined,
    format: filtreType.value || undefined,
    pays: filtrePays.value || undefined,
    zone: filtreZone.value,
    par_page: 50,
  }
  const data = await listerEvenements(filtres)
  evenements.value = data?.evenements ?? []
}

// Changer de zone : la carte d'Afrique n'a de sens que pour la zone
// « Afrique », on force donc la grille dès qu'on la quitte (sinon la carte
// resterait affichée alors que son sélecteur a disparu). Le territoire n'est
// réinitialisé qu'en « Hors Afrique », la liste proposée étant exclusivement
// africaine ; en « Tout » le territoire choisi reste valide.
watch(filtreZone, (zone) => {
  if (zone !== 'afrique') viewMode.value = 'grille'
  if (zone === 'hors_afrique') filtrePays.value = ''
})

watch([anneeSelected, filtreTheme, filtreType, filtrePays, filtreZone], chargerEvenements)

onMounted(async () => {
  if (route.query.proposer) showModal.value = true
  await chargerEvenements()
  if (viewMode.value === 'carte') {
    await nextTick()
    calculerTransformsIles()
  }
})

const handleSubmit = async (data: any) => {
  const result = await creerEvenement(
    {
      titre: data.titre,
      description: data.description,
      type: data.type,
      thematique: data.thematique,
      pays: data.pays,
      ville: data.ville,
      date_heure_debut: data.date_heure_debut,
      date_heure_fin: data.date_heure_fin,
      adresse: data.adresse,
      lien_en_ligne: data.lien_en_ligne,
      suivi: data.suivi,
      nombre_places: data.nombre_places,
      type_organisateur: data.type_organisateur,
      contact_nom: data.contact_nom,
      contact_email: data.contact_email,
      contact_telephone: data.contact_telephone,
      contact_site_web: data.contact_site_web,
    },
    data.couverture_file,
  )
  if (result) {
    showModal.value = false
    await chargerEvenements()
  }
}

// ─── Mode carte ───────────────────────────────────────────────────────────

const PAYS_AFRICAINS_SET = new Set<string>(PAYS_AFRICAINS_ISO2)

/** Index nom-français-normalisé → code ISO2. */
const isoParNom: Record<string, string> = Object.fromEntries(
  Object.entries(NOMS_PAYS_FR).map(([iso, nom]) => [normaliserNomPays(nom), iso]))

const africaLocations = computed(() =>
  World.locations.filter(loc => PAYS_AFRICAINS_SET.has(loc.id.toLowerCase())))

/** Événements regroupés par code ISO2. */
const evenementsParPays = computed<Record<string, EvenementAPI[]>>(() => {
  const groupes: Record<string, EvenementAPI[]> = {}
  for (const e of evenements.value) {
    if (!e.pays) continue
    const iso = isoParNom[normaliserNomPays(e.pays)]
    if (!iso) continue
    ;(groupes[iso] ||= []).push(e)
  }
  return groupes
})

/** Épaisseur de trait : réduite pour les petites îles agrandies. */
const strokeWidth = (id: string): number => {
  const facteur = PETITES_ILES[id]
  return facteur ? 0.5 / facteur : 0.5
}

const svgRef = ref<SVGSVGElement | null>(null)
const mapTransforms = ref<Record<string, string>>({})

/** Scale centré sur le centroïde de chaque petite île. */
const calculerTransformsIles = () => {
  const svg = svgRef.value
  if (!svg) return
  const transforms: Record<string, string> = {}
  for (const [id, facteur] of Object.entries(PETITES_ILES)) {
    const path = svg.querySelector<SVGPathElement>(`path[data-id="${id}"]`)
    if (!path) continue
    const bbox = path.getBBox()
    const cx = bbox.x + bbox.width / 2
    const cy = bbox.y + bbox.height / 2
    transforms[id] = `translate(${cx} ${cy}) scale(${facteur}) translate(${-cx} ${-cy})`
  }
  mapTransforms.value = transforms
}

watch([viewMode, africaLocations], async () => {
  if (viewMode.value === 'carte') {
    await nextTick()
    calculerTransformsIles()
  }
})

const hoveredCountry = ref<{ id: string, name: string } | null>(null)
const mousePos = ref({ x: 0, y: 0 })
const selectedPays = ref<string | null>(null)

const evenementsPaysSelectionne = computed(() =>
  selectedPays.value ? (evenementsParPays.value[selectedPays.value] || []) : [])

/** Trois états seulement : sélectionné, porteur d'événements, vide. */
const getMapColor = (id: string): string => {
  const survole = hoveredCountry.value?.id === id
  const aEvenements = Boolean(evenementsParPays.value[id]?.length)

  if (aEvenements) {
    if (selectedPays.value === id) return '#FFD700'
    return survole ? '#1d761d' : '#228B22'
  }
  return survole ? '#bdbdbd' : '#e5e7eb'
}

const handleMapMouseMove = (event: MouseEvent) => {
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
  mousePos.value = { x: event.clientX - rect.left, y: event.clientY - rect.top }
}

const handleMapClick = (location: { id: string }) => {
  if (evenementsParPays.value[location.id]?.length) selectedPays.value = location.id
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        titre="Africalive"
        :sous-titre="t('evenements.liste.sous_titre')"
        image="/images/even1.png"
        :aide="t('evenements.forum.aide')"
        @aide="decouverteOuverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africalive', vers: '/evenements' }, { libelle: t('evenements.forums.fil_evenements') }]"
      >
        <template #action>
          <AfricansBouton icone="fa-solid fa-calendar-plus" @click="showModal = true">
            {{ t('evenements.filtres.proposer') }}
          </AfricansBouton>
        </template>
        <template #centre><AfricaliveVolets /></template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <!-- Bascule grille / carte : la carte ne concerne que la zone Afrique. -->
      <div v-if="filtreZone === 'afrique'" class="flex gap-2">
        <button
          v-for="mode in [
            { valeur: 'grille' as const, libelle: 'evenements.liste.grille', icone: 'fa-solid fa-table-cells-large' },
            { valeur: 'carte' as const, libelle: 'evenements.liste.carte', icone: 'fa-solid fa-earth-africa' }]"
          :key="mode.valeur"
          type="button"
          class="flex items-center gap-2 rounded-full px-4 py-2 text-[14px]/[1.4] font-bold transition"
          :class="viewMode === mode.valeur ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
          :aria-pressed="viewMode === mode.valeur"
          @click="viewMode = mode.valeur"
        >
          <font-awesome-icon :icon="mode.icone" />
          {{ t(mode.libelle) }}
        </button>
      </div>

      <div v-if="chargement" class="grid gap-5 sm:grid-cols-2">
        <div v-for="n in 4" :key="n" class="h-64 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="erreur" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="text-4xl text-af-live" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('evenements.liste.erreur_chargement') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ erreur }}</p>
        <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-left" @click="chargerEvenements">
          {{ t('commun.actions.reessayer') }}
        </AfricansBouton>
      </div>

      <!-- Grille -->
      <div v-else-if="viewMode === 'grille' && evenements.length" class="grid gap-5 sm:grid-cols-2">
        <EvenementsEvenementCard
          v-for="evenement in evenements"
          :key="evenement.id"
          :evenement="evenement"
        />
      </div>

      <div v-else-if="viewMode === 'grille'" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-calendar-xmark" class="text-4xl text-af-atone-2" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('evenements.liste.aucun') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">
          {{ t('evenements.liste.aucun_aide') }}
        </p>
        <AfricansBouton class="mt-6" icone="fa-solid fa-calendar-plus" @click="showModal = true">
          {{ t('evenements.filtres.proposer') }}
        </AfricansBouton>
      </div>

      <!-- Carte -->
      <div v-else class="flex flex-col gap-5">
        <div class="rounded-lg border border-af-bordure bg-af-surface p-2">
          <div class="relative" @mousemove="handleMapMouseMove">
            <svg
              ref="svgRef"
              :viewBox="AFRICA_VIEWBOX"
              class="mx-auto block h-auto max-h-[70svh] w-full"
              xmlns="http://www.w3.org/2000/svg"
            >
              <path
                v-for="location in africaLocations"
                :key="location.id"
                :data-id="location.id"
                :d="location.path"
                :fill="getMapColor(location.id)"
                stroke="#fff"
                :stroke-width="strokeWidth(location.id)"
                class="transition-[fill,opacity] duration-200 hover:opacity-85"
                :class="evenementsParPays[location.id]?.length && 'cursor-pointer'"
                :transform="mapTransforms[location.id]"
                @mouseenter="hoveredCountry = location"
                @mouseleave="hoveredCountry = null"
                @click="handleMapClick(location)"
              />
              <!-- Limite Maroc / Sahara occidental en pointillé, comme sur la carte de l'ONU. -->
              <CommonFrontiereSaharaOccidental :remplissage="getMapColor" />
            </svg>

            <div
              v-if="hoveredCountry"
              class="pointer-events-none absolute z-50 -translate-y-1/2 rounded-lg bg-black/85 px-3 py-2 text-[12px]/[1.4] whitespace-nowrap text-white"
              :style="{ left: `${mousePos.x + 15}px`, top: `${mousePos.y - 10}px` }"
            >
              <span class="font-bold">{{ nomTerritoireLocalise(hoveredCountry.id, localeTerritoires, NOMS_PAYS_FR[hoveredCountry.id] || hoveredCountry.name) }}</span>
              <span v-if="evenementsParPays[hoveredCountry.id]?.length" class="block opacity-70">
                {{ t('evenements.liste.nb_evenements', evenementsParPays[hoveredCountry.id]!.length) }}
              </span>
            </div>
          </div>

          <!-- Légende : les trois états que la carte peut réellement peindre. -->
          <ul class="flex flex-wrap gap-4 px-3 pt-2 pb-3">
            <li
              v-for="etat in [
                { couleur: '#228B22', libelle: 'evenements.liste.legende.disponibles' },
                { couleur: '#FFD700', libelle: 'evenements.liste.legende.selectionne' },
                { couleur: '#e5e7eb', libelle: 'evenements.liste.legende.aucun' }]"
              :key="etat.libelle"
              class="flex items-center gap-2 text-[12px]/[1.4] text-af-corps"
            >
              <span class="size-3 shrink-0 rounded-full" :style="{ backgroundColor: etat.couleur }" />
              {{ t(etat.libelle) }}
            </li>
          </ul>
        </div>

        <!-- Événements du territoire sélectionné -->
        <div v-if="selectedPays" class="flex flex-col gap-4">
          <div class="flex items-center justify-between gap-4">
            <h2 class="text-[20px]/[1.4] font-bold text-af-chocolat">
              {{ nomTerritoireLocalise(selectedPays, localeTerritoires, NOMS_PAYS_FR[selectedPays] || selectedPays) }}
              <span class="text-[14px]/[1.4] font-normal text-af-atone">
                {{ t('evenements.liste.nb_evenements', evenementsPaysSelectionne.length) }}
              </span>
            </h2>
            <button
              type="button"
              class="grid size-8 place-items-center rounded-full text-af-corps transition hover:bg-af-fond"
              :aria-label="t('commun.actions.fermer')"
              @click="selectedPays = null"
            >
              <font-awesome-icon icon="fa-solid fa-xmark" />
            </button>
          </div>

          <div class="grid gap-5 sm:grid-cols-2">
            <EvenementsEvenementCard
              v-for="evenement in evenementsPaysSelectionne"
              :key="evenement.id"
              :evenement="evenement"
            />
          </div>
        </div>

        <p v-else class="rounded-lg border border-af-bordure bg-af-surface p-6 text-center text-[14px]/[1.4] text-af-corps">
          <font-awesome-icon icon="fa-solid fa-hand-pointer" class="me-2 text-af-atone-2" />
          {{ t('evenements.liste.cliquez_territoire') }}
        </p>
      </div>
    </div>

    <template #rail>
      <!-- Concours rattachés à ce module (feature 014) -->
      <JeuPanneauConcours rattachement="africalive" />
      <AfricansPanneau :titre="t('evenements.liste.filtres')" icone="fa-solid fa-sliders">
        <div class="flex flex-col gap-5">
          <div class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('evenements.liste.annee') }}</p>
            <div class="flex flex-wrap gap-2">
              <button
                v-for="annee in ANNEES"
                :key="annee"
                type="button"
                class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-bold transition"
                :class="anneeSelected === annee ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
                :aria-pressed="anneeSelected === annee"
                @click="anneeSelected = annee"
              >
                {{ annee }}
              </button>
            </div>
          </div>

          <label class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('themes.choix.libelle') }}</span>
            <select
              v-model="filtreTheme"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">{{ t('themes.choix.tous') }}</option>
              <option v-for="theme in themes" :key="theme.id" :value="theme.id">{{ theme.nom }}</option>
              <option :value="THEME_AUTRE">{{ t('themes.choix.autre') }}</option>
            </select>
          </label>

          <label class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('evenements.detail.format') }}</span>
            <select
              v-model="filtreType"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option v-for="type in TYPES_EVENEMENT" :key="type.value" :value="type.value">
                {{ t(type.cle) }}
              </option>
            </select>
          </label>

          <div class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('evenements.liste.zone') }}</p>
            <div class="flex flex-wrap gap-2">
              <button
                v-for="zone in ZONES"
                :key="zone.valeur"
                type="button"
                class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-bold transition"
                :class="filtreZone === zone.valeur ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
                :aria-pressed="filtreZone === zone.valeur"
                @click="filtreZone = zone.valeur"
              >
                {{ t(zone.libelle) }}
              </button>
            </div>
          </div>

          <!-- La liste des territoires est exclusivement africaine : elle n'a
               rien à proposer en « Hors Afrique ». En « Tout » elle reste
               offerte, non filtrante par elle-même. -->
          <label v-if="filtreZone !== 'hors_afrique'" class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('commun.general.territoire') }}</span>
            <select
              v-model="filtrePays"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">{{ t('evenements.filtres.tous_territoires') }}</option>
              <option v-for="pays in paysAfricainsTries" :key="pays" :value="pays">{{ nomTerritoire(pays) }}</option>
            </select>
          </label>
        </div>
      </AfricansPanneau>
    </template>

    <EvenementsEvenementModal :show="showModal" :theme-initial="themeAdresse" @close="showModal = false" @submit="handleSubmit" />

    <EvenementsDecouverteModale v-model="decouverteOuverte" />
  </NuxtLayout>
</template>
