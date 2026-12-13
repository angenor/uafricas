<template>
  <div
    class="min-h-screen w-screen bg-font-login bg-cover bg-center relative flex items-center justify-center"
  >
    <div class="absolute inset-0 bg-black/30"></div>

    <div
      class="relative z-10 w-full max-w-md mx-4"
      data-aos="fade-up"
      data-aos-duration="1200"
    >
      <div
        class=" bg-white/95 rounded-lg shadow-md border border-white/20 overflow-hidden"
      >
        <!-- Header -->
        <div
          class="p-6 text-center relative overflow-hidden bg-black/50"
        >
          <div
            class="absolute inset-0 bg-custom-green/10"
          ></div>
          <div class="relative z-10">
            <NuxtLink
              to="/"
              class="inline-block transform transition-transform duration-300"
            >
              <img
                class="h-14 mx-auto filter"
                src="/logos/logo_uafracas.png"
                alt="AfricanS"
              />
            </NuxtLink>
            <h1 class="text-white text-xl font-bold mt-3 tracking-wide">
              {{ t('auth.verification.titre') }}
            </h1>
          </div>
        </div>

        <!-- Contenu -->
        <div class="p-8 text-center">
          <!-- Etat : Chargement -->
          <div v-if="etat === 'chargement'">
            <div class="mx-auto w-20 h-20 rounded-full flex items-center justify-center mb-6 bg-custom-green/10">
              <svg class="animate-spin w-10 h-10 text-custom-green" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
            </div>
            <p class="text-af-corps text-base mb-2">{{ t('auth.verification.en_cours') }}</p>
            <p class="text-af-atone text-sm">{{ t('auth.verification.patienter') }}</p>
          </div>

          <!-- Etat : Succes -->
          <div v-else-if="etat === 'succes'">
            <div class="mx-auto w-20 h-20 bg-af-vert/10 rounded-full flex items-center justify-center mb-6">
              <svg class="w-10 h-10 text-af-vert" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
              </svg>
            </div>
            <h2 class="text-xl font-bold text-af-encre mb-2">{{ t('auth.verification.succes_titre') }}</h2>
            <p class="text-af-corps text-sm mb-6">
              {{ t('auth.verification.succes_texte') }}
            </p>
            <div class="bg-af-vert/10 border border-af-vert/30 text-af-vert px-4 py-3 rounded-lg text-sm">
              <div class="flex items-center justify-center">
                <svg class="h-4 w-4 me-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
                </svg>
                {{ t('auth.verification.redirection', { n: compteurRedirection }) }}
              </div>
            </div>
          </div>

          <!-- Etat : Erreur -->
          <div v-else-if="etat === 'erreur'">
            <div class="mx-auto w-20 h-20 bg-af-faux/10 rounded-full flex items-center justify-center mb-6">
              <svg class="w-10 h-10 text-af-faux" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
              </svg>
            </div>
            <h2 class="text-xl font-bold text-af-encre mb-2">{{ t('auth.verification.echec') }}</h2>
            <p class="text-af-faux text-sm mb-6">{{ messageErreur }}</p>

            <!-- Renvoyer un nouveau lien -->
            <div class="space-y-4">
              <div class="space-y-2">
                <label class="text-sm font-medium text-af-corps block">{{ t('auth.verification.votre_email') }}</label>
                <input
                  v-model="emailRenvoi"
                  type="email"
                  class="w-full px-4 py-3 border border-af-bordure rounded-lg focus:ring-2 focus:ring-custom-green focus:border-transparent transition-all duration-300 bg-af-fond hover:bg-af-surface"
                  :placeholder="t('auth.champs.email_placeholder')"
                />
              </div>

              <!-- Message de succes apres renvoi -->
              <div
                v-if="renvoyeOk"
                class="bg-af-vert/10 border border-af-vert/30 text-af-vert px-4 py-3 rounded-lg text-sm"
              >
                <div class="flex items-center justify-center">
                  <svg class="h-4 w-4 me-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
                  </svg>
                  {{ t('auth.verification.nouvel_email') }}
                </div>
              </div>

              <!-- Message d'erreur renvoi -->
              <div
                v-if="erreurRenvoi"
                class="bg-af-faux/10 border border-af-faux/30 text-af-faux px-4 py-3 rounded-lg text-sm"
              >
                {{ erreurRenvoi }}
              </div>

              <button
                type="button"
                class="w-full text-white font-semibold py-3 px-6 rounded-lg hover:shadow-md transform transition-all duration-300 disabled:opacity-50 disabled:cursor-not-allowed disabled:transform-none focus:outline-hidden focus:ring-2 focus:ring-custom-green focus:ring-offset-1 bg-custom-chocolat"
                :disabled="loadingRenvoi || !emailRenvoi || compteurRenvoi > 0"
                @click="handleRenvoyer"
              >
                <div class="flex items-center justify-center">
                  <svg
                    v-if="loadingRenvoi"
                    class="animate-spin -ms-1 me-3 h-5 w-5 text-white"
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
                  </svg>
                  <span v-if="loadingRenvoi">{{ t('commun.etats.envoi') }}</span>
                  <span v-else-if="compteurRenvoi > 0">{{ t('auth.verification.renvoyer_dans', { n: compteurRenvoi }) }}</span>
                  <span v-else>{{ t('auth.verification.renvoyer_lien') }}</span>
                </div>
              </button>
            </div>
          </div>

          <!-- Lien retour connexion -->
          <div class="mt-6 text-sm text-af-corps">
            <NuxtLink
              to="/login"
              class="text-custom-green hover:text-custom-chocolat font-semibold transition-colors duration-300 hover:underline"
            >
              {{ t('auth.verification.retour_connexion') }}
            </NuxtLink>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
