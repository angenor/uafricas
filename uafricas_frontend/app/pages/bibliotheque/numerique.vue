<script setup lang="ts">
/**
 * Librafrica (maquette `Bouillons/librafrica-v2`, étape 2) : une seule page,
 * l'écran est dans l'adresse. `?cote=` est imprimée sur les étiquettes : elle
 * ne change jamais. La lecture passe toujours par `CommonPdfViewer`, le dépôt
 * par sa fenêtre à neuf champs (l'étape 4 la remplacera).
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const { chargerClassement } = useLibrafrica()
const { data: classement } = useAsyncData('librafrica-classement', chargerClassement)
provide(CLE_LIBRAFRICA, { classement })

const reference = computed(() => { const r = route.query.cote ?? route.query.titre; return typeof r === 'string' ? r.trim().replace(/\s+/g, '-') : '' })
const sorte = computed(() => (route.query.vue === 'feuille' || route.query.vue === 'etiquette' ? route.query.vue : null))

// Même page, autre écran : on part du haut, et on retrouve sa place dans la bibliothèque.
const place = ref(0)
onBeforeRouteUpdate((vers, de) => {
  const surFiche = (q: typeof vers.query) => !!(q.cote ?? q.titre)
  if (!surFiche(de.query) && surFiche(vers.query)) place.value = window.scrollY
})
watch([reference, sorte], async ([r]) => {
  if (!import.meta.client) return
  await nextTick()
  requestAnimationFrame(() => window.scrollTo(0, r ? 0 : place.value))
})

useHead({ title: () => `${t('librafrica.titre')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.meta') })

// ─── Partager ───────────────────────────────────────────────────────────────
const { creerLivre, erreur } = useBibliotheque()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const depot = ref(false)
const enCours = ref(false)
const erreurDepot = ref<string | null>(null)
const quoi = ref(false)

/** Un compte est nécessaire pour déposer : on le dit avant la saisie, pas après. */
const partager = () => { if (userStore.isAuthenticated) depot.value = true; else redirigerVersConnexion() }
useOuvrirDepuisAdresse(partager, 'deposer')

async function deposer(charge: { formulaire: any, image: File | null, fichier: File | null }) {
  enCours.value = true
  erreurDepot.value = null
  const livre = await creerLivre(charge.formulaire, charge.image, charge.fichier as File)
  enCours.value = false
  if (!livre) { erreurDepot.value = erreur.value || t('bibliotheque.numerique.erreur_creation'); return }
  depot.value = false
  clearNuxtData('librafrica-titres')
  await navigateTo({ path: route.path, query: { titre: livre.slug ?? livre.id } })
}
</script>

<template>
  <NuxtLayout name="africans-large">
    <LibrafricaBarre @partager="partager" @quoi="quoi = true" />

    <LibrafricaImpression v-if="reference && sorte" :key="`${sorte}-${reference}`" :reference="reference" :sorte="sorte" />
    <LibrafricaFiche v-else-if="reference" :key="reference" :reference="reference" />
    <template v-else>
      <LibrafricaBibliotheque @partager="partager" />
      <!-- Récits enregistrés sur Humantech, gardés ici après validation ; concours de ce module. -->
      <div class="mx-auto grid w-full max-w-[1160px] gap-6 px-4 py-10 empty:hidden md:px-6">
        <BibliothequeRecitsHumantech />
        <JeuPanneauConcours rattachement="numetech" />
      </div>
    </template>

    <BibliothequeProposerDocumentModale v-model="depot" :en-cours="enCours" :erreur="erreurDepot" @soumettre="deposer" />
    <BibliothequeDecouverteLibrafrica v-model="quoi" />
  </NuxtLayout>
</template>
