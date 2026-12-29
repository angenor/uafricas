// Composable pour l'authentification - connecte au backend API
import { useUserStore } from '~/stores/user'
import type { Utilisateur } from '~/stores/user'
import { CLE_PROPOSER_JEU } from '~/utils/proposerJeu'

/** Reponse API standardisee */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

/** Reponse d'authentification du backend */
interface AuthApiResponse {
  utilisateur: Utilisateur
  access_token: string
  refresh_token: string
}

/** Reponse d'inscription (sans tokens) */
interface InscriptionApiResponse {
  message: string
  email: string
}

/** Donnees du formulaire d'inscription */
export interface InscriptionForm {
  nom: string
  prenom: string
  email: string
  mot_de_passe: string
  confirmation_mot_de_passe: string
}

export const useAuth = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  // `useAuth` sert aussi dans des middlewares et plugins, où `useI18n()` est
  // interdit : on passe par le `$t` global (globalInjection), capté ici tant
  // que le contexte Nuxt existe (il ne survit pas à un `await`).
  const nuxtApp = useNuxtApp()
  const t = (cle: string): string => {
    const tGlobal = (nuxtApp.vueApp.config.globalProperties as { $t?: (c: string) => string }).$t
    return tGlobal ? tGlobal(cle) : cle
  }
  const loading = ref(false)
  const error = ref<string | null>(null)

  // ── Inscription ────────────────────────────────────
  const register = async (form: InscriptionForm): Promise<string> => {
    loading.value = true
    error.value = null

    try {
      const reponse = await $fetch<ApiResponse<InscriptionApiResponse>>(
        `${apiBase}/api/auth/inscription`,
        {
          method: 'POST',
          body: form,
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('auth.erreurs.inscription'))
      }

      // Retourner l'email pour la page de confirmation
      return reponse.data.email
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('auth.erreurs.reseau')
      error.value = message
      throw e
    }
    finally {
      loading.value = false
    }
  }

  // ── Verification email ───────────────────────────────
  const verifierEmail = async (token: string) => {
    loading.value = true
    error.value = null

    try {
      const reponse = await $fetch<ApiResponse<AuthApiResponse>>(
        `${apiBase}/api/auth/verifier-email`,
        {
          method: 'POST',
          body: { token },
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('auth.erreurs.verification'))
      }

      const { utilisateur, access_token, refresh_token } = reponse.data
      userStore.setAuth(utilisateur, access_token, refresh_token)
      return utilisateur
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('auth.erreurs.token_invalide')
      error.value = message
      throw e
    }
    finally {
      loading.value = false
    }
  }

  // ── Renvoyer email de verification ───────────────────
  const renvoyerVerification = async (email: string): Promise<string> => {
    loading.value = true
    error.value = null

    try {
      const reponse = await $fetch<ApiResponse<{ message: string }>>(
        `${apiBase}/api/auth/renvoyer-verification`,
        {
          method: 'POST',
          body: { email },
        },
      )

      if (!reponse.success) {
        throw new Error(reponse.error || t('auth.erreurs.renvoi'))
      }

      return reponse.data?.message || t('auth.erreurs.email_envoye')
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('auth.erreurs.reseau')
      error.value = message
      throw e
    }
    finally {
      loading.value = false
    }
  }

  // ── Connexion ──────────────────────────────────────
  const login = async (email: string, password: string) => {
    loading.value = true
    error.value = null

    try {
      const reponse = await $fetch<ApiResponse<AuthApiResponse>>(
        `${apiBase}/api/auth/connexion`,
        {
          method: 'POST',
          body: { email, mot_de_passe: password },
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('auth.erreurs.connexion'))
      }

      const { utilisateur, access_token, refresh_token } = reponse.data
      userStore.setAuth(utilisateur, access_token, refresh_token)
      // « Tu veux jouer ? » : proposé une fois sur la page où la connexion mène.
      if (import.meta.client) sessionStorage.setItem(CLE_PROPOSER_JEU, '1')
      return utilisateur
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('auth.erreurs.connexion')
      error.value = message
      throw e
    }
    finally {
      loading.value = false
    }
  }

  // ── Deconnexion ────────────────────────────────────
  const logout = async () => {
    loading.value = true
    error.value = null

    try {
      if (userStore.refreshToken) {
        await $fetch<ApiResponse<null>>(
          `${apiBase}/api/auth/deconnexion`,
          {
            method: 'POST',
            body: { refresh_token: userStore.refreshToken },
          },
        ).catch(() => {}) // Silencieux - l'utilisateur se deconnecte quoi qu'il arrive
      }
      userStore.clearUser()
    }
    finally {
      loading.value = false
    }
  }

  // ── Rafraichir le token ────────────────────────────
  const refreshAccessToken = async (): Promise<boolean> => {
    const refreshToken = userStore.refreshToken || userStore.loadRefreshToken()
    if (!refreshToken) return false

    try {
      const reponse = await $fetch<ApiResponse<AuthApiResponse>>(
        `${apiBase}/api/auth/rafraichir`,
        {
          method: 'POST',
          body: { refresh_token: refreshToken },
        },
      )

      if (!reponse.success || !reponse.data) return false

      const { utilisateur, access_token, refresh_token: newRefreshToken } = reponse.data
      userStore.setAuth(utilisateur, access_token, newRefreshToken)
      return true
    }
    catch (e) {
      // Sans réseau, la session n'est pas finie : seul un refus du serveur la ferme.
      if ((e as { status?: number })?.status) userStore.clearUser()
      return false
    }
  }

  // ── Initialiser la session au reload ───────────────
  const initAuth = async () => {
    const refreshToken = userStore.loadRefreshToken()
    if (refreshToken && !userStore.isAuthenticated) {
      await refreshAccessToken()
    }
  }

  // ── Google login (placeholder) ─────────────────────
  const loginWithGoogle = async () => {
    error.value = t('auth.erreurs.google_indisponible')
    throw new Error(error.value)
  }

  // ── Verifier un role ───────────────────────────────
  const hasRole = (role: string): boolean => {
    return userStore.user?.roles?.includes(role) || false
  }

  // ── Rediriger vers la connexion en conservant la page cible ──
  // Ajoute automatiquement ?redirect=<page courante> pour revenir sur la
  // page d'origine apres authentification. Passer `cible` pour forcer une
  // destination differente de la page courante.
  const redirigerVersConnexion = (cible?: string) => {
    const router = useRouter()
    const chemin = cible || router.currentRoute.value.fullPath
    const query
      = typeof chemin === 'string' && chemin.startsWith('/') && !chemin.startsWith('//')
        ? { redirect: chemin }
        : undefined
    return navigateTo({ path: '/login', query })
  }

  return {
    // Etat
    loading: readonly(loading),
    error: readonly(error),

    // Getters du store
    isAuthenticated: computed(() => userStore.isAuthenticated),
    user: computed(() => userStore.user),
    fullName: computed(() => userStore.fullName),
    displayName: computed(() => userStore.displayName),
    isValidated: computed(() => userStore.isValidated),
    isAdmin: computed(() => userStore.isAdmin),
    accesAdmin: computed(() => userStore.accesAdmin),

    // Actions
    register,
    verifierEmail,
    renvoyerVerification,
    login,
    loginWithGoogle,
    logout,
    refreshAccessToken,
    initAuth,
    hasRole,
    redirigerVersConnexion,
  }
}
