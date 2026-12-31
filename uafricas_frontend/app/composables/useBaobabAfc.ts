/** Les fiches du baobab : lues une fois, partagées par l'arbre et les activités. Seules les fiches relues arrivent ici. */
export const useBaobabAfc = () => {
  const { appel } = useAfroconnect()
  const { data: fiches, refresh, status } = useAsyncData<FicheBaobab[]>('afc-baobab', () => appel<FicheBaobab[]>('GET', '/baobab').catch(() => []), { default: () => [], deep: true, dedupe: 'defer' })
  useRelireConnecte(refresh)
  const deGenre = (g: GenreFiche) => computed(() => fiches.value.filter(f => f.genre === g))
  const { garder } = useGarderFiche()
  return { fiches, status, refresh, deGenre, garder }
}

/**
 * Garder ou aimer une fiche, SANS lire la liste : c'est ce qu'une carte emploie.
 * Appeler `useBaobabAfc` dans une carte relançait la lecture pour chacune d'elles.
 */
export const useGarderFiche = () => {
  const { appel, rater } = useAfroconnect()
  const store = useUserStore()
  const { data } = useNuxtData<FicheBaobab[]>('afc-baobab')
  /** Les choix de la visite : ils valent partout, même sur une page qui n'a pas chargé la liste. */
  const choix = useState<Record<string, GardeFiche | null>>('afc-gardes', () => ({}))
  const gardeDe = (f: FicheBaobab) => (f.slug in choix.value ? choix.value[f.slug]! : f.garde)
  /** Garde ou retire une fiche. Sans compte, le choix ne dure que le temps de la visite. */
  const garder = async (f: FicheBaobab, sorte: GardeFiche | null) => {
    const avant = gardeDe(f)
    const poser = (v: GardeFiche | null) => {
      choix.value = { ...choix.value, [f.slug]: v }
      if (data.value) data.value = data.value.map(y => (y.slug === f.slug ? { ...y, garde: v } : y))
    }
    poser(sorte)
    if (!store.isAuthenticated) return true
    try { await appel('PUT', `/baobab/${f.slug}/garde`, { sorte }); return true }
    catch (e) { poser(avant); rater(e); return false }
  }
  return { garder, gardeDe }
}
