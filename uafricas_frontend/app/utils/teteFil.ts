import type { ComputedRef, InjectionKey } from 'vue'

/**
 * La tête d'une carte du fil (maquette v2) : un dessin, ce que c'est (« Un
 * proverbe »), où (pays, langue, application). L'auteur, lui, signe en bas.
 * Posée par `CarteDuFil`, lue par `AfricansCartePublication` : une carte de
 * module hors du fil garde son ancienne anatomie.
 */
export interface TeteFil {
  /** Clé de `accueil.tetes.*`. */
  sorte: SorteFil
  /** Application d'où vient la carte, ajoutée à la ligne du lieu. */
  application?: string
  /** Un membre a relayé le contenu : « Kofi partage ceci », en tête. */
  relaye?: boolean
  /** Pastille d'état à droite de la tête. */
  etat?: 'direct'
}

/** Dessin (`utils/iconesFil.ts`) et teinte du disque, par sorte. */
export const SORTES_FIL = {
  message: { icone: 'salut', teinte: '#F3E1D3' },
  souvenir: { icone: 'livre', teinte: '#EAD3BF' },
  proverbe: { icone: 'bulles', teinte: '#F8EBCB' },
  citation: { icone: 'bulles', teinte: '#F8EBCB' },
  document: { icone: 'livre', teinte: '#DFE0EE' },
  pratique: { icone: 'alliances', teinte: '#DDEBDA' },
  verite: { icone: 'loupe', teinte: '#DFE0EE' },
  idee: { icone: 'apprendre', teinte: '#F8EBCB' },
  avis: { icone: 'salut', teinte: '#FBE3D5' },
  annonce: { icone: 'nid', teinte: '#DDEBDA' },
  sejour: { icone: 'cercle', teinte: '#DDEBDA' },
  expert: { icone: 'mentor', teinte: '#DFE0EE' },
  salle: { icone: 'parler', teinte: '#DFE0EE' },
  video: { icone: 'veiller', teinte: '#EAD3BF' },
  radio: { icone: 'micro', teinte: '#EAD3BF' },
  pays: { icone: 'decouvrir', teinte: '#DDEBDA' },
  lieu: { icone: 'decouvrir', teinte: '#DDEBDA' },
  plat: { icone: 'nid', teinte: '#FBE3D5' },
  personnalite: { icone: 'mentor', teinte: '#F8EBCB' },
  opportunite: { icone: 'atelier', teinte: '#DDEBDA' },
  profil: { icone: 'salut', teinte: '#F3E1D3' },
  mot: { icone: 'ecouter', teinte: '#F3E1D3' },
  evenement: { icone: 'rencontrer', teinte: '#F8EBCB' },
} as const

export type SorteFil = keyof typeof SORTES_FIL

export const CLE_TETE_FIL: InjectionKey<ComputedRef<TeteFil | null>> = Symbol('tete-fil')
