/**
 * Navigation du back-office : UNE source pour le menu, le fil d'Ariane, la
 * recherche des écrans (⌘K) et la boîte « À traiter ».
 *
 * Le menu était rangé par module (14 groupes, 81 liens) ; il l'est désormais
 * par métier, en six espaces (lot 2 de
 * `documentations/back-office-fil-recherche-2026-12-13.html`). Une entrée qui
 * porte une `file` affiche le nombre d'éléments qui attendent une décision ;
 * ce nombre vient de `GET /api/admin/a-traiter`, dont la clé est le seul
 * contrat (`handlers/admin/dashboard.rs`).
 */

/** Clés servies par `GET /api/admin/a-traiter`. */
export type CleFileAdmin =
  | 'epreuves'
  | 'signalements_jeu'
  | 'contes'
  | 'participations'
  | 'repliques'
  | 'acteurs_zlecaf'
  | 'annonces'
  | 'partenariats'
  | 'publicites'
  | 'experts'
  | 'bibliotheques'
  | 'contributions'
  | 'contributions_signalees'
  | 'episodes'
  | 'propositions_medias'
  | 'medias_signales'
  | 'propositions_afrolang'
  | 'candidatures'
  | 'factcheck_signales'
  | 'signalements_retrouve_amis'

export interface EntreeAdmin {
  libelle: string
  icone: string
  route: string
  /** File de modération rattachée : son nombre s'affiche sur l'entrée. */
  file?: CleFileAdmin
  /** Ce que la file attend, en toutes lettres : « épreuves à revoir ». */
  attente?: [singulier: string, pluriel: string]
  /** Synonymes pour ⌘K (« points » trouve le barème). */
  motsCles?: string[]
  /** Filtres posés quand on ouvre l'écran DEPUIS sa file (tuile, « À traiter »). */
  filtre?: Record<string, string>
}

export interface GroupeAdmin {
  libelle: string
  entrees: EntreeAdmin[]
}

export interface EspaceAdmin {
  cle: string
  libelle: string
  icone: string
  groupes: GroupeAdmin[]
}

