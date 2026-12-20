<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        titre="Africans International"
        :sous-titre="t('africantives.liste.sous_titre')"
        :aide="t('africantives.liste.aide')"
        @aide="presentationOuverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africanphonie', vers: '/initiatives' }, { libelle: 'Africans International' }]">
        <template #centre>
          <p class="text-base font-bold text-af-encre">
            {{ t('africantives.liste.total', totalAfricantives) }}
          </p>
        </template>
        <template #action>
          <!-- Deux entrées pour le même formulaire : publier, c'est promouvoir. -->
          <div class="flex flex-wrap gap-3">
            <AfricansBouton icone="fa-solid fa-plus" @click="handlePublish">
              {{ t('africantives.liste.publier') }}
            </AfricansBouton>
            <AfricansBouton variante="secondaire" icone="fa-solid fa-bullhorn" @click="handlePublish">
              {{ t('africantives.liste.promouvoir') }}
            </AfricansBouton>
          </div>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <!-- Accès à Africalive, qui partage ses thèmes avec cette page. -->
      <section class="flex flex-wrap items-center gap-x-6 gap-y-4 rounded-lg border border-af-bordure bg-af-surface p-5">
        <div class="min-w-0 flex-[1_1_16rem]">
          <h2 class="text-[20px]/[1.3]">Africalive</h2>
          <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('themes.acces.texte') }}</p>
          <NuxtLink to="/evenements/themes" class="mt-1.5 inline-block text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline">
            {{ t('themes.page.voir_tous') }}
          </NuxtLink>
        </div>
        <AfricansBouton variante="secondaire" icone="fa-solid fa-calendar-days" vers="/evenements/liste">
          {{ t('themes.acces.ouvrir') }}
        </AfricansBouton>
      </section>

      <!-- Recherche libre : validée à l'entrée, mais aussi débattue à la frappe
           (300 ms) par le watch : le bouton reste pour qui n'attend pas. -->
      <form class="flex flex-wrap gap-3" @submit.prevent="handleSearch">
        <label class="relative min-w-0 flex-1">
          <span class="sr-only">{{ t('africantives.liste.recherche_libelle') }}</span>
          <font-awesome-icon
            icon="fa-solid fa-magnifying-glass"
            class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-af-atone-2"
          />
          <input
            v-model="filtres.recherche"
            type="search"
            :placeholder="t('africantives.liste.recherche_placeholder')"
            class="h-11 w-full rounded-lg border border-af-bordure bg-af-surface pe-4 ps-11 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
          />
        </label>
        <AfricansBouton type="submit" icone="fa-solid fa-magnifying-glass">{{ t('commun.actions.rechercher') }}</AfricansBouton>
      </form>

      <div ref="zoneListe" class="scroll-mt-24">
        <div v-if="chargement" class="grid gap-5 sm:grid-cols-2">
          <div v-for="n in 4" :key="n" class="h-72 animate-pulse rounded-lg bg-af-bordure" />
        </div>

        <div v-else-if="erreur" class="rounded-lg border border-af-live/30 bg-af-surface p-12 text-center">
          <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="text-4xl text-af-live" />
          <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('africantives.liste.erreur_titre') }}</p>
          <p class="mx-auto mt-2 max-w-md text-[14px]/[1.4] text-af-corps">{{ erreur }}</p>
          <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-right" @click="chargerAfricantives">
            {{ t('commun.actions.reessayer') }}
          </AfricansBouton>
        </div>

        <div v-else-if="africantives.length === 0" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
          <font-awesome-icon icon="fa-solid fa-lightbulb" class="text-4xl text-af-atone-2" />
          <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('africantives.liste.vide_titre') }}</p>
          <p class="mx-auto mt-2 max-w-md text-[14px]/[1.4] text-af-corps">
            {{ t('africantives.liste.vide_texte') }}
          </p>
          <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-left" @click="resetFilters">
            {{ t('africantives.liste.reinitialiser_filtres') }}
          </AfricansBouton>
        </div>

        <div v-else class="flex flex-col gap-6">
          <div class="grid gap-5 sm:grid-cols-2">
            <AfricantivesAfricantiveCard
              v-for="initiative in africantives"
              :key="initiative.id"
              :africantive="initiative"
            />
          </div>

          <nav v-if="totalPages > 1" class="flex items-center justify-center gap-2">
            <button
              type="button"
              :disabled="currentPage === 1"
              class="grid size-10 place-items-center rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat disabled:opacity-40"
              :aria-label="t('africantives.liste.page_precedente')"
              @click="goToPage(currentPage - 1)"
            >
              <font-awesome-icon icon="fa-solid fa-chevron-left" />
            </button>
            <template v-for="(p, i) in visiblePages" :key="`${p}-${i}`">
              <span v-if="p === '...'" class="px-1 text-af-atone-2">…</span>
              <button
                v-else
                type="button"
                class="size-10 rounded-lg text-[14px]/[1.4] font-bold transition"
                :class="currentPage === p ? 'bg-af-chocolat text-white' : 'border border-af-bordure bg-af-surface hover:border-af-chocolat'"
                :aria-current="currentPage === p ? 'page' : undefined"
                @click="goToPage(p as number)"
              >
                {{ p }}
              </button>
            </template>
            <button
              type="button"
              :disabled="currentPage === totalPages"
              class="grid size-10 place-items-center rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat disabled:opacity-40"
              :aria-label="t('africantives.liste.page_suivante')"
              @click="goToPage(currentPage + 1)"
            >
              <font-awesome-icon icon="fa-solid fa-chevron-right" />
            </button>
          </nav>
        </div>
      </div>
    </div>

    <template #rail>
      <!-- Concours rattachés à ce module (feature 014) -->
      <JeuPanneauConcours rattachement="africantives" />
      <AfricansPanneau :titre="t('africantives.liste.filtres')" icone="fa-solid fa-sliders" :action-libelle="t('commun.actions.reinitialiser')" @action="resetFilters">
        <div class="flex flex-col gap-4">
          <!-- Le thème (ex-domaine) tenait vingt PASTILLES au-dessus de la grille, soit
               cinq lignes qui écrasaient les résultats. Un référentiel de
               cette taille se choisit dans une liste, pas en balayant une
               barre : il rejoint les deux autres filtres, dans le seul endroit
               de la page qui en porte. -->
          <AfricansChamp v-model="filtres.theme" :libelle="t('themes.choix.libelle')" type="select">
            <option value="">{{ t('themes.choix.tous') }}</option>
            <option v-for="theme in themes" :key="theme.id" :value="theme.id">{{ theme.nom }}</option>
            <option :value="THEME_AUTRE">{{ t('themes.choix.autre') }}</option>
          </AfricansChamp>

          <AfricansChamp v-model="filtres.pays" :libelle="t('commun.general.territoire')" type="select">
            <option value="">{{ t('africantives.liste.tous_territoires') }}</option>
            <option v-for="p in paysAfricains" :key="p" :value="p">{{ nomTerritoire(p) }}</option>
          </AfricansChamp>

          <AfricansChamp v-model="filtres.tri" :libelle="t('africantives.liste.trier_par')" type="select">
            <option value="recent">{{ t('africantives.liste.tri_recent') }}</option>
            <option value="ancien">{{ t('africantives.liste.tri_ancien') }}</option>
            <option value="titre">{{ t('africantives.liste.tri_titre') }}</option>
          </AfricansChamp>
        </div>
      </AfricansPanneau>

      <AfricansPanneau :titre="t('africantives.liste.panneau_publier')" icone="fa-solid fa-lightbulb">
        <p class="mb-4 text-[14px]/[1.4] text-af-corps">
          {{ t('africantives.liste.panneau_publier_texte') }}
        </p>
        <div class="flex flex-col gap-3">
          <AfricansBouton pleine-largeur icone="fa-solid fa-plus" @click="handlePublish">
            {{ t('africantives.liste.publier') }}
          </AfricansBouton>
          <AfricansBouton pleine-largeur variante="secondaire" icone="fa-solid fa-bullhorn" @click="handlePublish">
            {{ t('africantives.liste.promouvoir') }}
          </AfricansBouton>
        </div>
      </AfricansPanneau>
    </template>

    <AfricantivesDecouverteModale v-model="presentationOuverte" />

    <AfricantivesPublierInitiativeModal
      ref="publishModalRef"
      :is-open="showPublishModal"
      :theme-initial="themeAdresse"
      @close="showPublishModal = false"
      @submit="handleSubmitInitiative"
    />
  </NuxtLayout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import {
  useAfricantives,
  type AfricantiveAPI,
  type AfricantiveFiltres,
} from '~/composables/useAfricantives'
import { useUserStore } from '~/stores/user'
import { PAYS_AFRICAINS } from '~/composables/useAfricantives'
import { THEME_AUTRE } from '~/utils/themesAfricalive'

