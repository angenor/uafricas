<script setup lang="ts">
import type { ContributionCitoyenne } from '~/types/gouvernance'
import type { TypePratique } from '~/composables/useGouvernance'
import { useUserStore } from '~/stores/user'

/**
 * BadGoodhabits : porté sur le gabarit de la refonte.
 *
 * Les deux familles cohabitent toujours sur une seule page, séparées par les
 * trois onglets (Toutes / Badhabits / Goodhabits) ; la gravité et l'impact
 * restent filtrables, chacun n'apparaissant que pour la famille qu'il
 * concerne. Ce qui change : les six fonctions de classes de couleur
 * (`getBandeClass`, `getIconeWrapperClass`, `getGraviteClass`,
 * `getImpactClass`…) tombent : quatre nuances de rouge et quatre de vert pour
 * dire un niveau que le libellé disait déjà. Le niveau reste écrit, en toutes
 * lettres, et l'icône distingue les deux familles.
 *
 * Le pied de carte perd « N vues » : `useGouvernance` écrit `vues: 0` en dur,
 * chaque contribution affichait donc « 0 vues » depuis toujours.
 */
definePageMeta({ layout: false })

const { t } = useI18n()

// Territoires : nom affiché localisé, tri sur ce nom ; la valeur reste le nom d'origine.
const nomTerritoire = useNomTerritoire()
const { localeIntl: localeTerritoires } = useFormatLocale()

useHead({
  title: () => t('universite.gouvernance.badhabits.meta_titre'),
  meta: [
    {
      name: 'description',
      content: () => t('universite.gouvernance.badhabits.meta_description'),
    }],
})

const { getContributions, partagerContribution } = useGouvernance()
const { pubCible, cibler } = usePartagePublication()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()

type VueActive = 'toutes' | 'mauvaise' | 'bonne'

// ─── État ─────────────────────────────────────────────────────────────────

const contributions = ref<ContributionCitoyenne[]>([])
const chargement = ref(false)
const erreurChargement = ref<string | null>(null)
const vueActive = ref<VueActive>('toutes')
const recherche = ref('')
const paysSelectionne = ref('')
const graviteSelectionnee = ref('')
const impactSelectionne = ref('')
const modalOuvert = ref(false)
const typePratiqueInitial = ref<TypePratique>('mauvaise')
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

// ─── Familles et onglets ──────────────────────────────────────────────────

const contributionsMauvaises = computed(() => contributions.value.filter(c => c.typePratique !== 'bonne'))
const contributionsBonnes = computed(() => contributions.value.filter(c => c.typePratique === 'bonne'))

const onglets = computed(() => [
  { valeur: 'toutes' as VueActive, libelle: t('commun.general.toutes'), icone: 'fa-solid fa-layer-group', compte: contributions.value.length },
  { valeur: 'mauvaise' as VueActive, libelle: 'Badhabits', icone: 'fa-solid fa-triangle-exclamation', compte: contributionsMauvaises.value.length },
  { valeur: 'bonne' as VueActive, libelle: 'Goodhabits', icone: 'fa-solid fa-thumbs-up', compte: contributionsBonnes.value.length }])

// `libelle` porte la CLÉ de traduction, traduite à l'affichage.
const NIVEAUX_GRAVITE = [
  { valeur: 'critique', libelle: 'universite.gouvernance.niveaux.gravite.critique' },
  { valeur: 'grave', libelle: 'universite.gouvernance.niveaux.gravite.grave' },
  { valeur: 'moyenne', libelle: 'universite.gouvernance.niveaux.gravite.moyenne' },
  { valeur: 'faible', libelle: 'universite.gouvernance.niveaux.gravite.faible' }]

const NIVEAUX_IMPACT = [
  { valeur: 'exemplaire', libelle: 'universite.gouvernance.niveaux.impact.exemplaire' },
  { valeur: 'fort', libelle: 'universite.gouvernance.niveaux.impact.fort' },
  { valeur: 'moyen', libelle: 'universite.gouvernance.niveaux.impact.moyen' },
  { valeur: 'faible', libelle: 'universite.gouvernance.niveaux.impact.faible' }]

/** Libellé traduit d'un niveau connu ; valeur brute sinon. */
const libelleNiveau = (niveaux: { valeur: string, libelle: string }[], valeur: string) => {
  const n = niveaux.find(x => x.valeur === valeur)
  return n ? t(n.libelle) : valeur
}

const compterParGravite = (gravite: string) =>
  contributionsMauvaises.value.filter(c => c.problematique?.gravite === gravite).length

const compterParImpact = (impact: string) =>
  contributionsBonnes.value.filter(c => c.bonnePratique?.impact === impact).length

// ─── Filtres ──────────────────────────────────────────────────────────────

const paysDisponibles = computed(() =>
  Array.from(new Set(contributions.value.map(c => c.localisation.pays))).sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeTerritoires.value)))