export const ESPACES_ADMIN: EspaceAdmin[] = [
  {
    cle: 'contenus',
    libelle: 'Contenus',
    icone: 'layer-group',
    groupes: [
      {
        libelle: 'Afripulse',
        entrees: [
          { libelle: 'Fiches territoires', icone: 'earth-africa', route: '/admin/profils-pays', motsCles: ['pays', 'profils', 'sites', 'recettes', 'personnalités'] },
          { libelle: 'Contributions', icone: 'clipboard-list', route: '/admin/profils-pays/contributions', file: 'contributions', attente: ['contribution aux fiches pays', 'contributions aux fiches pays'] },
          { libelle: 'Contributions signalées', icone: 'flag', route: '/admin/profils-pays/contributions-suspendues', file: 'contributions_signalees', attente: ['contribution suspendue par ses signalements', 'contributions suspendues par leurs signalements'] },
        ],
      },
      {
        libelle: 'Culture',
        entrees: [
          { libelle: 'Codi-Moi', icone: 'quote-left', route: '/admin/codimoi', motsCles: ['proverbes', 'citations'] },
          { libelle: 'Centres culturels', icone: 'landmark', route: '/admin/centres-culturels' },
          { libelle: 'Programmations', icone: 'calendar-days', route: '/admin/programmations' },
        ],
      },
      {
        libelle: 'Gouvernance',
        entrees: [
          { libelle: 'FactCheck', icone: 'circle-check', route: '/admin/factcheck', file: 'factcheck_signales', filtre: { etat: 'suspendu' }, attente: ['FactCheck suspendu par ses signalements', 'FactCheck suspendus par leurs signalements'], motsCles: ['préjugés', 'vérification'] },
          { libelle: 'Mauvaises pratiques', icone: 'triangle-exclamation', route: '/admin/bad-habits' },
          { libelle: 'Idées forces', icone: 'star', route: '/admin/idea-forces' },
        ],
      },
      {
        libelle: 'Médias',
        entrees: [
          { libelle: 'Télévision', icone: 'tv', route: '/admin/television', motsCles: ['chaînes'] },
          { libelle: 'Radio', icone: 'radio', route: '/admin/radio', motsCles: ['stations'] },
          { libelle: 'Émissions', icone: 'film', route: '/admin/medias/emissions', motsCles: ['programmes'] },
          { libelle: 'Épisodes à valider', icone: 'clipboard-check', route: '/admin/medias/moderation-episodes', file: 'episodes', attente: ['épisode à valider', 'épisodes à valider'] },
          { libelle: 'Propositions médias', icone: 'inbox', route: '/admin/medias/propositions', file: 'propositions_medias', attente: ['proposition de média', 'propositions de médias'] },
          { libelle: 'Médias signalés', icone: 'flag', route: '/admin/medias/signalements', file: 'medias_signales', attente: ['média suspendu par ses signalements', 'médias suspendus par leurs signalements'] },
          { libelle: 'Vidafrica', icone: 'closed-captioning', route: '/admin/vidafrica', motsCles: ['vidéos', 'sous-titres'] },
          { libelle: 'Bibliothèque', icone: 'book', route: '/admin/livres', motsCles: ['livres', 'publications'] },
        ],
      },
      {
        libelle: 'Université',
        entrees: [
          { libelle: 'Formations', icone: 'chalkboard-user', route: '/admin/mooc', motsCles: ['mooc', 'cours'] },
          { libelle: 'Facultés (INUDA)', icone: 'building-columns', route: '/admin/facultes' },
          { libelle: 'Écoles partenaires', icone: 'school', route: '/admin/ecoles-partenaires' },
          { libelle: "Programmes d'échange", icone: 'plane', route: '/admin/programmes', motsCles: ['sabbatiques'] },
          { libelle: 'Candidatures', icone: 'file-lines', route: '/admin/candidatures', file: 'candidatures', attente: ['candidature à un programme', 'candidatures à un programme'] },
        ],
      },
      {
        libelle: 'Innovation',
        entrees: [
          { libelle: 'Innovations', icone: 'rocket', route: '/admin/innovations' },
          { libelle: 'Projets', icone: 'diagram-project', route: '/admin/projets' },
          { libelle: 'Africantives', icone: 'leaf', route: '/admin/africantives' },
        ],
      },
      {
        libelle: 'AfroLang',
        entrees: [
          { libelle: 'Salles publiques', icone: 'door-open', route: '/admin/salles' },
          { libelle: 'Salles privées', icone: 'lock', route: '/admin/salles-privees' },
          { libelle: 'Sessions', icone: 'display', route: '/admin/sessions' },
          { libelle: 'Propositions de salles', icone: 'circle-check', route: '/admin/afrolang/propositions', file: 'propositions_afrolang', attente: ['proposition de salle AfroLang', 'propositions de salles AfroLang'] },
          { libelle: 'Modérateurs attitrés', icone: 'user-shield', route: '/admin/afrolang/moderateurs' },
          { libelle: 'Liens externes', icone: 'link', route: '/admin/afrolang/liens-externes' },
        ],
      },
    ],
  },
  {
    cle: 'jeu',
    libelle: 'Jeu',
    icone: 'gamepad',
    groupes: [
      {
        libelle: 'Épreuves',
        entrees: [
          { libelle: 'Revue des épreuves', icone: 'list-check', route: '/admin/activites/revue', file: 'epreuves', attente: ['épreuve à revoir', 'épreuves à revoir'], motsCles: ['candidates', 'dériver', 'valider'] },
          { libelle: 'Épreuves', icone: 'circle-question', route: '/admin/activites/epreuves', motsCles: ['questions'] },
          { libelle: 'Signalements du jeu', icone: 'flag', route: '/admin/activites/signalements', file: 'signalements_jeu', attente: ['épreuve signalée par un joueur', 'épreuves signalées par des joueurs'] },
          { libelle: 'Couverture du Tour', icone: 'earth-africa', route: '/admin/activites/couverture-tour', motsCles: ['tour d\'afrique'] },
          { libelle: 'Règles du jeu', icone: 'sliders', route: '/admin/activites/regles', motsCles: ['primes', 'réglages'] },
        ],
      },
      {
        libelle: 'Contes',
        entrees: [
          { libelle: 'Contes du terroir', icone: 'book-open', route: '/admin/activites/contes', motsCles: ['veillée', 'griot'] },
          { libelle: 'Relecture des contes', icone: 'feather', route: '/admin/activites/contes/relecture', file: 'contes', attente: ['conte à relire', 'contes à relire'] },
        ],
      },
      {
        libelle: 'Concours et joutes',
        entrees: [
          { libelle: 'Concours', icone: 'images', route: '/admin/activites/concours', motsCles: ['tournois', 'photos'] },
          { libelle: 'Participations', icone: 'image', route: '/admin/activites/participations', file: 'participations', attente: ['participation de concours', 'participations de concours'] },
          { libelle: 'Batailles', icone: 'hand-fist', route: '/admin/activites/batailles' },
          { libelle: 'Joutes', icone: 'shield-halved', route: '/admin/activites/joutes' },
          { libelle: 'Répliques', icone: 'comments', route: '/admin/activites/repliques', file: 'repliques', attente: ['réplique de joute', 'répliques de joute'] },
          { libelle: 'Alliances', icone: 'handshake', route: '/admin/activites/alliances', motsCles: ['plaisanterie'] },
        ],
      },
      {
        libelle: 'Joueurs',
        entrees: [
          { libelle: 'Joueurs', icone: 'users', route: '/admin/activites/joueurs', motsCles: ['scores'] },
        ],
      },
    ],
  },
  {
    cle: 'agenda',
    libelle: 'Agenda',
    icone: 'calendar-days',
    groupes: [
      {
        libelle: 'Rendez-vous du jeu',
        entrees: [
          { libelle: "Journées d'un pays", icone: 'calendar-day', route: '/admin/activites/journees' },
          { libelle: 'Grand Quiz', icone: 'list-ol', route: '/admin/activites/quiz' },
          { libelle: 'Matchs en direct', icone: 'tower-broadcast', route: '/admin/activites/directs' },
          { libelle: 'Défis', icone: 'calendar-days', route: '/admin/activites/defis', motsCles: ['défi du jour', 'semaine'] },
          { libelle: 'Saisons', icone: 'trophy', route: '/admin/activites/saisons', motsCles: ['championship'] },
          { libelle: "Fresques d'Afrique", icone: 'palette', route: '/admin/activites/fresques' },
        ],
      },
      {
        libelle: 'Plateforme',
        entrees: [
          { libelle: 'Événements', icone: 'calendar', route: '/admin/evenements', motsCles: ['webinaires', 'streaming'] },
        ],
      },
    ],
  },
  {
    cle: 'communaute',
    libelle: 'Communauté et économie',
    icone: 'users',
    groupes: [
      {
        libelle: 'Membres',
        entrees: [
          { libelle: 'Utilisateurs', icone: 'user', route: '/admin/utilisateurs', motsCles: ['membres', 'comptes'] },
          { libelle: 'Experts', icone: 'user-tie', route: '/admin/experts', file: 'experts', attente: ['candidature d\'expert', 'candidatures d\'experts'], motsCles: ['diapertise', 'expertise'] },
          { libelle: 'Bibliothèques humaines', icone: 'book-open', route: '/admin/bibliotheques-humaines', motsCles: ['humantech'] },
          { libelle: 'Demandes de bibliothèque humaine', icone: 'inbox', route: '/admin/bibliotheque/humaine', file: 'bibliotheques', attente: ['demande de bibliothèque humaine', 'demandes de bibliothèque humaine'] },
          { libelle: 'Retrouve Amis', icone: 'magnifying-glass', route: '/admin/retrouve-amis' },
          { libelle: 'Signalements Retrouve Amis', icone: 'flag', route: '/admin/retrouve-amis/signalements', file: 'signalements_retrouve_amis', attente: ['signalement Retrouve Amis', 'signalements Retrouve Amis'] },
        ],
      },
      {
        libelle: 'Partenaires',
        entrees: [
          { libelle: 'Demandes de partenariat', icone: 'handshake', route: '/admin/partenaires/demandes', file: 'partenariats', attente: ['demande de partenariat', 'demandes de partenariat'] },
          { libelle: 'Annonces du fil', icone: 'bullhorn', route: '/admin/partenaires/publicites', file: 'publicites', attente: ['annonce de partenaire à relire', 'annonces de partenaires à relire'], motsCles: ['publicités', 'sponsorisé'] },
          { libelle: 'Organisations', icone: 'building', route: '/admin/organisations' },
          { libelle: 'Partenariats', icone: 'file-contract', route: '/admin/partenariats' },
        ],
      },
      {
        libelle: 'AfroZMarket',
        entrees: [
          { libelle: 'Annonces du marché', icone: 'store', route: '/admin/annonces', file: 'annonces', filtre: { etat: 'en_attente' }, attente: ['annonce du marché en attente', 'annonces du marché en attente'], motsCles: ['marketplace'] },
          { libelle: 'Acteurs ZLECAf', icone: 'building', route: '/admin/zlecaf/acteurs', file: 'acteurs_zlecaf', attente: ['acteur AfroZMarket à vérifier', 'acteurs AfroZMarket à vérifier'], motsCles: ['annuaire', 'fiches'] },
          { libelle: 'Filières par pays', icone: 'seedling', route: '/admin/zlecaf/filieres' },
          { libelle: 'Lancement par pays', icone: 'user-check', route: '/admin/zlecaf/lancement', motsCles: ['référents', 'ouvert', 'bientôt'] },
          { libelle: 'Revendications', icone: 'hand', route: '/admin/zlecaf/revendications', motsCles: ['c’est mon organisation', 'reprise de fiche'] },
          { libelle: 'Favoris', icone: 'heart', route: '/admin/annonces-favoris' },
        ],
      },
      {
        libelle: 'Engagement',
        entrees: [
          { libelle: 'Barème', icone: 'sliders', route: '/admin/engagement/regles', motsCles: ['points', 'règles'] },
          { libelle: 'Catégories de points', icone: 'layer-group', route: '/admin/engagement/categories' },
          { libelle: 'Niveaux', icone: 'medal', route: '/admin/engagement/niveaux', motsCles: ['statuts'] },
          { libelle: 'Badges', icone: 'award', route: '/admin/engagement/badges' },
          { libelle: 'Journal des points', icone: 'list', route: '/admin/engagement/journal' },
          { libelle: 'Cadeaux', icone: 'gift', route: '/admin/engagement/cadeaux' },
          { libelle: 'Transactions', icone: 'receipt', route: '/admin/engagement/transactions', motsCles: ['paiements'] },
        ],
      },
    ],
  },
  {
    cle: 'reglages',
    libelle: 'Réglages',
    icone: 'gear',
    groupes: [
      {
        libelle: 'Référentiels',
        entrees: [
          { libelle: 'Territoires', icone: 'globe', route: '/admin/pays', motsCles: ['pays'] },
          { libelle: 'Domaines et secteurs', icone: 'layer-group', route: '/admin/domaines' },
          { libelle: 'Catégories de contenu', icone: 'folder-tree', route: '/admin/categories' },
          { libelle: 'Tags', icone: 'tags', route: '/admin/tags' },
          { libelle: 'Médiathèque', icone: 'photo-film', route: '/admin/medias' },
          { libelle: 'Spécialités', icone: 'book-open', route: '/admin/specialites' },
        ],
      },
      {
        libelle: 'Traductions',
        entrees: [
          { libelle: 'Langues', icone: 'language', route: '/admin/traductions/langues' },
          { libelle: 'Clés à traduire', icone: 'key', route: '/admin/traductions/cles', motsCles: ['i18n'] },
        ],
      },
      {
        libelle: 'Accès et suivi',
        entrees: [
          { libelle: 'Rôles et permissions', icone: 'shield-halved', route: '/admin/roles' },
          { libelle: "Journal d'audit", icone: 'clock-rotate-left', route: '/admin/audit', motsCles: ['logs', 'historique'] },
          { libelle: 'Statistiques', icone: 'chart-column', route: '/admin/statistiques', motsCles: ['tableau de bord', 'totaux', 'tendances', 'chiffres'] },
        ],
      },
    ],
  },
]

