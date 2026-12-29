/**
 * Librafrica, étape 7 : à quoi un travail a servi, qui l'a adopté, et « C'est
 * mon travail ». Le code part à l'adresse relevée par l'équipe : faux ou expiré,
 * il ne donne aucun droit.
 */
import type { CompteMerci } from '~/composables/useReponsesLibrafrica'
import type { RencontreFiche } from '~/composables/useRencontreLibrafrica'

export const INSTITUTIONS_LIBRAFRICA = ['mairie', 'universite', 'ecole', 'radio', 'association', 'cooperative'] as const
export const PROMESSES_LIBRAFRICA = ['catalogue', 'reunion', 'essai', 'inviter', 'feuille'] as const

export type GesteLibrafrica = 'usage' | 'promesse' | 'avis' | 'voix' | 'recherche' | 'annonce'
export interface UsageLibrafrica { id: string, qui: string, lieu: string, texte: string, le: string, mien: boolean }
export interface PromesseLibrafrica { id: string, par: string, qui: string, nom: string, promesse: string, resultat: string | null, le: string, mien: boolean }
export interface VieLibrafrica {
  usages: UsageLibrafrica[]
  promesses: PromesseLibrafrica[]
  /** Un avis par personne, le plus récent. `mien` : celui de cette année. */
  avis: { oui: number, non: number, nsp: number, mien: 'oui' | 'non' | 'nsp' | null, textes: { id: string, qui: string, texte: string, le: string, mien: boolean }[] }
  /** Le résumé dans d'autres langues : seulement ce que l'auteur a accepté. */
  voix: { id: string, qui: string, langue: string, texte: string | null, son: boolean, mien: boolean }[]
  /** Les rencontres que l'auteur a acceptées, avec ce qu'il en reste. */
  rencontres: RencontreFiche[]
  /** Personne n'a encore signé pour ce titre : son auteur peut le reprendre. */
  a_reconnaitre: boolean
}
type DuTitre = { titre: string, ref: string }
export interface RecusLibrafrica {
  usages: (Omit<UsageLibrafrica, 'mien'> & DuTitre)[]
  promesses: (Omit<PromesseLibrafrica, 'mien' | 'qui'> & DuTitre)[]
  /** Des titres et des réponses privées : l'auteur seul les compte. */
  mercis: CompteMerci[]
  mes_promesses: ({ id: string, nom: string, promesse: string, resultat: string | null, le: string, mur: boolean } & DuTitre)[]
}
export interface ReconnaissanceLibrafrica {
  titre: string, auteurs: string | null, annee: number | null
  etat: 'possible' | 'sans_adresse' | 'a_vous' | 'signe'
  /** Adresse masquée : « a…e@uac.bj ». */
  courriel: string | null
  /** Seulement à l'auteur reconnu : sa fiche, à relire avant de signer. */
  fiche: (Record<'titre' | 'auteurs' | 'type' | 'commandee_par' | 'domaine' | 'domaine_libre' | 'echelle' | 'lieu' | 'garde_a' | 'lien' | 'probleme' | 'trouve' | 'en_faire' | 'limite' | 'pays', string | null>
    & { annee: number | null, metiers: { metier: string, texte: string }[] }) | null
}

export function useVieLibrafrica() {
  const { appel } = useDepotLibrafrica()
  const poster = <T>(chemin: string, body: object = {}) => appel<T>(chemin, { method: 'POST', body })
  return {
    lireVie: (livre: string) => appel<VieLibrafrica>(`/titres/${livre}/vie`),
    servir: (livre: string, body: { lieu: string, texte: string }) => poster(`/titres/${livre}/usages`, body),
    promettre: (livre: string, body: { qui: string, nom: string, promesse: string, au_nom: boolean }) => poster(`/titres/${livre}/promesses`, body),
    raconter: (id: string, texte: string) => poster(`/promesses/${id}/resultat`, { texte }),
    retirerGeste: (genre: GesteLibrafrica, id: string) => appel(`/gestes/${genre}/${id}`, { method: 'DELETE' }),
    signalerGeste: (genre: GesteLibrafrica, id: string) => poster<{ masque: boolean }>(`/gestes/${genre}/${id}/signaler`),
    lireRecus: () => appel<RecusLibrafrica>('/recus'),
    lireReconnaissance: (livre: string) => appel<ReconnaissanceLibrafrica>(`/reconnaissances/${livre}`),
    demanderCode: (livre: string) => poster<{ demande: string }>(`/reconnaissances/${livre}/code`),
    reconnaitre: (livre: string, body: { demande: string, code: string, choix: 'reprendre' | 'retirer' }) => poster(`/reconnaissances/${livre}`, body),
  }
}