/**
 * Africans International (ex-Africantives) : porté sur le gabarit de la refonte.
 *
 * Aucun critère n'est ajouté ni retiré : recherche libre, domaine, territoire
 * et tri, comme avant. Ce qui change :
 *   - territoire et tri passent dans le rail, qui remplace À LA FOIS la colonne
 *     de filtres et le tiroir mobile : le gabarit empile déjà le rail sous le
 *     contenu en dessous de 64rem, un tiroir en plus n'apporterait rien ;
 *   - l'image de fond du bandeau, hébergée sur unsplash.com, est retirée ;
 *   - la modale « Connexion requise » écrite à la main laisse place à la
 *     redirection standard vers `/login`, qui, elle, ramène ici après connexion
 *     (`?redirect=`). L'ancienne modale envoyait vers `/login` sans retour.
 */
definePageMeta({ layout: false })

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom d'origine.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()

useHead({
  title: () => t('africantives.liste.meta_titre'),
  meta: [
    {
      name: 'description',
      content: computed(() => t('africantives.liste.meta_description')),
    },
  ],
})

const ITEMS_PER_PAGE = 12

const userStore = useUserStore()
const { chargement, erreur, listerAfricantives, creerAfricantive } = useAfricantives()

// State
const africantives = ref<AfricantiveAPI[]>([])
const totalAfricantives = ref(0)
const totalPages = ref(1)
const currentPage = ref(1)
const showPublishModal = ref(false)