/** Toutes les entrées, à plat, avec leur espace et leur groupe. */
export interface EntreeSituee extends EntreeAdmin {
  espace: EspaceAdmin
  groupe: GroupeAdmin
}

export const ENTREES_ADMIN: EntreeSituee[] = ESPACES_ADMIN.flatMap(espace =>
  espace.groupes.flatMap(groupe => groupe.entrees.map(e => ({ ...e, espace, groupe }))),
)

/** Les entrées qui portent une file, dans l'ordre du menu. */
export const FILES_ADMIN = ENTREES_ADMIN.filter((e): e is EntreeSituee & { file: CleFileAdmin } => !!e.file)

/**
 * L'entrée du menu qui contient l'adresse : la plus longue route préfixe.
 * `/admin/activites/contes/relecture` donne « Relecture des contes », pas
 * « Contes du terroir ».
 */
export function entreePourChemin(chemin: string): EntreeSituee | null {
  let meilleure: EntreeSituee | null = null
  for (const e of ENTREES_ADMIN) {
    if (chemin === e.route || chemin.startsWith(`${e.route}/`)) {
      if (!meilleure || e.route.length > meilleure.route.length) meilleure = e
    }
  }
  return meilleure
}

/** Libellé d'un segment d'adresse qui suit l'entrée du menu. */
export function libelleSegment(segment: string): string {
  if (['create', 'nouveau', 'nouvelle', 'creer'].includes(segment)) return 'Nouveau'
  if (['edit', 'modifier'].includes(segment)) return 'Modifier'
  if (/^[0-9a-f-]{8,}$/i.test(segment) || /^\d+$/.test(segment)) return 'Fiche'
  const texte = decodeURIComponent(segment).replace(/-/g, ' ')
  return texte.charAt(0).toUpperCase() + texte.slice(1)
}

/** Lien d'une file : l'écran, déjà filtré sur ce qui attend. */
export function lienFile(entree: EntreeAdmin): string | { path: string, query: Record<string, string> } {
  return entree.filtre ? { path: entree.route, query: entree.filtre } : entree.route
}
