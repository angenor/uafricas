/** Valeurs de Librafrica telles que la base les tient (back-office). */

/** Types du formulaire public ; un document plus ancien peut en porter un autre. */
export const TYPES_LIVRE = ['Livre', 'Article de revue', 'Rapport', 'Roman', 'Thèse', 'Mémoire', 'Autre'] as const

export const ACCES_LIVRE = [
  { value: 'lecture_seule', label: 'Lecture seule' },
  { value: 'lecture_telechargement', label: 'Téléchargeable' },
] as const

export const libelleAccesLivre = (acces: string) => ACCES_LIVRE.find(a => a.value === acces)?.label ?? acces

export const ORIGINES_LIVRE: Record<string, string> = {
  ancien: 'Déposé avant décembre 2026',
  auteur: 'Proposé par l\'auteur',
  equipe: 'Saisi par l\'équipe',
  releve: 'Relevé, auteur pas encore venu',
}
