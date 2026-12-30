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
 *
 * Chaque écran dit quelle permission l'ouvre (`acces`, sur le groupe ou sur
 * l'entrée) : celle que le serveur exige pour sa liste. Le menu, ⌘K et le
 * middleware s'en servent pour ne montrer à un modérateur que ses écrans ;
 * la vraie garde reste celle du serveur.
 */

/** Clés servies par `GET /api/admin/a-traiter`. */
export type CleFileAdmin =
  | 'epreuves'
  | 'signalements_jeu'
  | 'contes'
  | 'participations'
  | 'repliques'
  | 'acteurs_zlecaf'
  | 'marche_comptes'
  | 'marche_seconds'
  | 'marche_donnees'
  | 'marche_desk'
  | 'annonces'
  | 'partenariats'
  | 'publicites'
  | 'experts'
  | 'identites'
  | 'bibliotheques'
  | 'humantech_recits'
  | 'humantech_signalements'
  | 'contributions'
  | 'contributions_signalees'
  | 'afripulse_envois'
  | 'afrodiapertise_envois'
  | 'afrodiapertise_signalements'
  | 'episodes'
  | 'propositions_medias'
  | 'medias_signales'
  | 'propositions_afrolang'
  | 'liens_afrolang'
  | 'mots_lexique'
  | 'suggestions_moderateur'
  | 'videos_africalive'
  | 'candidatures'
  | 'factcheck_signales'
  | 'sujets_factcheck'
  | 'codimoi_souvenirs'
  | 'codimoi_signalements'
  | 'codimoi_corrections'
  | 'goodways'
  | 'signalements_retrouve_amis'
  | 'afroconnect_fiches'
  | 'publications_fil'

/**
 * Permissions `ressource.action` dont une seule suffit. `ADMINISTRATEUR` :
 * réservé aux rôles admin et super_admin, quelle que soit la permission.
 */
export type AccesAdmin = readonly string[]
export const ADMINISTRATEUR = 'administrateur'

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
  /** Remplace l'accès du groupe. */
  acces?: AccesAdmin
}

