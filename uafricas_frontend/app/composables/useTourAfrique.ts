/**
 * « Le Tour d'Afrique » (feature 020) : le plateau et le lancement d'une
 * étape. L'étape se joue dans la page de partie existante.
 *
 * Le plateau est CALCULÉ par le serveur à chaque lecture : rien n'est déduit
 * ici, et le serveur refuse de toute façon une étape voilée.
 */
import type { PartieAPI } from '~/composables/useJeu'

export type EtatPaysTour = 'voile' | 'ouvert' | 'bientot' | 'reussi'

export interface PaysPlateauAPI {
  iso: string
  pays_id: string
  nom: string
  etat: EtatPaysTour
  etoiles: number
  epreuves_disponibles: number
}

export interface PlateauAPI {
  /** ISO2 du pays de départ. */
  depart: string
  pays: PaysPlateauAPI[]
  compteurs: { reussis: number, etoiles: number, total: number }
}

export const useTourAfrique = () => {
  const { appelAuth } = useJeu()

  /** GET /api/jeu/tour : écrit le départ à la première lecture. */
  const chargerPlateau = () => appelAuth<PlateauAPI>('/tour')

  /**
   * GET /api/jeu/tour/apercu : les compteurs seuls, SANS rien écrire. `null`
   * tant que le membre n'a jamais ouvert le Tour. Pour les aperçus (page
   * Activités) : `chargerPlateau` fige le départ à sa première lecture.
   */
  const chargerApercu = () => appelAuth<PlateauAPI['compteurs'] | null>('/tour/apercu')

  /** POST /api/jeu/tour/etapes : 409 si le pays est voilé ou « bientôt ». */
  const lancerEtape = (paysId: string) =>
    appelAuth<PartieAPI>('/tour/etapes', { method: 'POST', body: { pays_id: paysId } })

  return { chargerPlateau, chargerApercu, lancerEtape }
}
