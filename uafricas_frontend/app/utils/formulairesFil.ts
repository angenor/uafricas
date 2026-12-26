import type { SorteFil } from '~/utils/teteFil'
import { lienPreuve } from '~/utils/goodways'

/**
 * Les formulaires du fil (maquette v2, FORMULAIRES) : une question à la fois,
 * dans une fenêtre, sans quitter le fil. Chacun envoie à la route de son
 * application, celle qu'emploie déjà son formulaire complet ; le serveur
 * reste seul juge (auteur, état, relecture). Les textes vivent sous
 * `accueil.formulaires.<sorte>.*`.
 */
export type SorteFormulaire = 'proverbe' | 'mot' | 'verite' | 'idee' | 'pratique'

export interface ChampFil {
  id: string
  type: 'court' | 'long' | 'choix' | 'pays' | 'langue'
  obligatoire?: boolean
  min?: number
  max?: number
  /** Le champ a une phrase d'exemple (`<id>_exemple`). */
  exemple?: boolean
  /** Une adresse `https://` : la preuve d'une bonne pratique. */
  lien?: boolean
  /** Choix : valeur et clé i18n du libellé. */
  options?: Array<{ valeur: string, cle: string }>
}

export interface FormulaireFil {
  sorte: SorteFil
  /** Identifiant de l'application dans `utils/navigation-modules.ts`. */
  application: string
  /** Formulaire complet de l'application, pour aller plus loin. */
  complet: string
  champs: ChampFil[]
}

const CATEGORIES_IDEE = [
  'amelioration_gouvernance', 'education_formation', 'sante_publique', 'emploi_jeunes', 'environnement',
  'transport', 'union_africains', 'infrastructures', 'retour_cerveaux', 'union_diaspora', 'lutte_corruption',
  'urbanisation_durable', 'acces_energie', 'autre',
] as const

export const FORMULAIRES_FIL: Record<SorteFormulaire, FormulaireFil> = {
  proverbe: {
    sorte: 'proverbe',
    application: 'codimoi',
    complet: '/codi-moi',
    champs: [
      { id: 'texte', type: 'long', obligatoire: true, min: 8, max: 220, exemple: true },
      { id: 'sens', type: 'long', max: 400, exemple: true },
      { id: 'pays', type: 'pays' },
      { id: 'peuple', type: 'court', max: 60, exemple: true },
    ],
  },
  mot: {
    sorte: 'mot',
    application: 'afrolang',
    complet: '/afrolang/lexique?proposer=1',
    champs: [
      { id: 'mot', type: 'court', obligatoire: true, min: 1, max: 60, exemple: true },
      { id: 'sens', type: 'court', obligatoire: true, min: 1, max: 120, exemple: true },
      { id: 'langue', type: 'langue', obligatoire: true },
      { id: 'prononciation', type: 'court', max: 60, exemple: true },
    ],
  },
  verite: {
    sorte: 'verite',
    application: 'factcheck',
    complet: '/universite/gouvernance/factcheck?proposer=1',
    champs: [
      { id: 'texte', type: 'long', obligatoire: true, min: 10, max: 200, exemple: true },
      { id: 'realite', type: 'long', obligatoire: true, min: 10, max: 400, exemple: true },
      { id: 'source', type: 'court', max: 300, exemple: true },
    ],
  },
  idee: {
    sorte: 'idee',
    application: 'ideaforces',
    complet: '/universite/gouvernance/ideaforces?proposer=1',
    champs: [
      { id: 'theme', type: 'choix', obligatoire: true, options: CATEGORIES_IDEE.map(v => ({ valeur: v, cle: `universite.gouvernance.modale_ideaforces.categories.${v}` })) },
      { id: 'titre', type: 'court', obligatoire: true, min: 5, max: 150, exemple: true },
      { id: 'probleme', type: 'long', obligatoire: true, min: 20, max: 1500, exemple: true },
      { id: 'comment', type: 'long', obligatoire: true, min: 20, max: 3000, exemple: true },
      { id: 'pays', type: 'pays', obligatoire: true },
    ],
  },
  pratique: {
    sorte: 'pratique',
    application: 'goodways',
    complet: '/universite/gouvernance/goodways?proposer=1',
    champs: [
      { id: 'recit', type: 'long', obligatoire: true, min: 15, max: 500, exemple: true },
      { id: 'effet', type: 'court', obligatoire: true, min: 2, max: 200, exemple: true },
      { id: 'portee', type: 'choix', obligatoire: true, options: (['modeste', 'fort', 'exemplaire'] as const).map(v => ({ valeur: v, cle: `goodways.portee.${v}` })) },
      { id: 'ville', type: 'court', obligatoire: true, min: 2, max: 80, exemple: true },
      { id: 'pays', type: 'pays', obligatoire: true },
      // Une photo ou un document s'ajoutent dans le formulaire complet.
      { id: 'lien', type: 'court', obligatoire: true, max: 500, exemple: true, lien: true },
    ],
  },
}

/** Contrôle d'un champ avant de passer au suivant : la clé du message, ou null. */
export const verifierChampFil = (c: ChampFil, v: string | undefined): { cle: string, n?: number } | null => {
  const s = (v ?? '').trim()
  if (!s) return c.obligatoire ? { cle: 'accueil.formulaires.erreurs.vide' } : null
  if (c.min && s.length < c.min) return { cle: 'accueil.formulaires.erreurs.court', n: c.min }
  if (c.max && s.length > c.max) return { cle: 'accueil.formulaires.erreurs.long', n: c.max }
  if (c.lien && !lienPreuve(s)) return { cle: 'goodways.controle.suffit' }
  return null
}

/** Fenêtre ouverte : une seule à la fois, depuis « Publier », « S'engager » ou une carte. */
export const useFormulaireFil = () => {
  const formulaire = useState<SorteFormulaire | null>('fil-formulaire', () => null)
  return { formulaire, ouvrirFormulaire: (s: SorteFormulaire) => { formulaire.value = s } }
}
