import { MODULES_AFRICANS, situerDansLeMenu } from '~/utils/navigation-modules'

/**
 * Bloc « Explorer » du menu : les applications déjà visitées, comme un
 * historique. Une icône paraît à la première visite de l'application et ne
 * disparaît que fermée par sa croix ; y revenir la fait reparaître.
 *
 * La liste vit dans un cookie, lu au rendu serveur pour que le bloc ne clignote
 * pas, et reste propre au navigateur. `useState` la partage entre `app.vue`, qui
 * note les visites, et le menu, remonté à chaque page.
 */
const IDS = MODULES_AFRICANS.flatMap(c => c.items.map(a => a.id))

/** Le cookie appartient au navigateur : n'en garder que des applications connues. */
const nettoyer = (valeur: unknown) =>
  Array.isArray(valeur) ? IDS.filter(id => valeur.includes(id)) : []

const useVisites = () => useState<string[]>('menu-explorer', () => [])

export const useExplorer = () => {
  const visites = useVisites()

  /** Catégories du menu réduites aux applications visitées. */
  const categories = computed(() =>
    MODULES_AFRICANS
      .map(c => ({ ...c, items: c.items.filter(a => visites.value.includes(a.id)) }))
      .filter(c => c.items.length),
  )
  const nombre = computed(() => visites.value.length)

  const fermer = (id: string) => { visites.value = visites.value.filter(v => v !== id) }
  const toutFermer = () => { visites.value = [] }

  return { categories, nombre, fermer, toutFermer }
}

/**
 * Note les visites. Appelé une seule fois, par `app.vue` : certaines pages
 * (Télé, parties de jeu, ancienne barre) ne montent pas le menu latéral.
 */
export const suivreVisitesExplorer = () => {
  const route = useRoute()
  const visites = useVisites()
  const cookie = useCookie<string[]>('uafricas_menu_visites', {
    default: () => [],
    maxAge: 60 * 60 * 24 * 365,
    sameSite: 'lax',
  })

  // Le cookie change aussi depuis un autre onglet du navigateur.
  watch(cookie, (valeur) => {
    const propre = nettoyer(valeur)
    if (propre.join() !== visites.value.join()) visites.value = propre
  }, { immediate: true })
  watch(visites, (valeur) => { cookie.value = [...valeur] })

  const noter = (chemin: string) => {
    const id = situerDansLeMenu(chemin).app?.id
    if (!id || visites.value.includes(id)) return
    visites.value = nettoyer([...visites.value, id])
    // Au rendu serveur, les `watch` ne se déclenchent pas.
    cookie.value = [...visites.value]
  }
  watch(() => route.path, noter, { immediate: true })
}
