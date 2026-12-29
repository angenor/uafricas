<script setup lang="ts">
/**
 * Librafrica (maquette `Bouillons/librafrica-v2`, étapes 2 à 7) : une seule page,
 * l'écran est dans l'adresse. `?cote=` est imprimée sur les étiquettes : elle
 * ne change jamais. Un texte signé se lit dans `LibrafricaLecture`.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const { chargerClassement } = useLibrafrica()
const { data: classement } = useAsyncData('librafrica-classement', chargerClassement)
provide(CLE_LIBRAFRICA, { classement })

const reference = computed(() => { const r = route.query.cote ?? route.query.titre; return typeof r === 'string' ? r.trim().replace(/\s+/g, '-') : '' })
const sorte = computed(() => (route.query.vue === 'feuille' || route.query.vue === 'etiquette' ? route.query.vue : null))

const lecture = computed(() => !!reference.value && route.query.vue === 'lire')

const lu = (cle: string) => (typeof route.query[cle] === 'string' ? route.query[cle] as string : '')
const territoire = computed(() => (/^[a-z]{2}$/i.test(lu('territoire')) ? lu('territoire').toLowerCase() : ''))
/** Écrans qui parlent d'un titre choisi : `?vue=adopter&titre=…`. */
const surTitre = computed(() => (['adopter', 'vrai', 'partage', 'langue', 'seconde'] as const).find(v => v === lu('vue')))
const ecran = computed(() => {
  if (lu('reprendre')) return 'reprendre'
  if (lu('reponse')) return 'reponse'
  if (surTitre.value) return surTitre.value
  if (reference.value) return 'fiche'
  const seul = (['contributions', 'copies', 'demandes', 'sujet', 'activites', 'deviner', 'clair', 'cousins', 'concours', 'cherche', 'perdu', 'projets', 'cahier'] as const).find(v => v === lu('vue'))
  if (seul) return seul
  if (lu('vue') === 'partager' || lu('depot') || lu('accord') || lu('signer')) return 'depot'
  if (territoire.value || lu('vue') === 'pays') return 'pays'
  return lu('vue') || FILTRES_LIBRAFRICA.some(lu) ? 'bibliotheque' : 'accueil'
})
/** Sur l'accueil, le petit « Partager » attend que le grand sorte de l'écran. */
const grandPartage = ref(ecran.value === 'accueil')

// Même page, autre écran : on part du haut, et on retrouve sa place dans la bibliothèque.
const place = ref(0)
onBeforeRouteUpdate((vers, de) => {
  const surFiche = (q: typeof vers.query) => !!(q.cote ?? q.titre)
  if (!surFiche(de.query) && surFiche(vers.query)) place.value = window.scrollY
})
watch([reference, sorte, lecture], async ([r]) => {
  if (!import.meta.client) return
  await nextTick()
  requestAnimationFrame(() => window.scrollTo(0, r ? 0 : place.value))
})

// Sur téléphone, les entrées de Librafrica tiennent en bas de l'écran.
useHead({ title: () => `${t(ecran.value === 'reprendre' ? 'librafrica.mien.titre' : 'librafrica.titre')} | Librafrica`, bodyAttrs: { class: 'max-md:pb-[68px] max-md:[--af-reserve-bas:68px]' } })
useSeoMeta({ description: () => t('librafrica.meta') })

// ─── Partager ───────────────────────────────────────────────────────────────
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const quoi = ref(false)

/** Un compte est nécessaire pour déposer : on le dit avant la saisie, pas après. */
const partager = () => (userStore.isAuthenticated ? navigateTo({ path: route.path, query: { vue: 'partager' } }) : redirigerVersConnexion())
useOuvrirDepuisAdresse(partager, 'deposer')
</script>

