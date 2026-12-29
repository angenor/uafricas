/**
 * Relit une page rendue par le serveur sans compte, une fois la session rétablie.
 * `onNuxtReady` : avant la fin de l'hydratation, `refresh()` rend la donnée du
 * serveur sans rien redemander, et le membre ne verrait pas ce qui est à lui.
 */
export function useRelireConnecte(refresh: () => Promise<unknown>) {
  const { initAuth } = useAuth()
  const userStore = useUserStore()
  onMounted(() => onNuxtReady(async () => {
    await initAuth()
    if (userStore.isAuthenticated) await refresh()
  }))
}
