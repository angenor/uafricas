/** Liste de points, sous un intertitre quand le document en donne un. */
export interface GroupePoints {
  titre?: string
  points: string[]
}

export interface InitiativeProjet {
  nom?: string
  annee?: number
  /** Page de la plateforme où l'initiative existe déjà. */
  vers?: string
  texte: string
}

export interface TexteProjet {
  titre: string
  problemes: GroupePoints[]
  objectifs: GroupePoints[]
  solutions: GroupePoints[]
  initiatives: InitiativeProjet[]
}

export interface TextesProjets {
  globaux: string[]
  projets: TexteProjet[]
}

/** Textes des dix projets, rédigés en français et en anglais (autres langues : français). */
export const useProjetsAfricans = () => {
  const { locale } = useI18n()

  const langueTextes = computed(() => (locale.value === 'en' ? 'en' : 'fr'))

  // Hors des messages d'interface : 80 Ko de texte n'ont pas à voyager avec chaque page.
  const chargerTextes = async (): Promise<TextesProjets> =>
    langueTextes.value === 'en'
      ? (await import('~/contenus/projets-africans/en.json')).default
      : (await import('~/contenus/projets-africans/fr.json')).default

  return { langueTextes, chargerTextes }
}
