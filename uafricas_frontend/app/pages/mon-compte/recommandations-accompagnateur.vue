<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('compte.fil.mon_compte'), vers: '/mon-compte/profil' }, { libelle: t('compte.recommandations.fil') }]"
      />
    </template>

    <div class="flex flex-col gap-6">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">{{ t('compte.recommandations.titre') }}</h1>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('compte.recommandations.intro') }}</p>
      </header>
      <!-- Filtres -->
      <div class="bg-af-surface rounded-lg shadow-sm border border-af-bordure p-4 mb-6 flex flex-wrap gap-2">
        <button v-for="f in filtres"
                :key="f.code ?? 'tous'"
                type="button"
                class="px-3 py-1.5 text-sm rounded-full border transition-colors"
                :class="statutFiltre === f.code
                  ? 'bg-af-chocolat text-white border-af-chocolat'
                  : 'bg-af-surface text-af-corps border-af-bordure hover:border-af-chocolat hover:text-af-chocolat'"
                @click="statutFiltre = f.code; page = 1; recharger()">
          {{ t(f.cle) }}
        </button>
      </div>

      <!-- Liste -->
      <div v-if="chargement" class="text-center py-12 text-sm text-af-atone">
        <font-awesome-icon icon="fa-solid fa-spinner" class="animate-spin text-2xl text-af-chocolat mb-3" />
        <p>{{ t('commun.etats.chargement') }}</p>
      </div>
      <div v-else-if="recommandations.length === 0" class="text-center py-12 text-sm text-af-atone bg-af-surface rounded-lg border border-af-bordure">
        <font-awesome-icon icon="fa-regular fa-envelope-open" class="text-4xl text-af-atone-2 mb-3" />
        <p>{{ t('compte.recommandations.vide') }}</p>
      </div>
      <div v-else>
        <AfrolangAccompagnateurRecommandationBanner
          v-for="r in recommandations"
          :key="r.id"
          :recommandation="r"
          @actualisee="recharger" />
      </div>

      <!-- Pagination -->
      <div v-if="totalPages > 1" class="flex items-center justify-center gap-2 mt-6">
        <button type="button"
                :disabled="page <= 1"
                class="px-3 py-1.5 text-xs rounded-md border border-af-bordure disabled:opacity-40 hover:bg-af-fond"
                @click="page = Math.max(1, page - 1); recharger()">
          {{ t('commun.actions.precedent') }}
        </button>
        <span class="text-xs text-af-corps">{{ t('commun.compteurs.page_sur', { page, total: totalPages }) }}</span>
        <button type="button"
                :disabled="page >= totalPages"
                class="px-3 py-1.5 text-xs rounded-md border border-af-bordure disabled:opacity-40 hover:bg-af-fond"
                @click="page = Math.min(totalPages, page + 1); recharger()">
          {{ t('commun.actions.suivant') }}
        </button>
      </div>

      <div v-if="erreur" class="mt-4 text-sm text-af-live bg-af-live/5 border border-af-live/30 rounded-md px-3 py-2">
        {{ erreur }}
      </div>
    </div>

    <template #rail>
      <ComptePanneauNavigation />
    </template>
  </NuxtLayout>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useUserStore } from '~/stores/user'
import {
  useAfrolangAccompagnateur,
  type RecommandationRecueAPI,
} from '~/composables/useAfrolangAccompagnateur'
import type { StatutAccompagnateur } from '~/composables/useAfrolangRessources'

definePageMeta({ layout: false, middleware: 'auth' })
const { t } = useI18n()
useHead({ title: () => t('compte.recommandations.titre_page') })

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const { listerRecommandationsRecues, rafraichirCompteur, chargement, erreur } = useAfrolangAccompagnateur()

const recommandations = ref<RecommandationRecueAPI[]>([])
const page = ref(1)
const totalPages = ref(1)
const statutFiltre = ref<StatutAccompagnateur | null>(null)

/** `cle` : clé de traduction du libellé, traduite à l'affichage. */
const filtres: { code: StatutAccompagnateur | null; cle: string }[] = [
  { code: null, cle: 'commun.general.toutes' },
  { code: 'en_attente', cle: 'commun.etats.en_attente' },
  { code: 'acceptee', cle: 'compte.recommandations.filtres.acceptees' },
  { code: 'refusee', cle: 'compte.recommandations.filtres.refusees' },
  { code: 'retiree', cle: 'compte.recommandations.filtres.retirees' },
]

const recharger = async () => {
  const data = await listerRecommandationsRecues({
    page: page.value,
    par_page: 10,
    statut: statutFiltre.value ?? undefined,
  })
  if (data) {
    recommandations.value = data.data
    totalPages.value = data.total_pages
  }
  await rafraichirCompteur()
}

onMounted(() => {
  if (!userStore.accessToken) {
    redirigerVersConnexion()
    return
  }
  recharger()
})
</script>
