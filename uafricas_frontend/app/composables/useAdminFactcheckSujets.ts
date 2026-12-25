// Back-office d'Afrofactcheck (migration 97, `handlers/admin/factcheck_sujets.rs`) :
// sujets des membres que l'agent n'a pas pu confirmer, jeux d'AfricanS encore à
// vérifier et jeux publiés. Permissions `gouvernance.voir` et `gouvernance.modifier`.

export type FileFactcheck = 'relecture' | 'a_verifier' | 'verifies'
export type VerdictFactcheck = 'vrai' | 'faux' | 'partiellement_vrai'

export interface SujetFactcheckAdmin {
  id: string
  code: string | null
  origine: 'africans' | 'membre'
  phrase: string
  portee: string
  theme: string
  pays: string[] | null
  verdict: string | null
  reponse: string | null
  detail: string | null
  source_nom: string | null
  source_lien: string | null
  source_a_remplacer: boolean
  morceaux: string[] | null
  morceau_faux: number | null
  mot_juste: string | null
  facon: string | null
  cible: string
  controle: 'vert' | 'orange' | 'rouge' | null
  controle_detail: { relation?: string, source?: string, note?: string, echec?: boolean } | null
  verifie_le: string | null
  cree_le: string
  auteur: string | null
  /** Le jeu vérifié qui ressemble le plus à ce sujet. */
  proche: string | null
}

export interface FicheFactcheck {
  phrase: string
  verdict: VerdictFactcheck
  reponse: string
  detail: string
  source_nom: string
  source_lien: string
}

export function useAdminFactcheckSujets() {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/factcheck-sujets'
  const poster = (id: string, geste: string, body: object = {}) =>
    adminFetch(`${base}/${id}/${geste}`, { method: 'POST', body })

  return {
    async lister(file: FileFactcheck, q: string, page: number) {
      const r = await adminFetch<{ data: { total: number, page: number, par_page: number, sujets: SujetFactcheckAdmin[] } }>(
        `${base}?${new URLSearchParams({ file, q, page: String(page) })}`)
      return r.data
    },
    modifier: (id: string, body: FicheFactcheck) => adminFetch(`${base}/${id}`, { method: 'PUT', body }),
    accepter: (id: string) => poster(id, 'accepter'),
    refuser: (id: string, motif: string) => poster(id, 'refuser', { motif }),
    verifier: (id: string) => poster(id, 'verifier'),
    retirer: (id: string) => poster(id, 'retirer'),
  }
}
