/** Les activités de Librafrica (`donnees/activites.json` de la maquette). Les textes sont dans `librafrica.activites`. */
export const PROFILS_LIBRAFRICA = ['habitant', 'etu', 'prof', 'auteur', 'mairie', 'admin', 'asso', 'dev', 'entre', 'presse'] as const
type Profil = typeof PROFILS_LIBRAFRICA[number]
/** `vue` : l'écran, dans l'adresse. `grande` : carte sur deux colonnes. */
export interface ActiviteLibrafrica { cle: string, vue: string, grande?: boolean, profils: readonly Profil[] }

export const ACTIVITES_LIBRAFRICA: readonly { cle: string, activites: readonly ActiviteLibrafrica[] }[] = [
  { cle: 'comprendre', activites: [
    { cle: 'deviner', vue: 'deviner', profils: ['etu', 'prof', 'habitant'] },
    { cle: 'clair', vue: 'clair', profils: ['etu', 'prof', 'presse', 'auteur'] },
    { cle: 'partage', vue: 'partage', grande: true, profils: ['etu', 'prof', 'asso', 'dev', 'habitant'] },
    { cle: 'cousins', vue: 'cousins', grande: true, profils: ['mairie', 'admin', 'dev', 'prof', 'etu', 'entre', 'auteur'] },
  ] },
  { cle: 'revenir', activites: [
    { cle: 'seconde', vue: 'seconde', grande: true, profils: ['mairie', 'admin', 'dev', 'prof', 'asso', 'presse', 'auteur'] },
    { cle: 'langue', vue: 'langue', profils: ['mairie', 'asso', 'presse', 'auteur', 'habitant'] },
    { cle: 'perdu', vue: 'perdu', profils: ['prof', 'etu', 'asso', 'admin', 'habitant'] },
    { cle: 'adopter', vue: 'adopter', grande: true, profils: ['mairie', 'admin', 'dev', 'prof', 'asso', 'entre', 'presse'] },
  ] },
  { cle: 'loin', activites: [
    { cle: 'vrai', vue: 'vrai', grande: true, profils: ['mairie', 'admin', 'dev', 'asso', 'entre', 'auteur', 'habitant'] },
    { cle: 'demandes', vue: 'demandes', grande: true, profils: ['mairie', 'admin', 'dev', 'asso', 'entre', 'presse', 'habitant'] },
    { cle: 'sujet', vue: 'sujet', profils: ['etu', 'prof'] },
    { cle: 'concours', vue: 'concours', profils: ['etu', 'prof', 'presse', 'auteur', 'habitant'] },
  ] },
]

/** Une grande, deux petites, une grande : les rangées de trois colonnes restent pleines. */
export function zigzagLibrafrica(l: readonly ActiviteLibrafrica[]): ActiviteLibrafrica[] {
  const grandes = l.filter(a => a.grande)
  const petites = l.filter(a => !a.grande)
  return [grandes[0], petites[0], petites[1], grandes[1]].filter(a => !!a)
}