/** Ancre de la grille, pour y ramener le visiteur au changement de page. */
const zoneListe = ref<HTMLElement | null>(null)

// Modale de présentation « C'est quoi Africans International ? »
const presentationOuverte = ref(false)
const publishModalRef = ref<{ setLoading: (v: boolean) => void; setError: (msg: string) => void; setProgression: (n: number) => void; setSuccess: (message?: string) => void } | null>(null)

const route = useRoute()
const { themes, estTheme } = useThemesAfricalive()

/** `?theme=` : thème choisi sur la page des thèmes, qui ouvre aussi le formulaire (`?publier=1`). */
const themeAdresse = estTheme(route.query.theme as string) ? String(route.query.theme) : ''

const filtres = ref({
  theme: route.query.publier ? '' : themeAdresse,
  pays: '',
  recherche: '',
  tri: 'recent',
})

const paysAfricains = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

// Debounce timer pour la recherche
let rechercheTimer: ReturnType<typeof setTimeout> | null = null

// Construire les filtres API
const buildApiFiltres = (): AfricantiveFiltres => {
  const f: AfricantiveFiltres = {
    page: currentPage.value,
    par_page: ITEMS_PER_PAGE,
  }
  if (filtres.value.recherche.trim()) f.recherche = filtres.value.recherche.trim()
  if (filtres.value.theme) f.theme = filtres.value.theme
  if (filtres.value.pays) f.pays = filtres.value.pays
  if (filtres.value.tri !== 'recent') f.tri = filtres.value.tri
  return f
}

// Charger les initiatives
const chargerAfricantives = async () => {
  const resultat = await listerAfricantives(buildApiFiltres())
  if (resultat) {
    africantives.value = resultat.africantives
    totalAfricantives.value = resultat.total
    totalPages.value = resultat.total_pages
  }
}

// Computed
const visiblePages = computed(() => {
  const pages: (number | string)[] = []
  const total = totalPages.value
  const current = currentPage.value

  if (total <= 7) {
    for (let i = 1; i <= total; i++) pages.push(i)
  } else {
    pages.push(1)
    if (current > 3) pages.push('...')
    const start = Math.max(2, current - 1)
    const end = Math.min(total - 1, current + 1)
    for (let i = start; i <= end; i++) pages.push(i)
    if (current < total - 2) pages.push('...')
    pages.push(total)
  }

  return pages
})