<template>
  <NuxtLayout name="africans-large">
    <LibrafricaBarre :ecran="ecran" :sans-partage="['depot', 'contributions', 'copies', 'reprendre', 'reponse'].includes(ecran) || (ecran === 'accueil' && grandPartage)" @partager="partager" @quoi="quoi = true" />

    <LibrafricaImpression v-if="reference && sorte" :key="`${sorte}-${reference}`" :reference="reference" :sorte="sorte" />
    <LibrafricaLecture v-else-if="lecture" :key="`lire-${reference}`" :reference="reference" />
    <LibrafricaAdopter v-else-if="ecran === 'adopter'" />
    <LibrafricaActivites v-else-if="ecran === 'activites'" />
    <LibrafricaDeviner v-else-if="ecran === 'deviner'" />
    <LibrafricaEnClair v-else-if="ecran === 'clair'" />
    <LibrafricaCousins v-else-if="ecran === 'cousins'" />
    <LibrafricaEncoreVrai v-else-if="ecran === 'vrai'" />
    <LibrafricaConcours v-else-if="ecran === 'concours'" />
    <LibrafricaPartage v-else-if="ecran === 'partage'" />
    <LibrafricaLangue v-else-if="ecran === 'langue'" />
    <LibrafricaSeconde v-else-if="ecran === 'seconde'" />
    <LibrafricaCherche v-else-if="ecran === 'cherche' || ecran === 'perdu'" />
    <div v-else-if="ecran === 'reprendre'" class="mx-auto w-full max-w-[760px] px-4 pt-10 pb-16 md:px-6 md:pt-[50px]"><h1 class="mb-6 font-(family-name:--font-af-titre) text-[clamp(34px,5vw,52px)] leading-tight text-af-chocolat-fonce">{{ t('librafrica.mien.titre') }}</h1><LibrafricaMonTravail :key="lu('reprendre')" :livre="lu('reprendre')" entier /></div>
    <LibrafricaReponse v-else-if="ecran === 'reponse'" :key="lu('reponse')" :id="lu('reponse')" />
    <LibrafricaFiche v-else-if="reference" :key="reference" :reference="reference" />
    <LibrafricaContributions v-else-if="ecran === 'contributions'" />
    <LibrafricaProjets v-else-if="ecran === 'projets'" />
    <LibrafricaCahierCharges v-else-if="ecran === 'cahier'" />
    <LibrafricaCopies v-else-if="ecran === 'copies'" />
    <LibrafricaQuestions v-else-if="ecran === 'demandes'" />
    <LibrafricaSujet v-else-if="ecran === 'sujet'" />
    <template v-else-if="ecran === 'depot'">
      <LibrafricaSigner v-if="lu('signer')" :key="lu('signer')" :jeton="lu('signer')" />
      <LibrafricaAccordSigne v-else-if="lu('accord')" :key="lu('accord')" :numero="lu('accord')" />
      <LibrafricaMonDepot v-else-if="lu('depot')" :key="lu('depot')" :numero="lu('depot')" :merci="lu('merci') === '1'" />
      <LibrafricaDepot v-else />
    </template>
    <template v-else>
      <LibrafricaTerritoire v-if="territoire" :key="territoire" :code="territoire" @partager="partager" />
      <LibrafricaPays v-else-if="ecran === 'pays'" />
      <LibrafricaBibliotheque v-else-if="ecran === 'bibliotheque'" @partager="partager" />
      <LibrafricaAccueil v-else @partager="partager" @grand-partage="grandPartage = $event" />
      <!-- Récits enregistrés sur Humantech, gardés ici après validation ; concours de ce module. -->
      <div v-if="ecran !== 'pays'" class="mx-auto grid w-full max-w-[1160px] gap-6 px-4 py-10 empty:hidden md:px-6">
        <BibliothequeRecitsHumantech />
        <JeuPanneauConcours rattachement="numetech" />
      </div>
    </template>

    <BibliothequeDecouverteLibrafrica v-model="quoi" />
  </NuxtLayout>
</template>
