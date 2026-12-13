/**
 * Les dix projets d'Africans World. Une bataille photo peut en servir un
 * (feature 016) : c'est une information d'affichage, stockée par son numéro
 * (`projet_servi`, de 1 à 10), d'où une liste ici et pas une table.
 */
export const PROJETS_AFRICANS: Array<{ numero: number, libelle: string }> = [
  { numero: 1, libelle: 'Libre circulation et ZLECAf' },
  { numero: 2, libelle: 'Observatoire de l\'intégration' },
  { numero: 3, libelle: 'Marché numérique ZLECAf' },
  { numero: 4, libelle: 'Contribution des diasporas' },
  { numero: 5, libelle: 'Lutte contre la désinformation' },
  { numero: 6, libelle: 'Mémoires des familles' },
  { numero: 7, libelle: 'Héritage précolonial et moderne' },
  { numero: 8, libelle: 'Pôle touristique africain' },
  { numero: 9, libelle: 'Valeurs et bonnes pratiques' },
  { numero: 10, libelle: 'Langues locales d\'Afrique' },
]

/** Libellé d'un projet, chaîne vide quand aucun n'est servi. */
export const libelleProjet = (n?: number | null) =>
  n == null ? '' : (PROJETS_AFRICANS.find(p => p.numero === n)?.libelle ?? `Projet ${n}`)
