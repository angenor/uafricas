<script setup lang="ts">
import type { Correspondance, CorrespondanceFiltres, EtatCorrespondance } from '~/composables/useRetrouvAmis'

definePageMeta({ layout: false })

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { listerCorrespondances, listerNotifications, toutMarquerLu, chargement } = useRetrouvAmis()
const { t } = useI18n()

// Donnees reactives
const correspondances = ref<Correspondance[]>([])
const total = ref(0)
const nonLues = ref(0)
const page = ref(1)
const parPage = ref(12)
const filtreEtat = ref<string>('')
const filtreAvisId = ref('')
const tri = ref<'score' | 'date'>('score')
const messageSucces = ref('')

// Options de filtre etat (`label` = clé de traduction)
const optionsEtat: { value: string; label: string }[] = [
  { value: '', label: 'amis.etats_avis.tous' },
  { value: 'en_attente', label: 'amis.etats_correspondance.en_attente' },
  { value: 'acceptee_a', label: 'amis.etats_correspondance.acceptee_a' },
  { value: 'acceptee_b', label: 'amis.etats_correspondance.acceptee_b' },
  { value: 'mutuelle', label: 'amis.etats_correspondance.mutuelle' },
  { value: 'declinee', label: 'amis.etats_correspondance.declinee' },
  { value: 'archivee', label: 'amis.etats_correspondance.archivee' },
]

// Nombre total de pages
const totalPages = computed(() => Math.ceil(total.value / parPage.value))

// Chargement des correspondances
const charger = async () => {
  const filtres: CorrespondanceFiltres = {
    page: page.value,
    par_page: parPage.value,
  }
  if (filtreEtat.value) filtres.etat = filtreEtat.value
  if (filtreAvisId.value) filtres.avis_id = filtreAvisId.value

  const res = await listerCorrespondances(filtres)
  if (res) {
    let items = res.correspondances
    // Tri local
    if (tri.value === 'score') {
      items = [...items].sort((a, b) => b.score - a.score)
    } else {
      items = [...items].sort((a, b) => new Date(b.created_at).getTime() - new Date(a.created_at).getTime())
    }
    correspondances.value = items
    total.value = res.total
  }
}

// Chargement des notifications non lues
const chargerNotifications = async () => {
  const res = await listerNotifications({ par_page: 1 })
  if (res) {
    nonLues.value = res.non_lues
  }
}

// Tout marquer comme lu
const onToutMarquerLu = async () => {
  const res = await toutMarquerLu()
  if (res) {
    nonLues.value = 0
    messageSucces.value = t('amis.correspondances.marquees_lues', res.mises_a_jour)
    setTimeout(() => { messageSucces.value = '' }, 3000)
  }
}

// Watchers pour filtres
watch([filtreEtat, filtreAvisId, tri], () => {
  page.value = 1
  charger()
})

watch(page, () => charger())

// Navigation vers detail
// Changement de page
const allerPage = (p: number) => {
  if (p >= 1 && p <= totalPages.value) {
    page.value = p
  }
}

// Chargement initial + polling
let intervalle: ReturnType<typeof setInterval> | null = null

onMounted(async () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  await Promise.all([charger(), chargerNotifications()])
  intervalle = setInterval(() => {
    charger()
    chargerNotifications()
  }, 60000)
})