export interface GroupeAdmin {
  libelle: string
  acces: AccesAdmin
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
        acces: ['fiche_pays.gerer'],
        entrees: [
          { libelle: 'Fiches territoires', icone: 'earth-africa', route: '/admin/profils-pays', motsCles: ['pays', 'profils', 'sites', 'recettes', 'personnalités'] },
          { libelle: 'Contributions', icone: 'clipboard-list', route: '/admin/profils-pays/contributions', acces: ['fiche_pays.moderer', 'fiche_pays.gerer'], file: 'contributions', attente: ['contribution aux fiches pays', 'contributions aux fiches pays'] },
          // La nouvelle page relit elle-même ses envois (/afripulse/moderation).
          { libelle: 'Envois de la page', icone: 'inbox', route: '/afripulse/moderation', acces: ['fiche_pays.moderer', 'fiche_pays.gerer'], file: 'afripulse_envois', attente: ['envoi Afripulse à relire', 'envois Afripulse à relire'], motsCles: ['afripulse', 'avis', 'mises en avant', 'publicité', 'prix'] },
          { libelle: 'Contributions signalées', icone: 'flag', route: '/admin/profils-pays/contributions-suspendues', acces: ['fiche_pays.moderer', 'fiche_pays.gerer'], file: 'contributions_signalees', attente: ['contribution suspendue par ses signalements', 'contributions suspendues par leurs signalements'] },
        ],
      },
      {
        libelle: 'Afrodiapertise',
        acces: ['expertise.valider', 'programme.modifier'],
        entrees: [
          // La page relit elle-même les annonces (« À vérifier » de /afrodiapertise/espace) ;
          // les fiches d'experts restent dans « Experts » (file `experts`).
          { libelle: 'Annonces à vérifier', icone: 'inbox', route: '/afrodiapertise/espace', file: 'afrodiapertise_envois', attente: ['annonce Afrodiapertise à vérifier', 'annonces Afrodiapertise à vérifier'], motsCles: ['diapertise', 'sabbafrica', 'emploi', 'congé sabbatique', 'offres'] },
          { libelle: 'Signalements', icone: 'flag', route: '/admin/afrodiapertise/signalements', file: 'afrodiapertise_signalements', attente: ['signalement Afrodiapertise', 'signalements Afrodiapertise'], motsCles: ['diapertise', 'sabbafrica', 'commentaires'] },
        ],
      },
      {
        libelle: 'Culture',
        acces: ['culture.voir'],
        entrees: [
          { libelle: 'Codimoi : proverbes et citations', icone: 'quote-left', route: '/admin/codimoi', motsCles: ['codi-moi'] },
          { libelle: 'Codimoi : souvenirs à relire', icone: 'images', route: '/admin/codimoi/memoire', file: 'codimoi_souvenirs', attente: ['souvenir à relire', 'souvenirs à relire'], motsCles: ['fiches', 'photos', 'rendez-vous', 'veillée'] },
          { libelle: 'Codimoi : signalements', icone: 'flag', route: '/admin/codimoi/memoire?file=signalements', file: 'codimoi_signalements', attente: ['signalement Codimoi', 'signalements Codimoi'] },
          { libelle: 'Codimoi : corrections', icone: 'pen', route: '/admin/codimoi/memoire?file=corrections', file: 'codimoi_corrections', attente: ['correction proposée', 'corrections proposées'] },
          { libelle: 'Centres culturels', icone: 'landmark', route: '/admin/centres-culturels' },
          { libelle: 'Programmations', icone: 'calendar-days', route: '/admin/programmations' },
        ],
      },
      {
        libelle: 'Gouvernance',
        acces: ['gouvernance.voir'],
        entrees: [
          { libelle: 'Afrofactcheck', icone: 'circle-check', route: '/admin/factcheck', file: 'factcheck_signales', filtre: { etat: 'suspendu' }, attente: ['publication Afrofactcheck suspendue par ses signalements', 'publications Afrofactcheck suspendues par leurs signalements'], motsCles: ['préjugés', 'vérification'] },
          { libelle: 'Afrofactcheck : sujets et jeux', icone: 'clipboard-check', route: '/admin/factcheck/sujets', file: 'sujets_factcheck', attente: ['sujet Afrofactcheck à relire', 'sujets Afrofactcheck à relire'], motsCles: ['idées reçues', 'factcheck', 'vote', 'duel', 'pagne', 'agent IA'] },
          { libelle: 'Goodways : bonnes pratiques', icone: 'thumbs-up', route: '/admin/goodways', file: 'goodways', attente: ['récit Goodways à vérifier', 'récits Goodways à vérifier'], motsCles: ['bonnes pratiques', 'goodhabits', 'preuve', 'limite', 'reprises'] },
          { libelle: 'Ideaforces : idées', icone: 'star', route: '/admin/idea-forces', motsCles: ['idées forces'] },
          { libelle: 'Ideaforces : vie de la page', icone: 'calendar-days', route: '/admin/ideaforces', motsCles: ['concours', 'consultation', 'signalements', 'récompenses', 'sponsors', 'observatoire', 'alertes', 'rapports'] },
        ],
      },
      {
        libelle: 'Médias',
        acces: ['media.voir'],
        entrees: [
          { libelle: 'Télévision', icone: 'tv', route: '/admin/television', motsCles: ['chaînes'] },
          { libelle: 'Radio', icone: 'radio', route: '/admin/radio', motsCles: ['stations'] },
          { libelle: 'Émissions', icone: 'film', route: '/admin/medias/emissions', motsCles: ['programmes'] },
          { libelle: 'Épisodes à valider', icone: 'clipboard-check', route: '/admin/medias/moderation-episodes', file: 'episodes', attente: ['épisode à valider', 'épisodes à valider'] },
          { libelle: 'Propositions médias', icone: 'inbox', route: '/admin/medias/propositions', file: 'propositions_medias', attente: ['proposition de média', 'propositions de médias'] },
          { libelle: 'Médias signalés', icone: 'flag', route: '/admin/medias/signalements', file: 'medias_signales', attente: ['média suspendu par ses signalements', 'médias suspendus par leurs signalements'] },
          { libelle: 'Vidafrica', icone: 'closed-captioning', route: '/admin/vidafrica', acces: ['media_content.voir'], motsCles: ['vidéos', 'sous-titres'] },
          { libelle: 'Bibliothèque', icone: 'book', route: '/admin/livres', acces: ['livre.voir'], motsCles: ['livres', 'publications'] },
          { libelle: 'Librafrica : notices', icone: 'link', route: '/admin/librafrica/notices', acces: ['livre.voir'], motsCles: ['librafrica', 'thèse', 'mémoire', 'dépôt ouvert', 'theses.fr', 'HAL'] },
          { libelle: 'Librafrica : droits', icone: 'flag', route: '/admin/librafrica/droits', acces: ['livre.voir'], motsCles: ['librafrica', 'signalement', 'droit d’auteur'] },
        ],
      },
      {
        libelle: 'Université',
        acces: ['programme.voir'],
        entrees: [
          { libelle: 'Formations', icone: 'chalkboard-user', route: '/admin/mooc', acces: ['mooc.voir'], motsCles: ['mooc', 'cours'] },
          { libelle: 'Facultés (INUDA)', icone: 'building-columns', route: '/admin/facultes' },
          { libelle: 'Écoles partenaires', icone: 'school', route: '/admin/ecoles-partenaires' },
          { libelle: "Programmes d'échange", icone: 'plane', route: '/admin/programmes', motsCles: ['sabbatiques'] },
          { libelle: 'Candidatures', icone: 'file-lines', route: '/admin/candidatures', file: 'candidatures', attente: ['candidature à un programme', 'candidatures à un programme'] },
        ],
      },
      {
        libelle: 'Innovation',
        acces: ['innovation.voir'],
        entrees: [
          { libelle: 'Innovations', icone: 'rocket', route: '/admin/innovations' },
          { libelle: 'Projets', icone: 'diagram-project', route: '/admin/projets' },
          { libelle: 'Africans International', icone: 'leaf', route: '/admin/africantives' },
        ],
      },
      {
        libelle: 'AfroLang',
        acces: ['afrolang.voir'],
        entrees: [
          { libelle: 'Salles publiques', icone: 'door-open', route: '/admin/salles' },
          { libelle: 'Salles privées', icone: 'lock', route: '/admin/salles-privees', acces: ['afrolang.modifier'] },
          { libelle: 'Sessions', icone: 'display', route: '/admin/sessions' },
          { libelle: 'Propositions de salles', icone: 'circle-check', route: '/admin/afrolang/propositions', file: 'propositions_afrolang', attente: ['proposition de salle AfroLang', 'propositions de salles AfroLang'] },
          { libelle: 'Modérateurs proposés', icone: 'user-plus', route: '/admin/afrolang/suggestions-moderateur', file: 'suggestions_moderateur', attente: ['modérateur AfroLang proposé', 'modérateurs AfroLang proposés'], acces: ['afrolang.modifier'], motsCles: ['candidats', 'suggestions'] },
          { libelle: 'Modérateurs attitrés', icone: 'user-shield', route: '/admin/afrolang/moderateurs', acces: ['afrolang.modifier'] },
          { libelle: 'Publications des salles', icone: 'file-lines', route: '/admin/afrolang/publications', acces: ['afrolang_publication.moderer', 'afrolang.modifier'], motsCles: ['documents', 'vidéos', 'ressources'] },
          { libelle: 'Liens à valider', icone: 'link', route: '/admin/afrolang/liens-externes', file: 'liens_afrolang', attente: ['lien Afrolang à valider', 'liens Afrolang à valider'], acces: ['afrolang_publication.moderer', 'afrolang.modifier'] },
          { libelle: 'Lexique', icone: 'book-open', route: '/admin/afrolang/lexique', file: 'mots_lexique', attente: ['mot du lexique Afrolang à valider', 'mots du lexique Afrolang à valider'], acces: ['afrolang_publication.moderer', 'afrolang.modifier'], motsCles: ['mots', 'dictionnaire', 'traduction'] },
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
        acces: ['jeu.gerer'],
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
        acces: ['jeu.gerer'],
        entrees: [
          { libelle: 'Contes du terroir', icone: 'book-open', route: '/admin/activites/contes', motsCles: ['veillée', 'griot'] },
          { libelle: 'Relecture des contes', icone: 'feather', route: '/admin/activites/contes/relecture', acces: ['conte.relire'], file: 'contes', attente: ['conte à relire', 'contes à relire'] },
        ],
      },
      {
        libelle: 'Concours et joutes',
        acces: ['jeu.gerer'],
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
        acces: ['jeu.gerer'],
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
        acces: ['jeu.gerer'],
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
        acces: ['evenement.voir'],
        entrees: [
          { libelle: 'Événements', icone: 'calendar', route: '/admin/evenements', motsCles: ['webinaires', 'streaming'] },
          { libelle: 'Vidéos Africalive', icone: 'video', route: '/admin/africalive/videos', acces: ['evenement.modifier'], file: 'videos_africalive', attente: ['vidéo Africalive à regarder', 'vidéos Africalive à regarder'], motsCles: ['africalive', 'solutions', 'youtube'] },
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
        // Publications libres du fil (étape 3) : premières publications et suspendues.
        libelle: 'Fil d\'actualité',
        acces: ['publication.moderer'],
        entrees: [
          { libelle: 'Publications du fil', icone: 'pen-to-square', route: '/admin/fil/publications', file: 'publications_fil', attente: ['publication du fil à relire', 'publications du fil à relire'], motsCles: ['fil', 'relecture', 'photos', 'signalements', 'modération'] },
          { libelle: 'Questions du fil', icone: 'circle-question', route: '/admin/fil/questions', motsCles: ['engager', 'invitations', 'votes', 'vérifier', 'cherché et absent'] },
        ],
      },
      {
        libelle: 'Membres',
        acces: ['utilisateur.voir'],
        entrees: [
          { libelle: 'Utilisateurs', icone: 'user', route: '/admin/utilisateurs', motsCles: ['membres', 'comptes'] },
          { libelle: "Pièces d'identité", icone: 'id-card', route: '/admin/identites', acces: ['identite.verifier'], file: 'identites', attente: ['pièce d\'identité à contrôler', 'pièces d\'identité à contrôler'], motsCles: ['passeport', 'vérification', 'point vert'] },
          { libelle: 'Experts', icone: 'user-tie', route: '/admin/experts', acces: ['expertise.voir'], file: 'experts', attente: ['candidature d\'expert', 'candidatures d\'experts'], motsCles: ['diapertise', 'expertise'] },
          { libelle: 'Bibliothèques humaines', icone: 'book-open', route: '/admin/bibliotheques-humaines', acces: ['bibliotheque_humaine.voir'], motsCles: ['humantech'] },
          { libelle: 'Demandes de bibliothèque humaine', icone: 'inbox', route: '/admin/bibliotheque/humaine', acces: ['bibliotheque_humaine.voir'], file: 'bibliotheques', attente: ['demande de bibliothèque humaine', 'demandes de bibliothèque humaine'] },
          { libelle: 'Récits de Humantech', icone: 'microphone', route: '/admin/humantech/recits', acces: ['bibliotheque_humaine.voir'], file: 'humantech_recits', attente: ['récit Humantech à écouter', 'récits Humantech à écouter'], motsCles: ['humantech', 'librafrica', 'voix', 'vidéo', 'enregistrement'] },
          { libelle: 'Demandes signalées de Humantech', icone: 'flag', route: '/admin/humantech/signalements', acces: ['bibliotheque_humaine.voir'], file: 'humantech_signalements', attente: ['demande Humantech signalée', 'demandes Humantech signalées'], motsCles: ['humantech', 'questions', 'abonnés'] },
          { libelle: 'Avis d’Afroconnect', motsCles: ['africonnect', 'retrouve amis', 'recherche'], icone: 'magnifying-glass', route: '/admin/retrouve-amis', acces: ['retrouve_amis.voir'] },
          { libelle: 'Signalements d’Afroconnect', icone: 'flag', route: '/admin/retrouve-amis/signalements', acces: ['retrouve_amis.voir'], file: 'signalements_retrouve_amis', attente: ['signalement Afroconnect', 'signalements Afroconnect'] },
          { libelle: 'Baobab d’Afroconnect', icone: 'tree', route: '/admin/retrouve-amis/baobab', acces: ['retrouve_amis.voir'], file: 'afroconnect_fiches', attente: ['fiche ou souvenir du baobab à relire', 'fiches et souvenirs du baobab à relire'], motsCles: ['personnalités', 'pratiques', 'lieux', 'afroconnect'] },
        ],
      },
      {
        libelle: 'Partenaires',
        acces: ['utilisateur.voir'],
        entrees: [
          { libelle: 'Demandes de partenariat', icone: 'handshake', route: '/admin/partenaires/demandes', file: 'partenariats', attente: ['demande de partenariat', 'demandes de partenariat'] },
          { libelle: 'Annonces du fil', icone: 'bullhorn', route: '/admin/partenaires/publicites', file: 'publicites', attente: ['annonce de partenaire à relire', 'annonces de partenaires à relire'], motsCles: ['publicités', 'sponsorisé'] },
          { libelle: 'Organisations', icone: 'building', route: '/admin/organisations' },
          { libelle: 'Partenariats', icone: 'file-contract', route: '/admin/partenariats' },
        ],
      },
      {
        libelle: 'AfroZmarket',
        acces: ['marketplace.voir'],
        entrees: [
          { libelle: 'Annonces du marché', icone: 'store', route: '/admin/annonces', file: 'annonces', filtre: { etat: 'en_attente' }, attente: ['annonce du marché en attente', 'annonces du marché en attente'], motsCles: ['marketplace'] },
          { libelle: 'Acteurs ZLECAf', icone: 'building', route: '/admin/zlecaf/acteurs', file: 'acteurs_zlecaf', attente: ['acteur AfroZmarket à vérifier', 'acteurs AfroZmarket à vérifier'], motsCles: ['annuaire', 'fiches'] },
          { libelle: 'Comptes suspendus', icone: 'user-shield', route: '/admin/zlecaf/confiance?onglet=comptes', file: 'marche_comptes', attente: ['compte AfroZmarket suspendu', 'comptes AfroZmarket suspendus'], motsCles: ['confiance', 'signalements', 'arnaque', 'exclure'] },
          { libelle: 'Seconds contrôles', icone: 'clipboard-check', route: '/admin/zlecaf/confiance?onglet=seconds', file: 'marche_seconds', attente: ['second contrôle AfroZmarket', 'seconds contrôles AfroZmarket'], motsCles: ['vérificateurs', 'compte vert'] },
          { libelle: 'Données à relire', icone: 'list-check', route: '/admin/zlecaf/confiance?onglet=donnees', file: 'marche_donnees', attente: ['information AfroZmarket à relire', 'informations AfroZmarket à relire'] },
          { libelle: 'Desk du marché', icone: 'comments', route: '/admin/zlecaf/confiance?onglet=desk', file: 'marche_desk', attente: ['question au desk AfroZmarket', 'questions au desk AfroZmarket'] },
          { libelle: 'Vérificateurs', icone: 'user-check', route: '/admin/zlecaf/confiance?onglet=verificateurs', motsCles: ['tiers', 'agrément', 'compte vert'] },
          { libelle: 'Opérateurs de paiement', icone: 'money-bill', route: '/admin/zlecaf/confiance?onglet=operateurs', motsCles: ['payer', 'mobile money', 'validation'] },
          { libelle: 'Filières par pays', icone: 'seedling', route: '/admin/zlecaf/filieres' },
          { libelle: 'Lancement par pays', icone: 'user-check', route: '/admin/zlecaf/lancement', motsCles: ['référents', 'ouvert', 'bientôt'] },
          { libelle: 'Revendications', icone: 'hand', route: '/admin/zlecaf/revendications', motsCles: ['c’est mon organisation', 'reprise de fiche'] },
          { libelle: 'Favoris', icone: 'heart', route: '/admin/annonces-favoris' },
        ],
      },
      {
        libelle: 'Engagement',
        acces: ['engagement.gerer'],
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
        acces: ['referentiel.voir'],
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
        acces: ['i18n.gerer'],
        entrees: [
          { libelle: 'Langues', icone: 'language', route: '/admin/traductions/langues' },
          { libelle: 'Clés à traduire', icone: 'key', route: '/admin/traductions/cles', motsCles: ['i18n'] },
        ],
      },
      {
        libelle: 'Accès et suivi',
        acces: ['utilisateur.voir'],
        entrees: [
          { libelle: 'Rôles et permissions', icone: 'shield-halved', route: '/admin/roles' },
          { libelle: "Journal d'audit", icone: 'clock-rotate-left', route: '/admin/audit', acces: ['audit.voir'], motsCles: ['logs', 'historique'] },
          { libelle: 'Statistiques', icone: 'chart-column', route: '/admin/statistiques', acces: [ADMINISTRATEUR], motsCles: ['tableau de bord', 'totaux', 'tendances', 'chiffres'] },
        ],
      },
    ],
  },
]

/** Toutes les entrées, à plat, avec leur espace et leur groupe. */
export interface EntreeSituee extends EntreeAdmin {
  espace: EspaceAdmin
  groupe: GroupeAdmin
  acces: AccesAdmin
}

export const ENTREES_ADMIN: EntreeSituee[] = ESPACES_ADMIN.flatMap(espace =>
  espace.groupes.flatMap(groupe => groupe.entrees.map(e => ({ ...e, espace, groupe, acces: e.acces ?? groupe.acces }))),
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
