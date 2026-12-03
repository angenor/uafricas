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
  /** Date du tampon (première réussite), `null` tant que le pays n'est pas réussi (feature 025). */
  tampon_at: string | null
  /** Le pays a un décor publié : sa photo peut être préchargée (feature 025). */
  a_decor: boolean
}

export interface PlateauAPI {
  /** ISO2 du pays de départ. */
  depart: string
  /** ISO2 du pays où poser le pion : dernière étape réussie, sinon départ (feature 025). */
  pion: string
  pays: PaysPlateauAPI[]
  compteurs: { reussis: number, etoiles: number, total: number }
}

/** Un média et son crédit (feature 025). */
export interface MediaCrediteAPI { url: string, credit: string, source_url: string | null }

export interface HabitantAPI {
  rang: number
  nom: string
  illustration_url: string
  alternative: string
  credit: string
  source_url: string | null
}

/**
 * L'arrivée dans un pays (feature 025), replis appliqués par le serveur. Ni
 * souvenirs ni langue du salut : ils ne viennent qu'avec le bilan d'étape.
 */
export interface DecorArriveeAPI {
  iso: string
  nom: string
  photo: { url: string, alternative: string, credit: string, source_url: string | null } | null
  drapeau_url: string
  son: MediaCrediteAPI | null
  salut: { texte: string, traduction: string | null }
  habitants: HabitantAPI[]
  souvenirs_a_gagner: number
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

  /** GET /api/jeu/tour/decors/{iso} : l'arrivée dans un pays (feature 025). */
  const decor = (iso: string) => appelAuth<DecorArriveeAPI>(`/tour/decors/${iso.toLowerCase()}`)

  return { chargerPlateau, chargerApercu, lancerEtape, decor }
}
