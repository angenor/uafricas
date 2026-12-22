<script setup lang="ts">
import type { ContributionCitoyenne } from '~/types/gouvernance'
import { useUserStore } from '~/stores/user'

/**
 * Goodways : les bonnes pratiques, seules. Le volet « Badhabits » a été retiré
 * (migration 72) : la plateforme ne publie plus de dénonciation.
 *
 * Le pied de carte n'affiche pas les vues : `useGouvernance` écrit `vues: 0` en
 * dur, chaque contribution aurait donc « 0 vues ».
 */
definePageMeta({ layout: false })

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom d'origine.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()

useHead({
  title: () => t('universite.gouvernance.goodhabits.meta_titre'),
  meta: [
    {
      name: 'description',
      content: () => t('universite.gouvernance.goodhabits.meta_description'),
    }],
})

const { getContributions, partagerContribution } = useGouvernance()
const { pubCible, cibler } = usePartagePublication()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

// ─── État ─────────────────────────────────────────────────────────────────

const contributions = ref<ContributionCitoyenne[]>([])
const chargement = ref(false)
const erreurChargement = ref<string | null>(null)
const recherche = ref('')
const paysSelectionne = ref('')
const impactSelectionne = ref('')
const modalOuvert = ref(false)
const decouverteOuverte = ref(false)

// Partage vers le mur /publications
const modalPartageOuvert = ref(false)
const contribAPartager = ref<ContributionCitoyenne | null>(null)
const modalPartageRef = ref<{ setLoading: (v: boolean) => void, setError: (m: string) => void, setSuccess: () => void } | null>(null)

// Visionneuse d'images (preuves photos)
const viewerOuvert = ref(false)
const viewerImages = ref<string[]>([])
const viewerIndex = ref(0)
function ouvrirViewer(images: string[], index = 0) {
  viewerImages.value = images
  viewerIndex.value = index
  viewerOuvert.value = true
}

