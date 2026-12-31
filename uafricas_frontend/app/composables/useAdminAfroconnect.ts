/** Relecture d'Afroconnect par l'équipe : les fiches « Sous le baobab » et les souvenirs des membres. */
export type EtatFicheBaobab = 'a_relire' | 'en_ligne' | 'refusee'
export interface FicheBaobabAdmin extends Omit<FicheBaobab, 'garde' | 'pays_nom'> {
  id: string
  verifie: boolean
  verifie_le: string | null
  relecteur: string | null
  propose_par: string | null
  refuse_le: string | null
  motif_refus: string | null
  created_at: string
}
export type SaisieFicheBaobab = Pick<FicheBaobabAdmin, 'nom' | 'sous_titre' | 'pays_code' | 'theme' | 'theme_2' | 'allie' | 'resume' | 'decor' | 'contenu' | 'source'>
export interface SouvenirBaobabAdmin { id: string, fiche: string, decennie: number, texte: string, etat: 'en_attente' | 'publie' | 'refuse', auteur: string, created_at: string }

export interface PhotoBaobabAdmin { id: string, fiche: string, slug: string, url: string, vignette_url: string, credit: string, etat: 'en_attente' | 'publie' | 'retire', auteur: string, created_at: string }

export function useAdminAfroconnect() {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/afroconnect'
  const lire = async <T>(suite: string) => (await adminFetch<{ data: T }>(base + suite)).data
  return {
    fiches: (f: { etat: EtatFicheBaobab, genre: string, recherche: string, page: number }) => {
      const q = new URLSearchParams({ etat: f.etat, page: String(f.page) })
      if (f.genre) q.set('genre', f.genre)
      if (f.recherche) q.set('recherche', f.recherche)
      return lire<{ fiches: FicheBaobabAdmin[], pagination: { page: number, pages: number, total: number } }>(`/fiches?${q}`)
    },
    corriger: (id: string, body: SaisieFicheBaobab) => adminFetch(`${base}/fiches/${id}`, { method: 'PUT', body }),
    decider: (id: string, action: 'verifier' | 'retirer' | 'refuser', motif?: string) => adminFetch(`${base}/fiches/${id}/decider`, { method: 'POST', body: { action, motif } }),
    souvenirs: () => lire<SouvenirBaobabAdmin[]>('/souvenirs'),
    photos: () => lire<PhotoBaobabAdmin[]>('/photos'),
    trancherPhoto: (id: string, action: 'publier' | 'retirer' | 'refuser') => adminFetch(`${base}/photos/${id}/decider`, { method: 'POST', body: { action } }),
    trancher: (id: string, publier: boolean) => adminFetch(`${base}/souvenirs/${id}/decider`, { method: 'POST', body: { publier } }),
  }
}