const contributionsFiltrees = computed(() => contributions.value.filter((c) => {
  if (vueActive.value === 'mauvaise' && c.typePratique === 'bonne') return false
  if (vueActive.value === 'bonne' && c.typePratique !== 'bonne') return false

  if (recherche.value) {
    const search = recherche.value.toLowerCase()
    if (!c.titre.toLowerCase().includes(search) && !c.description.toLowerCase().includes(search)) {
      return false
    }
  }
  if (paysSelectionne.value && c.localisation.pays !== paysSelectionne.value) return false
  if (vueActive.value !== 'bonne' && graviteSelectionnee.value && c.problematique?.gravite !== graviteSelectionnee.value) return false
  if (vueActive.value !== 'mauvaise' && impactSelectionne.value && c.bonnePratique?.impact !== impactSelectionne.value) return false
  return true
}))

const filtreActif = computed(() =>
  Boolean(recherche.value || paysSelectionne.value || graviteSelectionnee.value || impactSelectionne.value))

const reinitialiser = () => {
  recherche.value = ''
  paysSelectionne.value = ''
  graviteSelectionnee.value = ''
  impactSelectionne.value = ''
}

// ─── Affichage d'une contribution ─────────────────────────────────────────

const estBonne = (c: ContributionCitoyenne) => c.typePratique === 'bonne'

/** Icône de tête : la famille, pas le niveau. */
const iconeContribution = (c: ContributionCitoyenne) =>
  estBonne(c) ? 'fa-solid fa-thumbs-up' : 'fa-solid fa-triangle-exclamation'

const niveauAffiche = (c: ContributionCitoyenne) => {
  if (estBonne(c)) {
    const impact = c.bonnePratique?.impact
    return impact ? t('universite.gouvernance.badhabits.impact_niveau', { niveau: libelleNiveau(NIVEAUX_IMPACT, impact) }) : null
  }
  const gravite = c.problematique?.gravite
  return gravite ? libelleNiveau(NIVEAUX_GRAVITE, gravite) : null
}

const categorieAffichee = (c: ContributionCitoyenne) =>
  estBonne(c)
    ? c.bonnePratique?.categorie
    : (c.problematique?.categorieCle ? t(c.problematique.categorieCle) : c.problematique?.categorie)

// ─── Actions ──────────────────────────────────────────────────────────────

function ouvrirModalPublication(type: TypePratique = 'mauvaise') {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  typePratiqueInitial.value = type
  modalOuvert.value = true
}

function ouvrirPartage(c: ContributionCitoyenne) {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  contribAPartager.value = c
  modalPartageOuvert.value = true
}

