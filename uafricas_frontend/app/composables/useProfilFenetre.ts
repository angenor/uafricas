import type { MembreLightAPI } from '~/composables/useAmis'

/**
 * La fiche d'un membre en fenêtre (maquette du fil v2, fenêtre « Profils ») :
 * un nom cliqué dans le fil l'ouvre sans quitter la page. Une seule fenêtre
 * pour tout le site, montée par la messagerie.
 */
export function useProfilFenetre() {
  const membreVu = useState<MembreLightAPI | null>('profil-fenetre:membre', () => null)
  const voirProfil = (m: MembreLightAPI) => { membreVu.value = m }
  const fermerProfil = () => { membreVu.value = null }
  return { membreVu, voirProfil, fermerProfil }
}
