/**
 * « Engager sur le fil » (migration 104) : les questions que le fil pose entre
 * deux publications. Les textes viennent du serveur ; ici, le dessin de chaque
 * application et l'aplat sur lequel il a été peint.
 */
export type ProfilQuestion = 'continent' | 'diaspora' | 'afrodescendant'
export const PROFILS_QUESTION: ProfilQuestion[] = ['continent', 'diaspora', 'afrodescendant']

export interface QuestionFil {
  cle: string
  /** `profil` : la première carte, qui demande d'où l'on répond. */
  format: 'inviter' | 'verifier' | 'voter' | 'illustrer' | 'mot' | 'profil'
  application: string
  question: string
  reponses: { choix: string, mot?: string }[]
  bouton: string
  lien: string
  /** Source où chercher (« Vérifier ») ; nul : on répond, puis on va voir. */
  recherche: string | null
  /** Grand rendez-vous de l'année. */
  journee: string | null
}

/** Aplat de chaque dessin (relevé sur les illustrations du dossier) ; `nuit` : texte clair. */
export const DESSINS_QUESTION: Record<string, { image: string, fond: string, nuit?: boolean }> = {
  africalive: { image: 'africalive', fond: '#fff1d6' },
  africans_international: { image: 'africansinternational', fond: '#bfe0d2' },
  africonnect: { image: 'africonnect', fond: '#ff8746' },
  afripulse: { image: 'afripulse', fond: '#ffd98a' },
  afroculture: { image: 'afroculture', fond: '#2b2d6e', nuit: true },
  diapertise: { image: 'afrodiapertise', fond: '#bbd5e6' },
  factcheck: { image: 'afrofactcheck', fond: '#f6dda6' },
  afrolang: { image: 'afrolang', fond: '#a74916', nuit: true },
  afrozmarket: { image: 'afrozmarket', fond: '#cfe3c4' },
  codimoi: { image: 'codimoi', fond: '#fff1d6' },
  goodways: { image: 'goodways', fond: '#f9c98a' },
  humantech: { image: 'humantech', fond: '#2b2d6e', nuit: true },
  ideaforces: { image: 'ideaforces', fond: '#187a18', nuit: true },
  librafrica: { image: 'librafrica', fond: '#e9cfa8' },
  muniversa: { image: 'muniversa', fond: '#ff8746' },
  rootstree: { image: 'rootstree', fond: '#e4ebcf' },
  vidafrica: { image: 'vidafrica', fond: '#8a3a0f', nuit: true },
}

/** La recherche porte sur un pays : on demande un nom de pays. */
export const cherchePays = (source: string | null) => !!source && (source.endsWith('_pays') || source === 'production')
