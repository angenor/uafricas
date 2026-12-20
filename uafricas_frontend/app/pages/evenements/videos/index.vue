<script setup lang="ts">
import { PAYS_AFRICAINS } from '~/composables/useEvenements'
import { THEME_AUTRE } from '~/utils/themesAfricalive'
import { useUserStore } from '~/stores/user'
import type { VideoAfricaliveAPI } from '~/composables/useVideosAfricalive'

/**
 * Vidéos courtes d'Africalive : des solutions filmées par les membres, relues
 * avant de paraître. `?theme=` filtre, `?publier=1` ouvre le formulaire,
 * `?onglet=moi` montre les siennes avec leur état.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { lister, listerMiennes, supprimer } = useVideosAfricalive()
const { themes, estTheme } = useThemesAfricalive()
const { redirigerVersConnexion } = useAuth()
const nomTerritoire = useNomTerritoire()
const { localeIntl } = useFormatLocale()
const pays = computed(() => [...PAYS_AFRICAINS].sort((a, b) => nomTerritoire(a).localeCompare(nomTerritoire(b), localeIntl.value)))

useHead({ title: () => `${t('africalive.volets.videos')} - Africalive` })
useApercuSocial(() => ({ titre: `Africalive : ${t('africalive.volets.videos')}`, description: t('africalive.videos.sous_titre') }))

const PAR_PAGE = 12
const themeAdresse = estTheme(route.query.theme as string) ? String(route.query.theme) : ''
const filtres = reactive({ recherche: '', theme: route.query.publier ? '' : themeAdresse, pays: '' })
const filtre = computed(() => Boolean(filtres.recherche.trim() || filtres.theme || filtres.pays))

const { data: premiere, status, error, refresh } = await useAsyncData('videos-africalive', () =>
  lister({ ...filtres, recherche: filtres.recherche.trim(), par_page: PAR_PAGE }))

const suite = ref<VideoAfricaliveAPI[]>([])
const page = ref(1)
const suiteEnCours = ref(false)
const videos = computed(() => [...(premiere.value?.data ?? []), ...suite.value])
const total = computed(() => premiere.value?.total ?? 0)

const recharger = async () => {
  page.value = 1
  suite.value = []
  await refresh()
}
const voirPlus = async () => {
  suiteEnCours.value = true
  try {
    const r = await lister({ ...filtres, recherche: filtres.recherche.trim(), par_page: PAR_PAGE, page: page.value + 1 })
    page.value += 1
    suite.value.push(...r.data)
  }
  finally {
    suiteEnCours.value = false
  }
}
let attente: ReturnType<typeof setTimeout> | undefined
watch(() => filtres.recherche, () => {
  clearTimeout(attente)
  attente = setTimeout(recharger, 300)
})
watch([() => filtres.theme, () => filtres.pays], recharger)

// ── Mes vidéos ──
const onglet = computed({
  get: () => (userStore.isAuthenticated && route.query.onglet === 'moi' ? 'moi' : 'toutes'),
  set: v => router.replace({ query: v === 'moi' ? { onglet: 'moi' } : {} }),
})
const miennes = ref<VideoAfricaliveAPI[]>([])
const erreurMiennes = ref(false)
let relance: ReturnType<typeof setTimeout> | undefined
const chargerMiennes = async () => {
  clearTimeout(relance)
  try {
    miennes.value = await listerMiennes()
    erreurMiennes.value = false
    // La conversion dure quelques minutes : l'état se met à jour tout seul.
    if (miennes.value.some(v => v.etat === 'en_attente' && v.traitement === 'en_cours')) {
      relance = setTimeout(chargerMiennes, 15_000)
    }
  }
  catch {
    erreurMiennes.value = true
  }
}
watch(onglet, (o) => { if (o === 'moi') chargerMiennes(); else clearTimeout(relance) })
onBeforeUnmount(() => { clearTimeout(relance); clearTimeout(attente) })

const retirer = async (video: VideoAfricaliveAPI) => {
  if (!confirm(t('africalive.videos.supprimer', { titre: video.titre }))) return
  await supprimer(video.id).catch(() => {})
  await Promise.all([chargerMiennes(), recharger()])
}

// ── Publier ──
const formulaire = ref(false)
const publier = () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion(`/evenements/videos?publier=1${themeAdresse && `&theme=${themeAdresse}`}`)
  formulaire.value = true
}
const apresEnvoi = () => {
  if (onglet.value === 'moi') chargerMiennes()
  else onglet.value = 'moi'
}
onMounted(() => {
  if (route.query.publier) publier()
  if (onglet.value === 'moi') chargerMiennes()
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <AfricansBandeauModule titre="Africalive" :sous-titre="t('africalive.videos.sous_titre')" image="/images/even1.png" />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africalive', vers: '/evenements/liste' }, { libelle: t('africalive.volets.videos') }]">
        <template #centre><AfricaliveVolets /></template>
        <template #action>
          <AfricansBouton icone="fa-solid fa-video" @click="publier">{{ t('africalive.videos.publier') }}</AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <ClientOnly>
        <AfricansOnglets
          v-if="userStore.isAuthenticated"
          v-model="onglet"
          :onglets="[{ valeur: 'toutes', libelle: t('africalive.videos.toutes') }, { valeur: 'moi', libelle: t('africalive.videos.miennes') }]"
        />
      </ClientOnly>

      <template v-if="onglet === 'moi'">
        <p v-if="erreurMiennes" role="alert" class="text-af-live">{{ t('africantives.liste.erreur_titre') }}</p>
        <p v-else-if="!miennes.length" class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center text-af-corps">{{ t('africalive.videos.miennes_vide') }}</p>
        <div v-else class="grid gap-5 sm:grid-cols-2">
          <AfricaliveCarteVideo v-for="v in miennes" :key="v.id" :video="v" miennes @supprimer="retirer(v)" />
        </div>
      </template>

      <template v-else>
        <div v-if="error" class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
          <p class="font-bold">{{ t('africantives.liste.erreur_titre') }}</p>
          <AfricansBouton class="mt-4" variante="secondaire" icone="fa-solid fa-rotate-right" @click="recharger">{{ t('commun.actions.reessayer') }}</AfricansBouton>
        </div>
        <div v-else-if="status === 'pending' && !videos.length" class="grid gap-5 sm:grid-cols-2">
          <div v-for="n in 4" :key="n" class="h-64 animate-pulse rounded-lg bg-af-bordure" />
        </div>
        <template v-else-if="videos.length">
          <p class="text-[14px]/[1.4] text-af-atone tabular-nums" aria-live="polite">{{ t('africalive.videos.nombre', total) }}</p>
          <div class="grid gap-5 sm:grid-cols-2">
            <AfricaliveCarteVideo v-for="v in videos" :key="v.id" :video="v" />
          </div>
          <AfricansBouton v-if="videos.length < total" class="self-center" variante="secondaire" :desactive="suiteEnCours" @click="voirPlus">
            {{ t('commun.actions.voir_plus') }}
          </AfricansBouton>
        </template>
        <div v-else class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center">
          <p class="text-af-corps">{{ t(filtre ? 'africalive.videos.vide_filtre' : 'africalive.videos.vide') }}</p>
          <AfricansBouton class="mt-4" icone="fa-solid fa-video" @click="publier">{{ t('africalive.videos.publier') }}</AfricansBouton>
        </div>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau v-if="onglet === 'toutes'" :titre="t('africantives.liste.filtres')" icone="fa-solid fa-sliders">
        <div class="flex flex-col gap-4">
          <AfricansChamp v-model="filtres.recherche" :libelle="t('africalive.videos.rechercher')" icone="fa-solid fa-magnifying-glass" />
          <AfricansChamp v-model="filtres.theme" :libelle="t('themes.choix.libelle')" type="select">
            <option value="">{{ t('themes.choix.tous') }}</option>
            <option v-for="theme in themes" :key="theme.id" :value="theme.id">{{ theme.nom }}</option>
            <option :value="THEME_AUTRE">{{ t('themes.choix.autre') }}</option>
          </AfricansChamp>
          <AfricansChamp v-model="filtres.pays" :libelle="t('commun.general.territoire')" type="select">
            <option value="">{{ t('africantives.liste.tous_territoires') }}</option>
            <option v-for="p in pays" :key="p" :value="p">{{ nomTerritoire(p) }}</option>
          </AfricansChamp>
        </div>
      </AfricansPanneau>
    </template>

    <AfricalivePublierVideoModale v-model="formulaire" :theme-initial="themeAdresse" @envoyee="apresEnvoi" />
  </NuxtLayout>
</template>
