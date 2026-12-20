/**
 * Les dix projets d'Africans World. Une bataille photo peut en servir un
 * (feature 016) : c'est une information d'affichage, stockée par son numéro
 * (`projet_servi`, de 1 à 10), d'où une liste ici et pas une table.
 *
 * `applications` : celles qui servent le projet (compte rendu de la réunion du
 * 3 décembre 2026), par identifiant de `navigation-modules.ts` ; `jeux` : servi
 * par les activités. Montrés sur `/africanphonie`, où l'intitulé est traduit.
 */
export const PROJETS_AFRICANS: Array<{ numero: number, libelle: string, applications: string[], jeux?: boolean }> = [
  { numero: 1, libelle: 'Libre circulation et ZLECAf', applications: ['afrozmarket', 'afripulse'] },
  { numero: 2, libelle: 'Observatoire de l\'intégration', applications: [] },
  { numero: 3, libelle: 'Marché numérique ZLECAf', applications: ['afrozmarket'] },
  { numero: 4, libelle: 'Contribution des diasporas', applications: ['diapertise'] },
  { numero: 5, libelle: 'Lutte contre la désinformation', applications: ['factcheck'] },
  { numero: 6, libelle: 'Mémoires des familles', applications: ['codimoi', 'humantech'] },
  { numero: 7, libelle: 'Héritage précolonial et moderne', applications: ['codimoi', 'africalive'] },
  { numero: 8, libelle: 'Pôle touristique africain', applications: ['afripulse'] },
  { numero: 9, libelle: 'Valeurs et bonnes pratiques', applications: ['goodways'], jeux: true },
  { numero: 10, libelle: 'Langues locales d\'Afrique', applications: ['afrolang'] },
]

/** Libellé d'un projet, chaîne vide quand aucun n'est servi. */
export const libelleProjet = (n?: number | null) =>
  n == null ? '' : (PROJETS_AFRICANS.find(p => p.numero === n)?.libelle ?? `Projet ${n}`)
