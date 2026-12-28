// Back-office de Codimoi, la mémoire (migration 103, `handlers/admin/codimoi_memoire.rs`) :
// souvenirs à relire, signalements, corrections proposées et fiches de l'équipe.
// Permission `codimoi.moderer`. L'équipe ne voit un souvenir privé que s'il a été signalé.

export type FileCodimoi = 'relecture' | 'suspendus' | 'toutes'
export type CibleCodimoi = 'souvenir' | 'photo' | 'parole' | 'repere' | 'regard' | 'royaume'

export interface PhotoCodimoi { url: string, legende: string | null, credit: string | null }
export interface SouvenirAdmin {
  id: string
  type: string
  qui: string
  /** Fiche de l'équipe : son texte se corrige, celui d'un membre non. */
  fonds: boolean
  titre: string
  texte: string | null
  date: string
  lieu: string | null
  epoque: string | null
  rubrique: string | null
  sujet: string | null
  niveau: string
  source: [string, string | null] | null
  acces: string
  provenance: string | null
  detenteur: string | null
  sobre: boolean
  veillee: boolean
  photos: PhotoCodimoi[]
  voix: string | null
  lienExterne: { nom: string, url: string } | null
}
export type MembresCodimoi = Record<string, { nom: string }>
export interface SignalementCodimoi {
  cible: CibleCodimoi
  id: string
  souvenir: string | null
  nombre: number
  premier: string
  motifs: string[]
  texte: string | null
  etat: string | null
}
export interface CorrectionCodimoi {
  id: string
  souvenir: string
  titre: string
  explication: string | null
  texte: string
  source: string | null
  le: string
  membre: string
}
export interface ClassementCodimoi {
  titre: string
  texte: string | null
  rubrique: string
  sujet: string | null
  lieu: string | null
  epoque: string | null
  sobre: boolean
  verifiee: boolean
  source_libelle: string | null
  source_url: string | null
}

export function useAdminCodimoiMemoire() {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/codimoi-memoire'
  const lire = async <T>(suite: string) => (await adminFetch<{ data: T }>(base + suite)).data
  const poster = (suite: string, body: object) => adminFetch(base + suite, { method: 'POST', body })

  return {
    lister: (file: FileCodimoi, rubrique: string, q: string, page: number) =>
      lire<{ souvenirs: SouvenirAdmin[], membres: MembresCodimoi, total: number, par_page: number }>(`?${new URLSearchParams({ file, rubrique, q, page: String(page) })}`),
    signalements: () => lire<{ signalements: SignalementCodimoi[], souvenirs: SouvenirAdmin[], membres: MembresCodimoi }>('/signalements'),
    corrections: () => lire<CorrectionCodimoi[]>('/corrections'),
    decider: (id: string, publier: boolean, motif?: string) => poster(`/${id}/decision`, { publier, motif }),
    trancher: (cible: CibleCodimoi, id: string, fonde: boolean, motif?: string) => poster(`/signalements/${cible}/${id}`, { fonde, motif }),
    repondre: (id: string, acceptee: boolean, reponse: string) => poster(`/corrections/${id}`, { acceptee, reponse }),
    classer: (id: string, body: ClassementCodimoi) => adminFetch(`${base}/${id}`, { method: 'PUT', body }),
    creer(fiche: object, photos: File[]) {
      const f = new FormData()
      f.append('fiche', JSON.stringify(fiche))
      for (const p of photos) f.append('photo', p)
      return adminFetch(base, { method: 'POST', body: f })
    },
  }
}