// Séparation des preuves : images (visionneuse) vs documents PDF (lien).
const estPdf = (url: string) => /\.pdf(\?|#|$)/i.test(url)
const imagesPreuves = (c: ContributionCitoyenne) => (c.images ?? []).filter(u => !estPdf(u))
const pdfsPreuves = (c: ContributionCitoyenne) => (c.images ?? []).filter(estPdf)

// ─── Niveaux d'impact ─────────────────────────────────────────────────────

// `libelle` porte la CLÉ de traduction, traduite à l'affichage.
const NIVEAUX_IMPACT = [
  { valeur: 'exemplaire', libelle: 'universite.gouvernance.niveaux.impact.exemplaire' },
  { valeur: 'fort', libelle: 'universite.gouvernance.niveaux.impact.fort' },
  { valeur: 'faible', libelle: 'universite.gouvernance.niveaux.impact.faible' }]

const compterParImpact = (impact: string) =>
  contributions.value.filter(c => c.bonnePratique?.impact === impact).length

// ─── Filtres ──────────────────────────────────────────────────────────────

const paysDisponibles = computed(() =>
  Array.from(new Set(contributions.value.map(c => c.localisation.pays))).sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

const contributionsFiltrees = computed(() => contributions.value.filter((c) => {
  if (recherche.value) {
    const search = recherche.value.toLowerCase()
    if (!c.titre.toLowerCase().includes(search) && !c.description.toLowerCase().includes(search)) {
      return false
    }
  }
  if (paysSelectionne.value && c.localisation.pays !== paysSelectionne.value) return false
  if (impactSelectionne.value && c.bonnePratique?.impact !== impactSelectionne.value) return false
  return true
}))

const filtreActif = computed(() =>
  Boolean(recherche.value || paysSelectionne.value || impactSelectionne.value))

const reinitialiser = () => {
  recherche.value = ''
  paysSelectionne.value = ''
  impactSelectionne.value = ''
}

// ─── Affichage d'une contribution ─────────────────────────────────────────

const niveauAffiche = (c: ContributionCitoyenne) => {
  const niveau = NIVEAUX_IMPACT.find(n => n.valeur === c.bonnePratique?.impact)
  return niveau ? t('universite.gouvernance.goodhabits.impact_niveau', { niveau: t(niveau.libelle) }) : null
}

const categorieAffichee = (c: ContributionCitoyenne) =>
  c.bonnePratique?.categorieCle ? t(c.bonnePratique.categorieCle) : c.bonnePratique?.categorie

// ─── Actions ──────────────────────────────────────────────────────────────

function ouvrirModalPublication() {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  modalOuvert.value = true
}
// Venu du fil (« Plus ») avec `?proposer=1` : le formulaire s'ouvre d'emblée.
useOuvrirDepuisAdresse(ouvrirModalPublication)

function ouvrirPartage(c: ContributionCitoyenne) {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  contribAPartager.value = c
  modalPartageOuvert.value = true
}

async function soumettrePartage(legende: string) {
  if (!contribAPartager.value) return
  modalPartageRef.value?.setLoading(true)
  try {
    await partagerContribution('goodhabits', contribAPartager.value.id, legende || undefined)
    modalPartageRef.value?.setSuccess()
  }
  catch (e) {
    modalPartageRef.value?.setError(e instanceof Error ? e.message : t('universite.gouvernance.erreurs.partage'))
  }
}

// ─── Chargement ───────────────────────────────────────────────────────────

async function chargerContributions() {
  chargement.value = true
  erreurChargement.value = null
  try {
    const resultat = await getContributions({ type: 'goodhabits', parPage: 50 })
    contributions.value = resultat.contributions
    cibler(resultat.contributions.map(c => c.id))
  }
  catch (e: unknown) {
    erreurChargement.value = e instanceof Error ? e.message : t('universite.gouvernance.erreurs.inconnue')
    contributions.value = []
  }
  finally {
    chargement.value = false
  }
}

function apresPublication() {
  modalOuvert.value = false
  chargerContributions()
}

onMounted(chargerContributions)
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule
        titre="Goodways"
        :sous-titre="t('universite.gouvernance.goodhabits.sous_titre')"
        :aide="t('universite.gouvernance.goodhabits.aide')"
        @aide="decouverteOuverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Novagouv', vers: '/universite/gouvernance' },
          { libelle: 'Goodways' }]"
      >
        <template #action>
          <AfricansBouton icone="fa-solid fa-thumbs-up" @click="ouvrirModalPublication">
            {{ t('universite.gouvernance.goodhabits.feliciter') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-5">
      <p class="text-[14px]/[1.4] text-af-atone">
        <i18n-t scope="global" keypath="universite.gouvernance.liste.resultats" :plural="contributionsFiltrees.length" tag="span">
          <template #n><span class="font-bold text-af-encre">{{ contributionsFiltrees.length }}</span></template>
        </i18n-t>
        <span v-if="filtreActif"> {{ t('universite.gouvernance.liste.filtres', contributionsFiltrees.length) }}</span>
      </p>

      <div v-if="chargement" class="flex flex-col gap-5">
        <div v-for="n in 3" :key="n" class="h-52 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <div v-else-if="erreurChargement" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="text-4xl text-af-live" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('universite.gouvernance.goodhabits.erreur_chargement') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ erreurChargement }}</p>
        <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-left" @click="chargerContributions">
          {{ t('commun.actions.reessayer') }}
        </AfricansBouton>
      </div>

      <div v-else-if="!contributionsFiltrees.length" class="rounded-lg border border-af-bordure bg-af-surface p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-4xl text-af-atone-2" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('universite.gouvernance.liste.aucun_resultat') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">
          {{ filtreActif ? t('universite.gouvernance.liste.modifier_filtres') : t('universite.gouvernance.goodhabits.vide') }}
        </p>
      </div>

      <div v-else class="flex flex-col gap-5">
        <UniversiteGouvernanceCarteContribution
          v-for="contribution in contributionsFiltrees"
          :key="contribution.id"
          :contribution="contribution"
          icone="fa-solid fa-thumbs-up"
          chemin="/universite/gouvernance/goodways"
          type-objet="bad_habit"
          :ciblee="pubCible === contribution.id"
        >
          <div class="flex flex-wrap items-center gap-2">
            <AfricansEtiquette v-if="niveauAffiche(contribution)" ton="vert">
              {{ niveauAffiche(contribution) }}
            </AfricansEtiquette>
            <AfricansEtiquette v-if="categorieAffichee(contribution)">
              {{ categorieAffichee(contribution) }}
            </AfricansEtiquette>
          </div>

          <!-- Preuves : photos dans la visionneuse, PDF en lien -->
          <div v-if="contribution.images?.length" class="flex flex-wrap gap-2">
            <button
              v-for="(img, idx) in imagesPreuves(contribution)"
              :key="img"
              type="button"
              class="size-20 cursor-zoom-in overflow-hidden rounded-lg border border-af-bordure"
              @click.stop="ouvrirViewer(imagesPreuves(contribution), idx)"
            >
              <img :src="img" :alt="t('universite.gouvernance.goodhabits.preuve')" class="size-full object-cover transition" />
            </button>
            <a
              v-for="pdf in pdfsPreuves(contribution)"
              :key="pdf"
              :href="pdf"
              target="_blank"
              rel="noopener noreferrer"
              class="flex size-20 flex-col items-center justify-center gap-1 rounded-lg border border-af-bordure bg-af-fond text-af-live transition hover:border-af-live"
              @click.stop
            >
              <font-awesome-icon icon="fa-solid fa-file-pdf" class="text-2xl" />
              <span class="text-[10px] font-bold">PDF</span>
            </a>
          </div>

          <template #pied>
            <span class="flex items-center gap-1.5 px-2.5 py-1">
              <font-awesome-icon icon="fa-solid fa-hands-clapping" />
              {{ t('universite.gouvernance.compteurs.felicitations', contribution.stats.soutiens || 0) }}
            </span>
            <button
              type="button"
              :title="t('universite.gouvernance.partage.titre_mur')"
              class="flex items-center gap-1.5 rounded-full px-2.5 py-1 transition hover:bg-af-fond hover:text-af-vert"
              @click.stop="ouvrirPartage(contribution)"
            >
              <font-awesome-icon icon="fa-solid fa-share-nodes" />
              <span class="hidden sm:inline">{{ t('universite.gouvernance.partage.partager_mur') }}</span>
            </button>
          </template>
        </UniversiteGouvernanceCarteContribution>
      </div>
    </div>

    <template #rail>
      <!-- Concours rattachés à ce module (feature 014) -->
      <JeuPanneauConcours rattachement="badgoodhabit" />
      <AfricansPanneau :titre="t('universite.gouvernance.filtres.titre')" icone="fa-solid fa-sliders" :action-libelle="t('commun.actions.reinitialiser')" @action="reinitialiser">
        <div class="flex flex-col gap-5">
          <label class="relative block">
            <span class="sr-only">{{ t('commun.actions.rechercher') }}</span>
            <font-awesome-icon
              icon="fa-solid fa-magnifying-glass"
              class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-af-atone-2"
            />
            <input
              v-model="recherche"
              type="search"
              :placeholder="t('commun.formulaire.recherche_placeholder')"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface pe-3 ps-9 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
            />
          </label>

          <label class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('commun.general.territoire') }}</span>
            <select
              v-model="paysSelectionne"
              class="h-10 w-full rounded-lg border border-af-bordure bg-af-surface px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">{{ t('universite.gouvernance.filtres.tous_territoires') }}</option>
              <option v-for="pays in paysDisponibles" :key="pays" :value="pays">{{ nomTerritoire(pays) }}</option>
            </select>
          </label>

          <div class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('universite.gouvernance.goodhabits.impact') }}</p>
            <div class="flex flex-wrap gap-2">
              <button
                v-for="n in NIVEAUX_IMPACT"
                :key="n.valeur"
                type="button"
                class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-bold transition"
                :class="impactSelectionne === n.valeur ? 'bg-af-vert text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
                @click="impactSelectionne = impactSelectionne === n.valeur ? '' : n.valeur"
              >
                {{ t(n.libelle) }} ({{ compterParImpact(n.valeur) }})
              </button>
            </div>
          </div>
        </div>
      </AfricansPanneau>
    </template>

    <UniversiteGouvernanceGoodhabitsCreateModal
      :open="modalOuvert"
      @close="modalOuvert = false"
      @created="apresPublication"
    />

    <UniversiteGouvernancePartagerContributionModal
      ref="modalPartageRef"
      :is-open="modalPartageOuvert"
      :titre="contribAPartager?.titre ?? ''"
      @close="modalPartageOuvert = false"
      @submit="soumettrePartage"
    />

    <CommonImageViewer
      :images="viewerImages"
      :open="viewerOuvert"
      :index="viewerIndex"
      @close="viewerOuvert = false"
    />

    <UniversiteGouvernanceDecouverteGoodhabits v-model="decouverteOuverte" />
  </NuxtLayout>
</template>
