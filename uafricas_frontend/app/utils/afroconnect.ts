/**
 * Les listes d'Afroconnect. Elles se tiennent avec `services/afroconnect.rs`
 * (liens, décors, étapes) et le CHECK de la migration 121 ; les mots sont dans
 * `afroconnect.json`.
 */
export const LIENS_AVIS = ['famille', 'racines', 'amis', 'camarades', 'collegues', 'voisins', 'coequipiers', 'voyageurs', 'bienfaiteurs', 'rencontres', 'autres'] as const
export const DECOR_LIEN: Record<typeof LIENS_AVIS[number], string> = { famille: 'conte', racines: 'palabre', amis: 'foot', camarades: 'ecole', collegues: 'pirogue', voisins: 'quartier', coequipiers: 'troupe', voyageurs: 'brousse', bienfaiteurs: 'marche', rencontres: 'ville', autres: 'cote' }
/** Les décors proposés pour une rencontre : jamais un visage. */
export const DECORS_RENCONTRE = ['ville', 'marche', 'brousse', 'ecole', 'quartier', 'pirogue', 'troupe', 'conte', 'cote', 'foot'] as const

export const TYPES_ETAPE = ['naissance', 'ecole', 'universite', 'travail', 'origine', 'loisir', 'evenement', 'ville_residence'] as const
export const DECOR_ETAPE: Record<typeof TYPES_ETAPE[number], string> = { naissance: 'palabre', ecole: 'ecole', universite: 'livres', travail: 'ville', origine: 'maisons', loisir: 'foot', evenement: 'troupe', ville_residence: 'quartier' }
export const ICONE_ETAPE: Record<typeof TYPES_ETAPE[number], string> = { naissance: 'naissance', ecole: 'ecole', universite: 'universite', travail: 'travail', origine: 'origine', loisir: 'loisir', evenement: 'evenement', ville_residence: 'lieu' }

/** « Ces jours que personne n'oublie » : le nom enregistré ne change pas avec la langue, il sert à rapprocher. */
export const GRANDS_JOURS = [
  { cle: 'can92', nom: 'Finale de la CAN 1992', ville: 'Dakar', pays: 'sn', annee: 1992, decor: 'foot' },
  { cle: 'sen02', nom: 'Sénégal bat la France, Coupe du monde 2002', ville: 'Séoul', pays: 'kr', annee: 2002, decor: 'tele' },
  { cle: 'man90', nom: 'Libération de Nelson Mandela', ville: 'Le Cap', pays: 'za', annee: 1990, decor: 'cortege' },
  { cle: 'ecl06', nom: 'Éclipse du 29 mars 2006', ville: 'Accra', pays: 'gh', annee: 2006, decor: 'eclipse' },
  { cle: 'an00', nom: 'Passage à l’an 2000', ville: '', pays: '', annee: 1999, decor: 'feux' },
  { cle: 'fes77', nom: 'FESTAC 77', ville: 'Lagos', pays: 'ng', annee: 1977, decor: 'troupe' },
] as const

export const OCCASIONS_RENCONTRE = { gare: 'brousse', mariage: 'troupe', concert: 'conte', marche: 'marche', plage: 'pirogue', stade: 'foot', cours: 'livres', rue: 'ville' } as const
export const GESTES_MERCI = ['repas', 'billet', 'toit', 'etudes', 'metier', 'protection', 'chemin', 'mots'] as const
/** Les quatre gestes à offrir à son tour, et leur dessin. */
export const PROMESSES_MERCI = { repas: 'repas', billet: 'billet', ecole: 'etudes', mots: 'mots' } as const

export const ACTIVITES_AFC = [
  { cle: 'jeu', vers: 'griot', ton: 'or' }, { cle: 'geo', vers: 'cap', ton: 'terre' },
  { cle: 'dessin', vers: 'portrait', ton: 'nuit' }, { cle: 'souviens', vers: 'souviens', ton: 'vert' },
  { cle: 'declic', vers: 'declic', ton: 'creme' }, { cle: 'cles', vers: 'cles', ton: 'nuit' },
  { cle: 'quisuis', vers: 'qui-suis-je', ton: 'terre' }, { cle: 'transmets', vers: 'transmets', ton: 'vert' },
] as const

export const THEMES_LIEU = ['ecole', 'marche', 'quartier', 'ville', 'travail', 'fete', 'route', 'jeu', 'pays', 'emble', 'autre'] as const
export const THEMES_PERSONNALITE = ['inn', 'res', 'ind', 'sol', 'sci', 'ter', 'art', 'ega', 'civ', 'abo', 'col', 'apa', 'al'] as const
export const THEMES_PRATIQUE = ['entraide', 'parole', 'table', 'musique', 'mains', 'terre', 'memoire'] as const
export const ICONE_THEME: Record<string, string> = {
  ecole: 'l-ecole', marche: 'l-marche', quartier: 'voisins', ville: 'l-ville', travail: 'l-travail', fete: 'rencontres', route: 'voyageurs', jeu: 'l-jeu', pays: 'l-pays', emble: 'l-emble', autre: 'autres',
  entraide: 'p-entraide', parole: 'p-parole', table: 'p-table', musique: 'p-musique', mains: 'p-mains', terre: 't-ter', memoire: 'p-memoire',
}
export const iconeTheme = (genre: string, theme: string) => (genre === 'personnalite' ? `t-${theme}` : ICONE_THEME[theme] ?? 'autres')
export const DECOR_GENRE: Record<string, string> = { lieu: 'pirogue', personnalite: 'micro', pratique: 'palabre' }

/** Ce que « Annoncer » reçoit d'une rencontre, d'un merci, d'une étape ou d'un avis à corriger. */
export interface BrouillonAvis {
  nature: 'recherche' | 'merci' | 'rencontre'
  id?: string
  titre?: string
  prenom?: string
  nom?: string
  surnom?: string
  lien?: string
  decor?: string
  portrait?: import('~/afroconnect/portrait').Portrait
  lieu?: string
  ville?: string
  pays?: string
  annee_debut?: number | null
  annee_fin?: number | null
  mots?: string
  comment?: string
  detail?: string
  question?: string
  anonyme?: boolean
}
