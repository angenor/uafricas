<script setup lang="ts">
import { useUserStore } from '~/stores/user'

/**
 * Lexique collaboratif d'Afrolang : chercher un mot ou une signification, et en
 * proposer. Les filtres vivent dans l'adresse (`?q=`, `?langue=`, `?page=`) ;
 * `?onglet=moi` ouvre les propositions du membre (lien des notifications).
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { lister, listerLanguesPresentes } = useLexique()

useHead({ title: () => `${t('afrolang.lexique.titre')} - AfricanS` })
useSeoMeta({ description: () => t('afrolang.lexique.intro') })

const texte = (v: unknown) => (typeof v === 'string' ? v.trim() : '')
const recherche = computed(() => texte(route.query.q))
const langue = computed(() => texte(route.query.langue))
const page = computed(() => Math.max(1, Math.trunc(Number(route.query.page)) || 1))

// La session n'est connue que du navigateur : l'onglet attend le montage, pour
// que le premier rendu soit celui du serveur.
const monte = ref(false)
onMounted(() => { monte.value = true })
const connecte = computed(() => monte.value && userStore.isAuthenticated)
const surMesMots = computed(() => connecte.value && route.query.onglet === 'moi')

const aller = (changement: Record<string, string | undefined>, remplacer = false) => {
  const query = { ...route.query, page: undefined, ...changement }
  return remplacer ? router.replace({ query }) : router.push({ query })
}

const { data, error, status, refresh } = await useAsyncData(
  () => `lexique:${recherche.value}:${langue.value}:${page.value}`,
  () => lister({
    recherche: recherche.value || undefined,
    langue: langue.value || undefined,
    page: page.value,
    par_page: 20,
  }),
)
const { data: languesPresentes } = await useAsyncData('lexique:langues', listerLanguesPresentes, { default: () => [] })

// ── Recherche, à la frappe ─────────────────────────────────
const saisie = ref(recherche.value)
let minuterie: ReturnType<typeof setTimeout> | undefined
watch(saisie, (v) => {
  clearTimeout(minuterie)
  minuterie = setTimeout(() => {
    if (v.trim() !== recherche.value) aller({ q: v.trim() || undefined }, true)
  }, 300)
})
watch(recherche, (v) => { if (v !== saisie.value.trim()) saisie.value = v })
onBeforeUnmount(() => clearTimeout(minuterie))

const filtre = computed(() => !!(recherche.value || langue.value))
const effacerFiltres = () => {
  clearTimeout(minuterie)
  saisie.value = ''
  aller({ q: undefined, langue: undefined })
}
const allerPage = (n: number) => {
  aller({ page: n > 1 ? String(n) : undefined })
  window.scrollTo({ top: 0 })
}

// ── Proposer ───────────────────────────────────────────────
const propositionOuverte = ref(false)
const envoyes = ref(0)
const mesMots = ref<{ recharger: () => void } | null>(null)

const ouvrirProposition = () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  propositionOuverte.value = true
}
// Venu du fil (« Plus ») avec `?proposer=1` : le formulaire s'ouvre d'emblée.
useOuvrirDepuisAdresse(ouvrirProposition)
const apresEnvoi = async (nombre: number) => {
  envoyes.value = nombre
  if (surMesMots.value) mesMots.value?.recharger()
  else await aller({ onglet: 'moi' })
}
const changerOnglet = (valeur: string) => {
  envoyes.value = 0
  aller({ onglet: valeur === 'moi' ? 'moi' : undefined })
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Afrolang', vers: '/afrolang' }, { libelle: t('afrolang.lexique.lien') }]">
        <template #action>
          <AfricansBouton icone="fa-solid fa-plus" @click="ouvrirProposition">
            {{ t('afrolang.lexique.proposer') }}
          </AfricansBouton>
        </template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <header class="flex flex-col gap-2">
        <h1 class="text-[28px]/[1.15] text-af-encre sm:text-[36px]/[1.15]">{{ t('afrolang.lexique.titre') }}</h1>
        <p class="max-w-2xl text-[16px]/[1.5] text-af-corps">{{ t('afrolang.lexique.intro') }}</p>
      </header>

      <AfricansOnglets
        v-if="connecte"
        :model-value="surMesMots ? 'moi' : 'lexique'"
        :onglets="[
          { valeur: 'lexique', libelle: t('afrolang.lexique.lien') },
          { valeur: 'moi', libelle: t('afrolang.proposer.onglet_mes_propositions') },
        ]"
        @update:model-value="changerOnglet"
      />

      <template v-if="surMesMots">
        <p v-if="envoyes" role="status" class="flex items-start gap-2 text-[16px]/[1.5] text-af-encre">
          <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-1 text-af-vert" />
          {{ t('afrolang.lexique.envoyes', { n: envoyes }, envoyes) }}
        </p>
        <AfrolangLexiqueMesMots ref="mesMots" />
      </template>

      <template v-else>
        <div v-if="error" role="alert" class="flex flex-wrap items-center gap-4 py-8 text-[16px]/[1.5] text-af-corps">
          {{ t('commun.etats.erreur_chargement') }}
          <AfricansBouton variante="secondaire" icone="fa-solid fa-rotate-right" @click="refresh()">
            {{ t('commun.actions.reessayer') }}
          </AfricansBouton>
        </div>

        <template v-else-if="data?.total">
          <!-- Une page de dictionnaire : la signification en vedette, une ligne par langue. -->
          <div
            class="divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface px-5 transition-opacity sm:px-6"
            :class="status === 'pending' && 'opacity-60'"
          >
            <article v-for="entree in data.data" :key="entree.mots[0]?.id" class="py-5">
              <h2 class="text-[22px]/[1.2] text-af-encre"><bdi>{{ entree.signification }}</bdi></h2>
              <dl class="mt-3 flex flex-col gap-3">
                <div v-for="m in entree.mots" :key="m.id" class="grid grid-cols-[6.5rem_minmax(0,1fr)] gap-x-4 sm:grid-cols-[9rem_minmax(0,1fr)]">
                  <dt class="text-[14px]/[1.7] text-af-atone [overflow-wrap:anywhere]">{{ m.langue }}</dt>
                  <dd class="min-w-0 text-[16px]/[1.5] text-af-corps [overflow-wrap:anywhere]">
                    <bdi class="font-bold text-af-encre">{{ m.mot }}</bdi>
                    {{ ' ' }}<bdi v-if="m.prononciation" class="text-af-atone">[{{ m.prononciation }}]</bdi>
                    <span v-if="m.exemple" class="block text-[14px]/[1.5] italic"><bdi>{{ m.exemple }}</bdi></span>
                  </dd>
                </div>
              </dl>
            </article>
          </div>
          <AfrolangLexiquePagination :page="data.page" :total="data.total_pages" @aller="allerPage" />
        </template>

        <div v-else class="flex flex-col items-start gap-4 py-8">
          <p class="text-[18px]/[1.4] text-af-encre">
            {{ filtre ? t('afrolang.lexique.vide_filtre') : t('afrolang.lexique.vide_titre') }}
          </p>
          <div class="flex flex-wrap gap-3">
            <AfricansBouton v-if="filtre" variante="secondaire" @click="effacerFiltres">
              {{ t('commun.actions.reinitialiser') }}
            </AfricansBouton>
            <AfricansBouton variante="secondaire" icone="fa-solid fa-plus" @click="ouvrirProposition">
              {{ t('afrolang.lexique.proposer') }}
            </AfricansBouton>
          </div>
        </div>
      </template>
    </div>

    <template v-if="!surMesMots" #filtres>
      <AfricansRecherche v-model="saisie" :placeholder="t('afrolang.lexique.recherche_placeholder')" />
      <AfricansPanneau
        v-if="languesPresentes.length"
        :titre="t('afrolang.filtres.titre')"
        icone="fa-solid fa-sliders"
        en-ligne-sous-xl
      >
        <div class="flex flex-wrap items-center gap-3 xl:flex-col xl:items-stretch">
          <AfricansChamp
            :model-value="langue"
            :libelle="t('commun.general.langue')"
            type="select"
            libelle-discret
            class="max-xl:w-56"
            @update:model-value="aller({ langue: $event || undefined })"
          >
            <option value="">{{ t('afrolang.filtres.toutes_langues') }}</option>
            <option v-for="l in languesPresentes" :key="l.langue" :value="l.langue">{{ l.langue }} ({{ l.nombre }})</option>
          </AfricansChamp>
          <p v-if="data" class="text-[12px]/[1.4] text-af-atone" aria-live="polite">
            {{ t('afrolang.lexique.nombre', { n: data.total }, data.total) }}
          </p>
        </div>
      </AfricansPanneau>
    </template>

    <template #rail>
      <JeuPanneauActivites module="afrolang" />
    </template>

    <AfrolangLexiqueProposerModale v-model="propositionOuverte" @envoye="apresEnvoi" />
  </NuxtLayout>
</template>
