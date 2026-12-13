/**
 * Catalogue des jeux hors quiz, et les applications où chacun a sa place
 * (demande d'Issa du 2026-12-03 : un même jeu peut paraître à plusieurs
 * endroits). Sert au panneau « Activités » des applications et à la
 * proposition « Tu veux jouer ? » après la connexion.
 *
 * Les quiz par thème restent servis par `GET /api/jeu/modules` : un module
 * fermé par l'administration n'y paraît pas.
 */

export interface JeuCatalogue {
  vers: string
  icone: string
  titre: string
  phrase: string
  /** Codes des applications qui l'affichent dans leur panneau. */
  applications: string[]
  /** Proposé dans « Tu veux jouer ? ». */
  propose?: boolean
}

export const CATALOGUE_JEUX: JeuCatalogue[] = [
  { vers: '/activites/tour-afrique', icone: 'fa-solid fa-route', titre: 'Le Tour d’Afrique', phrase: 'Traversez le continent pays par pays.', applications: ['afripulse'], propose: true },
  { vers: '/activites/pose-le-pays', icone: 'fa-solid fa-location-dot', titre: 'Pose le pays', phrase: 'Situez les pays sur la carte.', applications: ['afripulse'], propose: true },
  { vers: '/activites/pays-mystere', icone: 'fa-solid fa-magnifying-glass-location', titre: 'Pays mystère', phrase: 'Chaud ou froid : six essais pour le trouver.', applications: ['afripulse'], propose: true },
  { vers: '/activites/puzzle', icone: 'fa-solid fa-puzzle-piece', titre: 'Puzzle de la carte', phrase: 'Reconstituez une région pièce par pièce.', applications: ['afripulse'] },
  { vers: '/activites/visites', icone: 'fa-solid fa-compass', titre: 'Visites guidées', phrase: 'Un site, arrêt par arrêt, avec le griot.', applications: ['afripulse', 'afroculture'], propose: true },
  { vers: '/activites/cuisine', icone: 'fa-solid fa-utensils', titre: 'En cuisine', phrase: 'Faire le marché, comprendre un plat.', applications: ['afripulse'], propose: true },
  { vers: '/activites/decouvertes', icone: 'fa-solid fa-flask', titre: 'Les Découvertes', phrase: 'L’atelier des inventeurs d’Afrique et de la diaspora.', applications: ['afripulse'], propose: true },
  { vers: '/activites/contes', icone: 'fa-solid fa-book-open', titre: 'Contes du terroir', phrase: 'Un conte scène par scène, à la veillée.', applications: ['codimoi', 'afroculture'], propose: true },
  { vers: '/activites/memoire-des-familles', icone: 'fa-solid fa-images', titre: 'Mémoire des familles', phrase: 'Les photos et récits des familles.', applications: ['codimoi'] },
  { vers: '/activites/joutes', icone: 'fa-solid fa-feather', titre: 'Bataille des alliances', phrase: 'Joutes amicales entre peuples alliés.', applications: ['codimoi'] },
  { vers: '/activites/concours', icone: 'fa-solid fa-camera', titre: 'Concours', phrase: 'Une photo, un vote à l’aveugle, un podium.', applications: [] },
  { vers: '/activites/langues', icone: 'fa-solid fa-comments', titre: 'Langue d’Afrique', phrase: 'Une langue : cochez tous les pays où on la parle.', applications: ['afrolang'], propose: true },
  // Alliances : épreuves en relecture avant publication (seed 023).
  { vers: '/activites/alliances', icone: 'fa-solid fa-handshake', titre: 'Alliances à plaisanterie', phrase: 'Retrouvez les alliés d’un peuple.', applications: ['codimoi'] },
  { vers: '/activites/regards', icone: 'fa-solid fa-eye', titre: 'Quatre regards, un mot', phrase: 'Quatre photos, un mot à trouver.', applications: [], propose: true },
]

export const jeuxDeLApplication = (application: string) =>
  CATALOGUE_JEUX.filter(j => j.applications.includes(application))
