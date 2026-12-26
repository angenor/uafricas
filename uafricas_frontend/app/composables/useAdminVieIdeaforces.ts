// Ideaforces au back-office (migration 100, `handlers/admin/ideaforces.rs`) :
// concours et consultations, documents de l'Observatoire, contenus signalés,
// récompenses. Lire demande `gouvernance.voir`, agir `gouvernance.modifier`.
// Les gestes faits depuis la page publique (cacher une idée, notes des experts,
// comité) passent par `/api/ideaforces`.

export type GenreRendezVous = 'concours' | 'consultation'

export interface RendezVousIdeaforces {
  id: string
  genre: GenreRendezVous
  question: string
  theme: string
  sujet: string | null
  choix: string[]
  favorables: string[]
  debut: string
  fin: string
  suite: string | null
  etat: 'a_venir' | 'en_cours' | 'termine'
  participations: number
}

export interface SaisieRendezVous {
  genre: GenreRendezVous
  question: string
  theme: string
  sujet: string
  choix: string[]
  favorables: string[]
  /** Un jour de la période : le serveur en déduit la semaine ou le mois. */
  jour: string
  suite: string
}

export interface DocumentObservatoire {
  id: string
  pays: string | null
  type: 'Note' | 'Alerte' | 'Rapport'
  titre: string
  pour: string | null
  lien: string | null
  date: string
}

export interface ContenuSignale {
  genre: 'idee' | 'commentaire' | 'avis' | 'contribution'
  id: string
  idee: string | null
  texte: string
  cache: boolean
  cacheePar: 'signalements' | 'equipe' | null
  auteur: string
  auteurId: string
  nombre: number
  motifs: string[]
  date: string
}

export interface RecompenseIdeaforces {
  id: string
  sponsor: string
  lot: string
  cible: string
  etat: 'promis' | 'remis' | 'retire' | 'sans_gagnant'
  membre: string
  membreId: string
  gagnant: string | null
  gagnantId: string | null
  voteFin: string
  echeance: string | null
}

interface Reponse<T> { success: boolean, data: T }

export function useAdminVieIdeaforces() {
  const { adminFetch } = useAdmin()
  const ADMIN = '/api/admin/ideaforces'
  const lire = async <T>(adresse: string) => (await adminFetch<Reponse<T>>(ADMIN + adresse)).data
  const poster = (adresse: string, body: Record<string, unknown> = {}) => adminFetch(adresse, { method: 'POST', body })

  return {
    listerRendezVous: () => lire<RendezVousIdeaforces[]>('/rendez-vous'),
    enregistrerRendezVous: (saisie: SaisieRendezVous, id?: string) =>
      adminFetch(`${ADMIN}/rendez-vous${id ? `/${id}` : ''}`, { method: id ? 'PUT' : 'POST', body: saisie }),
    supprimerRendezVous: (id: string) => adminFetch(`${ADMIN}/rendez-vous/${id}`, { method: 'DELETE' }),

    listerDocuments: () => lire<{ documents: DocumentObservatoire[], etudes: { titre: string, suivis: number }[] }>('/documents'),
    ajouterDocument: (d: { type: string, titre: string, pour?: string, image?: string, lien?: string }) => poster('/api/ideaforces/documents', d),
    retirerDocument: (id: string) => adminFetch(`/api/ideaforces/documents/${id}`, { method: 'DELETE' }),

    listerSignalements: () => lire<ContenuSignale[]>('/signalements'),
    /** Remettre en ligne efface les anciens signalements. */
    cacher: (c: ContenuSignale, cacher: boolean) =>
      poster(c.genre === 'idee' ? `/api/ideaforces/idees/${c.id}/cacher` : `${ADMIN}/contenus/${c.genre}/${c.id}`, { cacher }),

    listerRecompenses: () => lire<RecompenseIdeaforces[]>('/recompenses'),
    retirerRecompense: (id: string) => poster(`${ADMIN}/recompenses/${id}/retirer`),
  }
}