// Watchers
watch(
  () => ({
    theme: filtres.value.theme,
    pays: filtres.value.pays,
    tri: filtres.value.tri,
  }),
  () => {
    currentPage.value = 1
    chargerAfricantives()
  },
  { deep: true },
)

// Debounce la recherche textuelle (300ms)
watch(
  () => filtres.value.recherche,
  () => {
    if (rechercheTimer) clearTimeout(rechercheTimer)
    rechercheTimer = setTimeout(() => {
      currentPage.value = 1
      chargerAfricantives()
    }, 300)
  },
)

// Methods
const handleSearch = () => {
  if (rechercheTimer) clearTimeout(rechercheTimer)
  currentPage.value = 1
  chargerAfricantives()
}

const { redirigerVersConnexion } = useAuth()
const { deposer: deposerVideo } = useVideosAfricalive()

const handlePublish = () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  showPublishModal.value = true
}

const handleSubmitInitiative = async (data: {
  titre: string
  description: string
  theme: string
  domaine_autre: string
  pays: string
  ville: string
  site_web_url: string
  lien_reseau_social: string
  youtube_url: string
  videoFile: File | null
  contact1_courriel: string
  contact1_telephone: string
  contact1_adresse: string
  contact2_courriel: string
  contact2_telephone: string
  contact2_adresse: string
  couvertureFile: File | null
}) => {
  publishModalRef.value?.setLoading(true)

  const resultat = await creerAfricantive(
    {
      titre: data.titre,
      description: data.description,
      theme: data.theme || undefined,
      domaine_autre: data.domaine_autre || undefined,
      pays: data.pays || undefined,
      ville: data.ville || undefined,
      site_web_url: data.site_web_url || undefined,
      lien_reseau_social: data.lien_reseau_social || undefined,
      contact1_courriel: data.contact1_courriel || undefined,
      contact1_telephone: data.contact1_telephone || undefined,
      contact1_adresse: data.contact1_adresse || undefined,
      contact2_courriel: data.contact2_courriel || undefined,
      contact2_telephone: data.contact2_telephone || undefined,
      contact2_adresse: data.contact2_adresse || undefined,
    },
    data.couvertureFile,
  )

  if (resultat) {
    // L'initiative est en ligne : un échec de la vidéo ne doit pas la faire republier.
    let message = ''
    if (data.videoFile || data.youtube_url) {
      publishModalRef.value?.setProgression(0)
      try {
        await deposerVideo({
          titre: data.titre,
          description: data.description,
          theme: data.theme,
          theme_autre: data.domaine_autre,
          pays: data.pays,
          ville: data.ville,
          africantive_id: resultat.id,
          youtube_url: data.youtube_url,
          fichier: data.videoFile,
        }, n => publishModalRef.value?.setProgression(n))
        message = t('africalive.initiative.succes')
      }
      catch (e) {
        message = t('africalive.initiative.echec', { erreur: (e as Error).message })
      }
    }
    publishModalRef.value?.setSuccess(message)
    // Recharger la liste pour afficher la nouvelle initiative
    await chargerAfricantives()
  } else {
    publishModalRef.value?.setError(erreur.value || t('africantives.liste.erreur_publication'))
  }
}

const resetFilters = () => {
  filtres.value = {
    theme: '',
    pays: '',
    recherche: '',
    tri: 'recent',
  }
  currentPage.value = 1
}

const goToPage = (page: number) => {
  if (page >= 1 && page <= totalPages.value) {
    currentPage.value = page
    chargerAfricantives()
    // Remonter en tête de liste : sans cela, changer de page laisse le
    // visiteur au bas d'une grille qu'il n'a pas encore vue. La valeur en dur
    // de 400 px était calée sur la hauteur de l'ancien bandeau.
    zoneListe.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }
}

// Lifecycle
onMounted(async () => {
  if (route.query.publier) handlePublish()
  await chargerAfricantives()
})
</script>
