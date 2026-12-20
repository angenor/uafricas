// Middleware de navigation admin
// Redirige vers /login si non connecte, vers le site si le compte n'a aucun
// droit de back-office, vers l'accueil du back-office si l'ecran n'est pas le sien
// L'auth est basee sur JWT + localStorage, donc la verification
// ne peut se faire que cote client (SSR n'a pas acces a localStorage)
export default defineNuxtRouteMiddleware(async (to) => {
  // Cote serveur : on laisse passer (le client verifiera)
  if (import.meta.server) return

  const userStore = useUserStore()

  // Cote client : si le store n'est pas encore hydrate mais qu'un refresh_token
  // existe dans localStorage, tenter de restaurer la session avant de rediriger
  if (!userStore.isAuthenticated) {
    const refreshToken = userStore.loadRefreshToken()
    if (refreshToken) {
      const { refreshAccessToken } = useAuth()
      await refreshAccessToken()
    }
  }

  // Verifier l'authentification
  if (!userStore.isAuthenticated) {
    return navigateTo('/login', {
      query: { redirect: to.fullPath },
    })
  }

  // Administrateur, ou moderateur d'au moins un module
  if (!userStore.accesAdmin) {
    return navigateTo('/')
  }

  // Un moderateur n'ouvre que ses ecrans
  if (!useAccesAdmin().peutOuvrir(to.path)) {
    return navigateTo('/admin')
  }
})