onUnmounted(() => {
  if (intervalle) clearInterval(intervalle)
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <!-- L'image était hotlinkée sur Unsplash ; le hero local du module
           existait déjà. -->
      <AfricansBandeauModule
        :titre="t('amis.nav.correspondances')"
        :sous-titre="t('amis.correspondances.sous_titre')"
        image="/images/africans/heros/hero-africonnect.jpg"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Africarise', vers: '/africa-culture' },
          { libelle: 'Africonnect', vers: '/retrouve-amis' },
          { libelle: t('amis.nav.correspondances') },
        ]"
      />
    </template>

    <div class="min-w-0">
      <!-- En-tete -->
      <div class="flex items-center justify-between mb-8 gap-4">
        <div class="flex items-center gap-3">
          <span
            v-if="nonLues > 0"
            class="inline-flex items-center justify-center min-w-6 h-6 px-2 bg-af-live/50 text-white text-xs font-bold rounded-full"
          >
            {{ t('amis.correspondances.non_lues', nonLues) }}
          </span>
        </div>
        <button
          v-if="nonLues > 0"
          class="px-4 py-2 text-sm font-medium text-af-chocolat bg-af-chocolat/5 border border-af-chocolat/20 rounded-lg hover:bg-af-chocolat/10 transition-colors cursor-pointer"
          :disabled="chargement"
          @click="onToutMarquerLu"
        >
          <font-awesome-icon :icon="['fas', 'check-double']" class="me-2" />
          {{ t('amis.correspondances.tout_marquer_lu') }}
        </button>
      </div>

      <!-- Message succes -->
      <div
        v-if="messageSucces"
        class="mb-6 p-3 bg-af-vert/5 border border-af-vert/30 text-af-vert text-sm rounded-lg"
      >
        {{ messageSucces }}
      </div>

      <!-- Filtres et tri -->
      <div class="flex flex-col sm:flex-row gap-4 mb-8">
        <select
          v-model="filtreEtat"
          class="px-4 py-2.5 bg-af-surface border border-af-bordure rounded-lg text-sm text-af-corps focus:outline-none focus:ring-2 focus:border-af-chocolat focus:border-af-chocolat"
        >
          <option v-for="opt in optionsEtat" :key="opt.value" :value="opt.value">
            {{ t(opt.label) }}
          </option>
        </select>

        <input
          v-model="filtreAvisId"
          type="text"
          :placeholder="t('amis.correspondances.filtrer_id')"
          class="px-4 py-2.5 bg-af-surface border border-af-bordure rounded-lg text-sm text-af-corps focus:outline-none focus:ring-2 focus:border-af-chocolat focus:border-af-chocolat"
        />

        <div class="flex items-center gap-2 ms-auto">
          <span class="text-sm text-af-atone">{{ t('amis.correspondances.trier_par') }}</span>
          <button
            class="px-3 py-2 text-sm rounded-lg border transition-colors cursor-pointer"
            :class="tri === 'score'
              ? 'bg-af-chocolat text-white border-af-chocolat'
              : 'bg-af-surface text-af-corps border-af-bordure hover:border-af-chocolat'"
            @click="tri = 'score'"
          >
            {{ t('amis.correspondances.score') }}
          </button>
          <button
            class="px-3 py-2 text-sm rounded-lg border transition-colors cursor-pointer"
            :class="tri === 'date'
              ? 'bg-af-chocolat text-white border-af-chocolat'
              : 'bg-af-surface text-af-corps border-af-bordure hover:border-af-chocolat'"
            @click="tri = 'date'"
          >
            {{ t('commun.general.date') }}
          </button>
        </div>
      </div>

      <!-- Chargement -->
      <div v-if="chargement" class="flex justify-center py-20">
        <div class="w-10 h-10 border-4 border-af-chocolat/20 border-t-af-or rounded-full animate-spin" />
      </div>

      <!-- Grille des correspondances -->
      <div
        v-else-if="correspondances.length > 0"
        class="flex flex-col gap-4"
      >
        <RetrouveAmisCorrespondanceCard
          v-for="corr in correspondances"
          :key="corr.id"
          :correspondance="corr"
        />
      </div>

      <!-- Etat vide -->
      <div
        v-else
        class="text-center py-20 bg-af-surface rounded-lg border border-af-bordure"
      >
        <font-awesome-icon :icon="['fas', 'users-slash']" class="text-4xl text-af-atone-2 mb-4" />
        <p class="text-af-atone text-lg mb-2">{{ t('amis.correspondances.aucune') }}</p>
        <p class="text-af-atone-2 text-sm">
          {{ t('amis.correspondances.aucune_texte') }}
        </p>
      </div>

      <!-- Pagination -->
      <div
        v-if="totalPages > 1"
        class="flex items-center justify-center gap-2 mt-10"
      >
        <button
          class="px-3 py-2 text-sm rounded-lg border border-af-bordure bg-af-surface text-af-corps hover:bg-af-fond transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
          :disabled="page <= 1"
          :aria-label="t('commun.actions.precedent')"
          @click="allerPage(page - 1)"
        >
          <font-awesome-icon :icon="['fas', 'chevron-left']" />
        </button>

        <template v-for="p in totalPages" :key="p">
          <button
            v-if="p === 1 || p === totalPages || (p >= page - 1 && p <= page + 1)"
            class="px-3.5 py-2 text-sm rounded-lg border transition-colors cursor-pointer"
            :class="p === page
              ? 'bg-af-chocolat text-white border-af-chocolat'
              : 'bg-af-surface text-af-corps border-af-bordure hover:bg-af-fond'"
            @click="allerPage(p)"
          >
            {{ p }}
          </button>
          <span
            v-else-if="p === page - 2 || p === page + 2"
            class="px-1 text-af-atone-2"
          >...</span>
        </template>

        <button
          class="px-3 py-2 text-sm rounded-lg border border-af-bordure bg-af-surface text-af-corps hover:bg-af-fond transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
          :disabled="page >= totalPages"
          :aria-label="t('commun.actions.suivant')"
          @click="allerPage(page + 1)"
        >
          <font-awesome-icon :icon="['fas', 'chevron-right']" />
        </button>
      </div>
    </div>

    <template #rail>
      <RetrouveAmisSideBar />
    </template>
  </NuxtLayout>
</template>
