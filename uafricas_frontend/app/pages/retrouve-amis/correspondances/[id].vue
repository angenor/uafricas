<script setup lang="ts">
import type { CorrespondanceDetail, CoordonneesChoix, MotifSignalement } from '~/composables/useRetrouvAmis'

definePageMeta({ layout: false })

const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const route = useRoute()
const { detailCorrespondance, accepterCorrespondance, refuserCorrespondance, signalerAvis, chargement, erreur } = useRetrouvAmis()
const { t } = useI18n()

const correspondance = ref<CorrespondanceDetail | null>(null)
const erreurPage = ref<'not_found' | 'forbidden' | null>(null)
const messageSucces = ref('')

// Chargement du detail
const charger = async () => {
  erreurPage.value = null
  const id = route.params.id as string

  try {
    const res = await detailCorrespondance(id)
    if (res) {
      correspondance.value = res
    } else {
      erreurPage.value = 'not_found'
    }
  } catch (e: any) {
    const status = e?.response?.status || e?.statusCode
    if (status === 403) {
      erreurPage.value = 'forbidden'
      navigateTo('/retrouve-amis/correspondances')
    } else if (status === 404) {
      erreurPage.value = 'not_found'
    } else {
      erreurPage.value = 'not_found'
    }
  }
}

// Accepter la correspondance
const onAccepter = async (id: string, coordonnees: CoordonneesChoix) => {
  const res = await accepterCorrespondance(id, coordonnees)
  if (res) {
    messageSucces.value = t('amis.correspondance_page.acceptee')
    setTimeout(() => { messageSucces.value = '' }, 4000)
    await charger()
  }
}

// Refuser la correspondance
const onRefuser = async (id: string) => {
  const confirmer = window.confirm(
    t('amis.correspondance_page.confirmer_refus')
  )
  if (!confirmer) return

  const res = await refuserCorrespondance(id)
  if (res) {
    navigateTo('/retrouve-amis/correspondances')
  }
}

// Signaler l'avis
const onSignaler = async (avisId: string, motif: MotifSignalement, description: string) => {
  const res = await signalerAvis(avisId, { motif, description: description || undefined })
  if (res) {
    messageSucces.value = t('amis.correspondance_page.signalement_envoye')
    setTimeout(() => { messageSucces.value = '' }, 4000)
  }
}

onMounted(() => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }
  charger()
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #bandeau>
      <!-- L'image était hotlinkée sur Unsplash ; le hero local du module
           existait déjà. -->
      <AfricansBandeauModule
        :titre="t('amis.correspondance_page.titre')"
        :sous-titre="t('amis.correspondance_page.sous_titre')"
        image="/images/africans/heros/hero-africonnect.jpg"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Africarise', vers: '/africa-culture' },
          { libelle: 'Africonnect', vers: '/retrouve-amis' },
          { libelle: t('amis.correspondance_page.titre') },
        ]"
      />
    </template>

    <div class="min-w-0">
      <!-- Retour -->
      <button
        class="flex items-center gap-2 text-sm text-af-atone hover:text-af-chocolat transition-colors mb-6 cursor-pointer"
        @click="navigateTo('/retrouve-amis/correspondances')"
      >
        <font-awesome-icon :icon="['fas', 'arrow-left']" />
        {{ t('amis.correspondance_page.retour') }}
      </button>

      <!-- Message succes -->
      <div
        v-if="messageSucces"
        class="mb-6 p-4 bg-af-vert/5 border border-af-vert/30 text-af-vert text-sm rounded-lg"
      >
        <font-awesome-icon :icon="['fas', 'check-circle']" class="me-2" />
        {{ messageSucces }}
      </div>

      <!-- Message erreur -->
      <div
        v-if="erreur"
        class="mb-6 p-4 bg-af-live/5 border border-af-live/30 text-af-live text-sm rounded-lg"
      >
        <font-awesome-icon :icon="['fas', 'exclamation-triangle']" class="me-2" />
        {{ erreur }}
      </div>

      <!-- Chargement -->
      <div v-if="chargement && !correspondance" class="flex flex-col items-center justify-center py-24">
        <div class="w-12 h-12 border-4 border-af-chocolat/20 border-t-af-or rounded-full animate-spin mb-4" />
        <p class="text-af-atone text-sm">{{ t('amis.correspondance_page.chargement') }}</p>
      </div>

      <!-- Non trouvee -->
      <div
        v-else-if="erreurPage === 'not_found'"
        class="text-center py-24 bg-af-surface rounded-lg border border-af-bordure"
      >
        <font-awesome-icon :icon="['fas', 'circle-question']" class="text-5xl text-af-atone-2 mb-4" />
        <p class="text-af-corps text-lg mb-2">{{ t('amis.erreurs.correspondance_non_trouvee') }}</p>
        <p class="text-af-atone-2 text-sm mb-6">
          {{ t('amis.correspondance_page.introuvable_texte') }}
        </p>
        <button
          class="px-6 py-2.5 bg-af-chocolat text-white font-medium rounded-lg hover:opacity-90 transition-colors cursor-pointer"
          @click="navigateTo('/retrouve-amis/correspondances')"
        >
          {{ t('amis.correspondance_page.retour') }}
        </button>
      </div>

      <!-- Detail -->
      <RetrouveAmisCorrespondanceDetail
        v-else-if="correspondance"
        :correspondance="correspondance"
        @accepter="onAccepter"
        @refuser="onRefuser"
        @signaler="onSignaler"
      />
    </div>

    <template #rail>
      <RetrouveAmisSideBar />
    </template>
  </NuxtLayout>
</template>
