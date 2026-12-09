<template>
  <!-- Mode visioconférence (token obtenu) -->
  <AfrolangRoom
    v-if="tokenData && session"
    :token="tokenData.token"
    :room-name="tokenData.room_name"
    :livekit-url="tokenData.livekit_url"
    :session="session"
    :est-moderateur="tokenData.is_moderator"
    :salle-id="salleParenteId"
    :salle-nom="salleParenteNom"
    :sous-titre="sallePriveeTitre"
    @quitter="handleQuitterVisio"
    @terminer="handleTerminerVisio"
  />

  <!-- Mode chargement / erreur -->
  <div v-else class="min-h-screen bg-linear-to-br from-slate-50 to-slate-100">
    <div v-if="loading" class="min-h-screen flex items-center justify-center">
      <div class="text-center">
        <div class="animate-spin rounded-full h-12 w-12 border-4 border-amber-500 border-t-transparent mx-auto mb-4" />
        <p class="text-gray-500">{{ $t('afrolang.page_privee.connexion') }}</p>
      </div>
    </div>

    <div v-else-if="erreur" class="min-h-screen flex items-center justify-center px-4">
      <div class="text-center max-w-md">
        <font-awesome-icon :icon="['fas', 'circle-exclamation']" class="w-20 h-20 text-red-300 mx-auto mb-4" />
        <h1 class="text-2xl font-bold text-gray-800 mb-2">{{ $t('afrolang.page_privee.indisponible') }}</h1>
        <p class="text-gray-500 mb-6">{{ erreur }}</p>
        <NuxtLink
          to="/afrolang"
          class="inline-flex items-center gap-2 px-6 py-3 bg-amber-500 text-white font-medium rounded-xl hover:bg-amber-600 transition-colors"
        >
          <font-awesome-icon :icon="['fas', 'arrow-left']" class="w-4 h-4" />
          {{ $t('afrolang.page_session.retour_salles') }}
        </NuxtLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import {
  useAfrolang,
  type SessionDetailAPI,
  type TokenResponse,
} from '~/composables/useAfrolang'
import { useUserStore } from '~/stores/user'

const route = useRoute()
const router = useRouter()
const userStore = useUserStore()
const { redirigerVersConnexion } = useAuth()
const {
  demarrerOuRejoindreSallePrivee,
  recupererAccesJeton,
  obtenirSession,
  obtenirSallePrivee,
  obtenirSalle,
  quitterSession,
  terminerSession,
} = useAfrolang()

const sallePriveeId = computed(() => String(route.params.id))

const loading = ref(true)
const erreur = ref<string | null>(null)
const session = ref<SessionDetailAPI | null>(null)
const tokenData = ref<TokenResponse | null>(null)
const salleParenteId = ref<string | null>(null)
const salleParenteNom = ref<string | null>(null)
const sallePriveeTitre = ref<string | null>(null)

const { t } = useI18n()
useHead({ title: () => t('afrolang.page_privee.titre_page') })

const handleQuitterVisio = async () => {
  if (session.value) {
    await quitterSession(session.value.id)
  }
  tokenData.value = null
  router.push('/afrolang')
}

const handleTerminerVisio = async () => {
  if (session.value) {
    await terminerSession(session.value.id)
  }
  tokenData.value = null
  router.push('/afrolang')
}

onMounted(async () => {
  if (!userStore.isAuthenticated) {
    redirigerVersConnexion()
    return
  }

  const jeton = recupererAccesJeton(sallePriveeId.value)
  if (!jeton) {
    erreur.value = t('afrolang.page_privee.acces_non_autorise')
    loading.value = false
    return
  }

  const resultat = await demarrerOuRejoindreSallePrivee(sallePriveeId.value, jeton.jeton)
  if (!resultat) {
    erreur.value = t('afrolang.page_privee.impossible_rejoindre')
    loading.value = false
    return
  }
  if ('erreur' in resultat) {
    erreur.value = resultat.erreur === 'archivee'
      ? t('afrolang.page_privee.archivee')
      : t('afrolang.page_privee.erreur_connexion')
    loading.value = false
    return
  }

  const detail = await obtenirSession(resultat.session_id)
  if (!detail) {
    erreur.value = t('afrolang.page_privee.session_introuvable')
    loading.value = false
    return
  }
  session.value = detail

  // Récupérer la salle publique parente pour activer le panneau « Ressources contribuées »
  // (feature 001-ressources-fermeture-session, US1) et afficher le nom dans le header.
  const sp = await obtenirSallePrivee(sallePriveeId.value)
  salleParenteId.value = sp?.salle_id ?? null
  sallePriveeTitre.value = sp?.titre ?? null
  if (salleParenteId.value) {
    obtenirSalle(salleParenteId.value).then((s) => {
      salleParenteNom.value = s?.titre ?? null
    })
  }

  tokenData.value = {
    token: resultat.livekit_token,
    room_name: `afrolang-privee-${resultat.session_id}`,
    livekit_url: resultat.livekit_url,
    is_moderator: resultat.moderateur_id === userStore.user?.id,
  }
  loading.value = false
})
</script>
