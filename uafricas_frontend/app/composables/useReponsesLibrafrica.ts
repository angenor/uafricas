/**
 * Librafrica, étape 13 : répondre en privé à qui cherche un texte, et les
 * mercis. Le texte n'a pas d'adresse à partager : il passe par l'API avec le
 * jeton d'une des deux personnes.
 */
export const VISAGES_LIBRAFRICA = ['merci', 'bravo', 'coeur', 'idee', 'utile'] as const
export type VisageLibrafrica = typeof VISAGES_LIBRAFRICA[number]
export interface CompteMerci { visage: VisageLibrafrica, n: number }
/** Une réponse reçue : `ref` quand l'auteur a partagé avec tous. */
export interface ReponseRecue { id: string, titre: string, qui: string, copie: boolean, jusqu_au: string | null, ref: string | null, mercis: VisageLibrafrica[] }
export interface MaReponse { id: string, prive: boolean, copie: boolean, jusqu_au: string | null, finie: boolean | null, mercis: CompteMerci[] }
export interface ReponseLibrafrica { id: string, titre: string, forme: string, mime: string | null, auteur: string, nom: string, jusqu_au: string | null, mienne: boolean, copie: boolean, mercis: VisageLibrafrica[] }
export interface ReponsePrivee { id: string, titre: string, donnee: boolean, qui: string, copie: boolean, jusqu_au: string | null }

export function useReponsesLibrafrica() {
  const { appel } = useDepotLibrafrica()
  return {
    repondrePrive: (recherche: string, body: FormData) => appel<{ id: string }>(`/recherches/${recherche}/reponse`, { method: 'POST', body }),
    /** « Avec tous » : le dépôt est fait, on le relie à la demande. */
    relierDepot: (recherche: string, numero: string) => appel(`/recherches/${encodeURIComponent(recherche)}/depot`, { method: 'POST', body: { numero } }),
    lireReponse: (id: string) => appel<ReponseLibrafrica>(`/reponses/${encodeURIComponent(id)}`),
    chargerTexte: (id: string) => appel<never>(`/reponses/${encodeURIComponent(id)}/texte`, { blob: true }) as unknown as Promise<Blob>,
    reprendreReponse: (id: string) => appel(`/reponses/${id}`, { method: 'DELETE', body: {} }),
    remercier: (cible: { livre?: string, reponse?: string }, visage: VisageLibrafrica, oui: boolean) => appel('/mercis', { method: 'POST', body: { ...cible, visage, oui } }),
    lireMercis: (livre: string) => appel<{ miens: VisageLibrafrica[], recus: CompteMerci[] | null }>(`/titres/${livre}/mercis`),
  }
}
