// Relecture de Goodways (migration 101, `handlers/admin/goodways.rs`) : récits
// des membres, preuves ajoutées après coup, fiches de l'équipe et raisons d'arrêt.
// Permissions `gouvernance.voir` et `gouvernance.modifier`.
import type { Theme } from '~/utils/goodways'

export type FileGoodways = 'relecture' | 'preuves' | 'publiees' | 'equipe' | 'refusees' | 'raisons'

export interface PratiqueAdmin {
  id: string
  code: string | null
  origine: 'africans' | 'membre'
  etat: string
  titre: string
  recit: string
  ville: string | null
  pays: string | null
  pays_nom: string | null
  afro: boolean
  effet: string | null
  portee: string | null
  themes: Theme[]
  theme_libre: string | null
  chiffre: string | null
  legende: string | null
  etapes: string[]
  limite: string | null
  niveau: 1 | 2 | 3
  source_nom: string | null
  source_lien: string | null
  photo: string | null
  photo_alt: string | null
  photo_credit: string | null
  document: string | null
  /** Preuves d'avant la règle : images ou PDF. */
  preuves: string[]
  preuve_proposee: { photo?: string, document?: string, lien?: string, le?: string } | null
  preuve_demandee_le: string | null
  whatsapp: string | null
  motif_refus: string | null
  cree_le: string
  bravos: number
  reprises: number
  branches: number
  auteur: string | null
}

export interface RaisonAdmin {
  id: string
  titre: string
  ville: string
  pays: string
  echeance: number
  raison: string
  masquee: boolean
  le: string
}

export interface FicheGoodwaysAdmin {
  titre: string
  recit: string
  ville: string
  themes: Theme[]
  theme_libre: string
  chiffre: string
  legende: string
  etapes: string[]
  limite: string
  niveau: number
  source_nom: string
  source_lien: string
  photo_alt: string
  photo_credit: string
  whatsapp: string
}

export function useAdminGoodways() {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/goodways'
  const poster = (chemin: string, body: object = {}) => adminFetch(`${base}/${chemin}`, { method: 'POST', body })

  return {
    async lister(file: FileGoodways, q: string, page: number) {
      const r = await adminFetch<{ data: { total: number, page: number, par_page: number, pratiques?: PratiqueAdmin[], raisons?: RaisonAdmin[] } }>(
        `${base}?${new URLSearchParams({ file, q, page: String(page) })}`)
      return r.data
    },
    modifier: (id: string, body: FicheGoodwaysAdmin) => adminFetch(`${base}/${id}`, { method: 'PUT', body }),
    publier: (id: string, body: FicheGoodwaysAdmin) => poster(`${id}/publier`, body),
    refuser: (id: string, motif: string) => poster(`${id}/refuser`, { motif }),
    demanderPreuve: (id: string) => poster(`${id}/demander-preuve`),
    trancherPreuve: (id: string, accepter: boolean) => poster(`${id}/preuve`, { accepter }),
    retirerPhoto: (id: string) => poster(`${id}/retirer-photo`),
    masquerRaison: (id: string) => poster(`raisons/${id}/masquer`),
  }
}