async function soumettrePartage(legende: string) {
  if (!contribAPartager.value) return
  modalPartageRef.value?.setLoading(true)
  try {
    await partagerContribution('badhabits', contribAPartager.value.id, legende || undefined)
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
    const resultat = await getContributions({ type: 'badhabits', parPage: 50 })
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
        titre="BadGoodhabits"
        :sous-titre="t('universite.gouvernance.badhabits.sous_titre')"
        :aide="t('universite.gouvernance.badhabits.aide')"
        @aide="decouverteOuverte = true"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Novagouv', vers: '/universite/gouvernance' },
          { libelle: 'BadGoodhabits' }]"
      >
        <template #action>
          <div class="flex flex-wrap gap-3">
            <AfricansBouton variante="secondaire" icone="fa-solid fa-thumbs-up" @click="ouvrirModalPublication('bonne')">
              {{ t('universite.gouvernance.badhabits.feliciter') }}
            </AfricansBouton>
            <AfricansBouton icone="fa-solid fa-flag" @click="ouvrirModalPublication('mauvaise')">
              {{ t('commun.actions.signaler') }}
            </AfricansBouton>
          </div>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-5">
      <!-- Les trois familles -->
      <div class="flex flex-wrap gap-2">
        <button
          v-for="onglet in onglets"
          :key="onglet.valeur"
          type="button"
          class="flex items-center gap-2 rounded-full px-4 py-2 text-[14px]/[1.4] font-bold transition"
          :class="vueActive === onglet.valeur ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
          :aria-pressed="vueActive === onglet.valeur"
          @click="vueActive = onglet.valeur"
        >
          <font-awesome-icon :icon="onglet.icone" />
          {{ onglet.libelle }}
          <span class="text-[12px]/[1.4] opacity-70">{{ onglet.compte }}</span>
        </button>
      </div>

      <p class="text-[14px]/[1.4] text-af-atone">
        <i18n-t scope="global" keypath="universite.gouvernance.liste.resultats" :plural="contributionsFiltrees.length" tag="span">
          <template #n><span class="font-bold text-af-encre">{{ contributionsFiltrees.length }}</span></template>
        </i18n-t>
        <span v-if="filtreActif"> {{ t('universite.gouvernance.liste.filtres', contributionsFiltrees.length) }}</span>
      </p>

      <div v-if="chargement" class="flex flex-col gap-5">
        <div v-for="n in 3" :key="n" class="h-52 animate-pulse rounded-[10px] bg-af-bordure" />
      </div>

      <div v-else-if="erreurChargement" class="rounded-[10px] border border-af-bordure bg-white p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-triangle-exclamation" class="text-4xl text-af-live" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('universite.gouvernance.badhabits.erreur_chargement') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ erreurChargement }}</p>
        <AfricansBouton class="mt-6" variante="secondaire" icone="fa-solid fa-rotate-left" @click="chargerContributions">
          {{ t('commun.actions.reessayer') }}
        </AfricansBouton>
      </div>

      <div v-else-if="!contributionsFiltrees.length" class="rounded-[10px] border border-af-bordure bg-white p-12 text-center">
        <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="text-4xl text-af-atone-2" />
        <p class="mt-4 text-[16px]/[1.4] font-bold">{{ t('universite.gouvernance.liste.aucun_resultat') }}</p>
        <p class="mt-2 text-[14px]/[1.4] text-af-corps">
          {{ filtreActif ? t('universite.gouvernance.liste.modifier_filtres') : t('universite.gouvernance.badhabits.vide') }}
        </p>
      </div>

      <div v-else class="flex flex-col gap-5">
        <UniversiteGouvernanceCarteContribution
          v-for="contribution in contributionsFiltrees"
          :key="contribution.id"
          :contribution="contribution"
          :icone="iconeContribution(contribution)"
          chemin="/universite/gouvernance/bad-good-habits"
          type-objet="bad_habit"
          :ciblee="pubCible === contribution.id"
        >
          <div class="flex flex-wrap items-center gap-2">
            <AfricansEtiquette :ton="estBonne(contribution) ? 'vert' : 'gris'">
              {{ estBonne(contribution) ? 'Goodhabits' : 'Badhabits' }}
            </AfricansEtiquette>
            <AfricansEtiquette v-if="niveauAffiche(contribution)" class="capitalize">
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
              class="size-20 cursor-zoom-in overflow-hidden rounded-[10px] border border-af-bordure"
              @click.stop="ouvrirViewer(imagesPreuves(contribution), idx)"
            >
              <img :src="img" :alt="t('universite.gouvernance.badhabits.preuve')" class="size-full object-cover transition hover:scale-105" />
            </button>
            <a
              v-for="pdf in pdfsPreuves(contribution)"
              :key="pdf"
              :href="pdf"
              target="_blank"
              rel="noopener noreferrer"
              class="flex size-20 flex-col items-center justify-center gap-1 rounded-[10px] border border-af-bordure bg-af-fond text-af-live transition hover:border-af-live"
              @click.stop
            >
              <font-awesome-icon icon="fa-solid fa-file-pdf" class="text-2xl" />
              <span class="text-[10px] font-bold">PDF</span>
            </a>
          </div>

          <template #pied>
            <span class="flex items-center gap-1.5 px-2.5 py-1">
              <font-awesome-icon :icon="estBonne(contribution) ? 'fa-solid fa-hands-clapping' : 'fa-solid fa-hand-fist'" />
              {{ estBonne(contribution) ? t('universite.gouvernance.compteurs.felicitations', contribution.stats.soutiens || 0) : t('universite.gouvernance.compteurs.soutiens', contribution.stats.soutiens || 0) }}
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
              class="h-10 w-full rounded-[10px] border border-af-bordure bg-white pe-3 ps-9 text-[14px]/[1.4] placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
            />
          </label>

          <label class="flex flex-col gap-2">
            <span class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('commun.general.territoire') }}</span>
            <select
              v-model="paysSelectionne"
              class="h-10 w-full rounded-[10px] border border-af-bordure bg-white px-3 text-[14px]/[1.4] focus:outline-2 focus:outline-af-chocolat"
            >
              <option value="">{{ t('universite.gouvernance.filtres.tous_territoires') }}</option>
              <option v-for="pays in paysDisponibles" :key="pays" :value="pays">{{ nomTerritoire(pays) }}</option>
            </select>
          </label>

          <!-- La gravité ne concerne que les Badhabits : elle disparaît dans la
               vue Goodhabits, où elle ne filtrerait rien. -->
          <div v-if="vueActive !== 'bonne'" class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('universite.gouvernance.badhabits.gravite') }}</p>
            <div class="flex flex-wrap gap-2">
              <button
                v-for="n in NIVEAUX_GRAVITE"
                :key="n.valeur"
                type="button"
                class="rounded-full px-3 py-1.5 text-[12px]/[1.4] font-bold transition"
                :class="graviteSelectionnee === n.valeur ? 'bg-af-chocolat text-white' : 'bg-af-fond text-af-corps hover:bg-af-bordure'"
                @click="graviteSelectionnee = graviteSelectionnee === n.valeur ? '' : n.valeur"
              >
                {{ t(n.libelle) }} ({{ compterParGravite(n.valeur) }})
              </button>
            </div>
          </div>

          <div v-if="vueActive !== 'mauvaise'" class="flex flex-col gap-2">
            <p class="text-[12px]/[1.4] font-bold text-af-atone uppercase">{{ t('universite.gouvernance.badhabits.impact') }}</p>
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

    <UniversiteGouvernanceBadHabitsCreateModal
      :open="modalOuvert"
      :type-pratique-initial="typePratiqueInitial"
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

    <UniversiteGouvernanceDecouverteBadGoodhabits v-model="decouverteOuverte" />
  </NuxtLayout>
</template>