definePageMeta({
  layout: 'auth',
})

const { t } = useI18n()

useHead({
  title: () => t('auth.verification.titre_page'),
})

useAOS()

const route = useRoute()
const router = useRouter()
const { verifierEmail, renvoyerVerification, loading } = useAuth()

const etat = ref<'chargement' | 'succes' | 'erreur'>('chargement')
const messageErreur = ref('')
const compteurRedirection = ref(3)

// Renvoi
const emailRenvoi = ref('')
const renvoyeOk = ref(false)
const erreurRenvoi = ref<string | null>(null)
const loadingRenvoi = ref(false)
const compteurRenvoi = ref(0)

// Verifier le token au chargement
onMounted(async () => {
  const token = route.query.token as string

  if (!token) {
    etat.value = 'erreur'
    messageErreur.value = t('auth.verification.aucun_token')
    return
  }

  try {
    await verifierEmail(token)
    etat.value = 'succes'

    // Cible de redirection : ?redirect=<page interne> si present et valide, sinon accueil
    const redirect = route.query.redirect
    const cible
      = typeof redirect === 'string' && redirect.startsWith('/') && !redirect.startsWith('//')
        ? redirect
        : '/'

    // Redirection automatique apres 3 secondes
    const interval = setInterval(() => {
      compteurRedirection.value--
      if (compteurRedirection.value <= 0) {
        clearInterval(interval)
        router.push(cible)
      }
    }, 1000)
  }
  catch (err: any) {
    etat.value = 'erreur'
    messageErreur.value = err?.data?.error || err?.message || t('auth.erreurs.token_invalide')
  }
})

const handleRenvoyer = async () => {
  if (!emailRenvoi.value || compteurRenvoi.value > 0) return
  renvoyeOk.value = false
  erreurRenvoi.value = null
  loadingRenvoi.value = true

  try {
    await renvoyerVerification(emailRenvoi.value)
    renvoyeOk.value = true
    compteurRenvoi.value = 60
    const interval = setInterval(() => {
      compteurRenvoi.value--
      if (compteurRenvoi.value <= 0) clearInterval(interval)
    }, 1000)
  }
  catch (err: any) {
    erreurRenvoi.value = err?.data?.error || err?.message || t('auth.erreurs.renvoi')
  }
  finally {
    loadingRenvoi.value = false
  }
}
</script>

<style scoped>
.bg-font-login {
  background-image: url('/images/font_login.jpg');
  background-attachment: fixed;
}


@media (max-width: 768px) {
  .bg-font-login {
    background-attachment: scroll;
  }
}
</style>
