import { situerDansLeMenu } from '~/utils/navigation-modules'

/**
 * État du menu public : place de la page courante, « Agir » déplié.
 *
 * Les pages portent chacune leur gabarit : le menu est remonté à chaque
 * navigation, l'état vit donc dans `useState`. Le bloc Explorer a le sien
 * (`useExplorer`).
 *
 * L'ouverture du menu sur téléphone n'est PAS mémorisée : il survole la page,
 * le retrouver ouvert à chaque visite cacherait le contenu.
 */
export const useMenu = () => {
  const route = useRoute()
  const situation = computed(() => situerDansLeMenu(route.path))

  // « Agir » s'ouvre en entrant dans une catégorie (lien partagé compris), puis
  // reste ouvert. Le comparer à la DERNIÈRE catégorie évite de rouvrir, page
  // après page, une liste que le membre vient de refermer.
  const agirOuvert = useState('menu-agir-ouvert', () => false)
  const derniereZone = useState<string | null>('menu-derniere-zone', () => null)
  const synchroniserAgir = () => {
    const zone = situation.value.categorie?.id ?? (route.path === '/agir' ? 'agir' : null)
    if (zone && zone !== derniereZone.value) agirOuvert.value = true
    derniereZone.value = zone
  }

  return { situation, agirOuvert, synchroniserAgir }
}
