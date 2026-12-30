/** Les fiches du baobab : lues une fois, partagées par l'arbre et les activités. Seules les fiches relues arrivent ici. */
export const useBaobabAfc = () => {
  const { appel, rater } = useAfroconnect()
  const store = useUserStore()
  const { data: fiches, refresh, status } = useAsyncData<FicheBaobab[]>('afc-baobab', () => appel<FicheBaobab[]>('GET', '/baobab').catch(() => []), { default: () => [], deep: true })
  useRelireConnecte(refresh)
  const deGenre = (g: GenreFiche) => computed(() => fiches.value.filter(f => f.genre === g))
  /** Garde ou retire une fiche. Sans compte, le choix ne dure que le temps de la visite. */
  const garder = async (f: FicheBaobab, sorte: GardeFiche | null) => {
    const avant = f.garde
    const poser = (v: GardeFiche | null) => { fiches.value = fiches.value.map(y => (y.slug === f.slug ? { ...y, garde: v } : y)) }
    poser(sorte)
    if (!store.isAuthenticated) return true
    try { await appel('PUT', `/baobab/${f.slug}/garde`, { sorte }); return true }
    catch (e) { poser(avant); rater(e); return false }
  }
  return { fiches, status, refresh, deGenre, garder }
}
