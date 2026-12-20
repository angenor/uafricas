import {
  ADMINISTRATEUR, ENTREES_ADMIN, ESPACES_ADMIN, entreePourChemin,
  type AccesAdmin, type EspaceAdmin,
} from '~/utils/navigationAdmin'
import { useUserStore } from '~/stores/user'

/**
 * Ce que le compte connecté peut ouvrir au back-office. Un modérateur ne voit
 * que ses écrans ; le serveur refuse de toute façon le reste.
 */
export const useAccesAdmin = () => {
  const userStore = useUserStore()

  /** `peut('afrolang.modifier')` : pour montrer ou non une action. */
  const peut = (...acces: string[]): boolean =>
    acces.some((a) => {
      if (a === ADMINISTRATEUR) return userStore.isAdmin
      const [ressource = '', action = ''] = a.split('.')
      return userStore.peut(ressource, action)
    })
  const ouvre = (acces: AccesAdmin) => peut(...acces)

  const entrees = computed(() => ENTREES_ADMIN.filter(e => ouvre(e.acces)))

  /** Le menu sans ses écrans fermés, ni les groupes et espaces qu'ils vident. */
  const espaces = computed<EspaceAdmin[]>(() =>
    ESPACES_ADMIN
      .map(espace => ({
        ...espace,
        groupes: espace.groupes
          .map(groupe => ({ ...groupe, entrees: groupe.entrees.filter(e => ouvre(e.acces ?? groupe.acces)) }))
          .filter(groupe => groupe.entrees.length),
      }))
      .filter(espace => espace.groupes.length),
  )

  /** Une adresse hors du menu (accueil, « À traiter ») reste ouverte. */
  const peutOuvrir = (chemin: string): boolean => {
    const entree = entreePourChemin(chemin)
    return !entree || ouvre(entree.acces)
  }

  return { peut, entrees, espaces, peutOuvrir, estAdministrateur: computed(() => userStore.isAdmin) }
}
