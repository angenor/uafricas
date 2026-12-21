/**
 * Les dix projets d'Africans World. Une bataille photo peut en servir un
 * (feature 016) : c'est une information d'affichage, stockée par son numéro
 * (`projet_servi`, de 1 à 10), d'où une liste ici et pas une table.
 *
 * `slug` : adresse de la page du projet (`/africanphonie/<slug>`). `applications` :
 * celles que cite le document « 10 projets portés par Africans World » (décembre
 * 2026), par identifiant d'application ou de catégorie de `navigation-modules.ts`.
 * Les textes complets sont dans `contenus/projets-africans/{fr,en}.json`, dans le
 * MÊME ORDRE ; les intitulés courts, traduits, sous `menu.projets.p<numero>`.
 */
export interface ProjetAfricans {
  numero: number
  slug: string
  libelle: string
  applications: string[]
}

export const PROJETS_AFRICANS: ProjetAfricans[] = [
  { numero: 1, slug: 'libre-circulation-zlecaf', libelle: 'Libre circulation et ZLECAf', applications: ['afrozmarket', 'africans_international', 'novagouv', 'africalive'] },
  { numero: 2, slug: 'observatoire-integration', libelle: 'Observatoire de l\'intégration', applications: ['africalive', 'afripulse', 'codimoi'] },
  { numero: 3, slug: 'marche-numerique-zlecaf', libelle: 'Marché numérique ZLECAf', applications: ['afrozmarket', 'afripulse'] },
  { numero: 4, slug: 'contribution-diasporas', libelle: 'Contribution des diasporas', applications: ['diapertise', 'africalive', 'afripulse', 'codimoi'] },
  { numero: 5, slug: 'lutte-desinformation', libelle: 'Lutte contre la désinformation', applications: ['novagouv', 'codimoi'] },
  { numero: 6, slug: 'memoires-familles', libelle: 'Mémoires des familles', applications: ['codimoi', 'librafrica', 'humantech', 'mindshiftlab', 'africalive'] },
  { numero: 7, slug: 'heritage-precolonial-moderne', libelle: 'Héritage précolonial et moderne', applications: ['codimoi', 'librafrica', 'humantech', 'mindshiftlab', 'africalive'] },
  { numero: 8, slug: 'pole-touristique', libelle: 'Pôle touristique africain', applications: ['afripulse', 'africalive'] },
  { numero: 9, slug: 'valeurs-bonnes-pratiques', libelle: 'Valeurs et bonnes pratiques', applications: ['codimoi', 'librafrica', 'humantech', 'mindshiftlab', 'africalive'] },
  { numero: 10, slug: 'langues-locales', libelle: 'Langues locales d\'Afrique', applications: ['afrolang', 'africamood', 'africalive', 'afripulse', 'librafrica', 'humantech', 'mindshiftlab'] },
]

/** Libellé d'un projet, chaîne vide quand aucun n'est servi. */
export const libelleProjet = (n?: number | null) =>
  n == null ? '' : (PROJETS_AFRICANS.find(p => p.numero === n)?.libelle ?? `Projet ${n}`)
