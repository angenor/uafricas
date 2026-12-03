# Feature Specification: Le direct — Match en direct et Grand Quiz

**Feature Branch**: `018-direct-match-quiz`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Lot 3 de la gamification : le direct. Match en direct pays contre pays (avec option vidéo entre deux créateurs), joué d'abord aux voix gratuites, les cadeaux venant avec le paiement réel ; Grand Quiz du dimanche en direct à élimination."

## Contexte

Les Lots 1 et 2 ont apporté des affrontements à la journée : batailles photo, tournois, joutes, ligues. Il manque le **rendez-vous** : un moment fixe où la communauté se retrouve en même temps, dont on parle avant et après. C'est le Lot 3 de la proposition « Activités Africans, version 2 ».

Il s'inspire de deux formats :
- **les matchs en direct de TikTok** : deux camps, un chrono, une barre de score, un sprint final ;
- **HQ Trivia** : une question à la fois pour tout le monde, une erreur élimine.

Il tire les leçons de la fermeture de HQ Trivia : pas de vidéo obligatoire et pas de gain en argent.

### Décisions prises par le porteur du projet (2026-12-03)

- **Voix gratuites d'abord.** Le Match en direct se joue aux voix gratuites. Les cadeaux (Gô, Boro, Digbate, Lass, Viemogo) n'y entreront qu'une fois le paiement réel branché (CinetPay), sans refaire le match.
- **Deux formats de match.** Le format par défaut est « pays contre pays », sans vidéo. En option, deux créateurs se filment en direct, chacun représentant son pays, et le public les départage.
- **Grand Quiz en direct à élimination.** Un rendez-vous fixe et des questions de 10 secondes. Une erreur ou une absence de réponse élimine, et les pays sont classés par survivants.

### Décisions héritées

- **H2** : aucun point d'engagement pour le jeu ; seuls le score de jeu et la réputation évoluent.
- **Aucun gain en argent**, aucun hasard payant : pas de qualification possible en jeu d'argent.
- **Aucune tâche de fond** : le déroulé se calcule à partir de l'heure du serveur, à la lecture.
- **Anti-fraude** : la voix d'un compte créé après l'ouverture d'un match est enregistrée sans être comptée.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Soutenir son pays dans un Match en direct (Priority: P1)

L'administration programme un match, par exemple « Côte d'Ivoire contre Sénégal : le plus beau pagne », le dimanche à 18 h, pour 5 minutes.

**Avant le match**, la carte s'affiche dans le fil et sur la page Activités avec un compte à rebours.

**Pendant le match** :
- la page montre les deux camps, le chrono et une barre de score qui bouge toutes les quelques secondes ;
- un membre donne sa voix gratuite à un camp, une fois par match ;
- pendant la dernière minute (le « sprint »), une voix compte double.

**À la fin**, le camp vainqueur est annoncé et une carte de résultat passe dans le fil.

**Why this priority** : c'est l'événement qui crée le rendez-vous et la fierté de camp. Il est jouable dès aujourd'hui, sans paiement.

**Independent Test** : programmer un match qui commence dans une minute, voter avec plusieurs comptes avant et pendant le sprint, et vérifier les points, la mise à jour du score, la clôture et la carte de résultat.

**Acceptance Scenarios** :

1. **Given** un match programmé, **When** le fil ou la page Activités se charge avant son début, **Then** la carte annonce le match avec un compte à rebours, et le vote est fermé.
2. **Given** un match en cours, **When** un membre actif choisit un camp, **Then** sa voix est enregistrée, vaut 1 point (2 pendant le sprint), et il ne peut plus voter dans ce match.
3. **Given** un match en cours, **When** la page est ouverte, **Then** le score des deux camps, le chrono et le nombre de soutiens se mettent à jour au plus toutes les 3 secondes, sans rechargement.
4. **Given** l'heure de fin passée, **When** quiconque consulte le match, **Then** le camp qui a le plus de points est déclaré vainqueur (égalité possible), et plus aucune voix n'est acceptée.
5. **Given** un visiteur non connecté, **When** il tape un camp, **Then** il est invité à se connecter et ramené au match.

---

### User Story 2 - Le Grand Quiz du dimanche (Priority: P1)

L'administration programme un Grand Quiz, par exemple dimanche à 20 h : 15 questions tirées des épreuves du jeu, 10 secondes par question.

**Avant le début**, un membre s'inscrit. À l'heure dite, la même question s'affiche pour tous ; il répond avant la fin du chrono. Une bonne réponse le maintient en jeu, une mauvaise ou une absence de réponse l'élimine : il continue de regarder sans pouvoir répondre.

Après chaque question, l'écran montre la bonne réponse, la part de joueurs qui l'ont trouvée et le nombre de survivants par pays. À la fin, les survivants sont les vainqueurs et les pays sont classés par nombre de survivants.

**Why this priority** : c'est le rendez-vous hebdomadaire de masse. Il valorise les épreuves déjà écrites et sert les projets 1 (ZLECAf), 5 (désinformation) et 7 (héritage).

**Independent Test** : programmer un quiz de 5 questions qui commence dans une minute, inscrire 4 comptes, faire répondre juste, faux, puis ne pas répondre, et vérifier éliminations, révélation, survivants et classement des pays.

**Acceptance Scenarios** :

1. **Given** un quiz programmé, **When** un membre s'inscrit avant la fin de la première question, **Then** il est inscrit avec le pays de son profil, figé pour ce quiz ; une inscription plus tardive le fait seulement spectateur.
2. **Given** une question en cours, **When** l'écran l'affiche, **Then** il montre l'énoncé, les propositions et le temps restant, jamais la bonne réponse.
3. **Given** un joueur en jeu, **When** il répond dans les temps, **Then** sa réponse est enregistrée une seule fois ; une bonne réponse le garde en jeu, une mauvaise l'élimine à cette question.
4. **Given** un joueur en jeu qui ne répond pas, **When** la question se termine, **Then** il est éliminé à cette question.
5. **Given** la fin d'une question, **When** la pause s'affiche, **Then** elle révèle la bonne réponse, la part de bonnes réponses et les survivants par pays.
6. **Given** la dernière question terminée, **When** quiconque consulte le quiz, **Then** il voit les survivants (les vainqueurs) et le classement des pays par survivants, puis par nombre total de bonnes réponses.
7. **Given** une réponse envoyée après la fin du chrono (au-delà d'une tolérance réseau de 2 secondes), **When** elle arrive, **Then** elle est refusée.

---

### User Story 3 - Le match vidéo entre deux créateurs (Priority: P2)

En option, l'administration désigne deux créateurs, chacun représentant un camp. À l'heure du match, ils se filment en direct. Les spectateurs voient les deux vidéos côte à côte au-dessus de la barre de score et votent comme dans un match sans vidéo. Un spectateur dont la connexion est faible peut passer en « score seul ».

**Why this priority** : plus spectaculaire, mais plus lourd en bande passante et en modération. Il prolonge US1 sans le conditionner.

**Independent Test** : programmer un match vidéo avec deux comptes créateurs, les connecter, ouvrir la page en spectateur, vérifier les deux vidéos, le vote et la bascule « score seul ».

**Acceptance Scenarios** :

1. **Given** un match vidéo en cours, **When** un créateur désigné ouvre la page, **Then** il peut publier sa caméra et son micro ; aucun autre membre ne le peut.
2. **Given** un spectateur, **When** il ouvre la page, **Then** il voit les vidéos des créateurs connectés, et la barre de score fonctionne même si les vidéos ne chargent pas.
3. **Given** l'administration, **When** un créateur dérape, **Then** elle peut couper son micro ou l'exclure du direct.
4. **Given** le match terminé, **When** la fin est atteinte, **Then** la salle vidéo se ferme.

---

### User Story 4 - Les rendez-vous dans le fil et sur la page Activités (Priority: P1)

Le fil et la section « En ce moment » de la page Activités annoncent :
- les matchs et Grands Quiz des prochaines 24 heures, avec compte à rebours ;
- ceux qui sont en cours, avec un accès direct ;
- leurs résultats dans les 48 heures qui suivent la fin.

**Why this priority** : un rendez-vous qu'on ne voit pas venir n'a pas de public.

**Independent Test** : programmer un match et un quiz dans les 24 heures, charger le fil et la page Activités, puis vérifier les annonces, l'accès pendant le direct et le résultat après.

**Acceptance Scenarios** :

1. **Given** un rendez-vous dans les 24 heures, **When** le fil se charge, **Then** une carte l'annonce avec un compte à rebours, au plus une carte de match et une de quiz à la fois.
2. **Given** un rendez-vous en cours, **When** la page Activités se charge, **Then** il apparaît en tête de « En ce moment ».
3. **Given** un rendez-vous terminé depuis moins de 48 heures, **When** le fil se charge, **Then** une carte de résultat l'annonce.

---

### User Story 5 - L'administration programme les rendez-vous (Priority: P1)

L'administration programme les rendez-vous :
- **un match** : titre, thème, deux pays, format (sans vidéo ou avec créateurs), début, durée de 3 à 30 minutes ;
- **un Grand Quiz** : titre, début, nombre de questions de 5 à 30, durée d'une question de 8 à 20 secondes, modules d'où tirer les questions.

À la publication d'un quiz, les questions sont tirées parmi les épreuves jouables à choix ; la liste n'est jamais exposée avant leur passage. Un rendez-vous publié peut être annulé tant qu'il n'a pas commencé.

**Independent Test** : créer, publier, puis annuler un match et un quiz, en vérifiant les refus (dates passées, pays identiques, pas assez d'épreuves).

**Acceptance Scenarios** :

1. **Given** un quiz publié, **When** le système tire les questions, **Then** il en retient le nombre demandé parmi les épreuves jouables à choix des modules choisis, et refuse la publication s'il n'y en a pas assez.
2. **Given** un match, **When** les deux pays sont identiques, ou le format vidéo sans deux créateurs distincts, **Then** la publication est refusée.
3. **Given** un rendez-vous commencé, **When** l'administration tente de le modifier ou de l'annuler, **Then** c'est refusé.

---

### Edge Cases

- **Deux voix au même instant** pour le même membre : une seule est enregistrée.
- **Voix à la toute fin** : une voix reçue après l'heure de fin est refusée, l'heure de référence étant celle du serveur.
- **Compte créé pendant le match** : sa voix est enregistrée mais ne compte pas, sans qu'il le sache.
- **Égalité de points** : le match est déclaré nul.
- **Joueur qui perd la connexion** pendant le quiz : s'il ne répond pas à temps, il est éliminé, comme une absence de réponse. La tolérance réseau de 2 secondes ne s'applique qu'à une réponse envoyée dans le temps.
- **Personne ne survit** au quiz : les derniers éliminés (à la question la plus avancée) sont déclarés vainqueurs ex aequo.
- **Épreuve retirée entre le tirage et son passage** : la question est neutralisée, personne n'est éliminé, et le quiz continue.
- **Quiz sans aucun inscrit** : il se déroule sans joueur et se termine sans vainqueur.
- **Créateur absent** d'un match vidéo : le match a lieu quand même, en score seul pour ce camp.
- **Faible connexion** : la page interroge un état très léger ; les vidéos sont optionnelles.

## Requirements *(mandatory)*

### Functional Requirements

**Match en direct**

- **FR-001** : L'administration MUST pouvoir programmer un match avec : titre, thème, pays du camp A, pays du camp B (distincts), format (`pays` ou `createurs`), créateurs A et B (format `createurs`, distincts), heure de début, durée (3 à 30 minutes, 5 par défaut), durée du sprint (30 à 120 secondes, 60 par défaut).
- **FR-002** : Un membre actif MUST pouvoir donner une voix gratuite à l'un des deux camps, une fois par match, entre le début et la fin.
- **FR-003** : Une voix MUST valoir 1 point, 2 pendant le sprint final. La voix d'un compte créé après le début du match est enregistrée sans être comptée.
- **FR-004** : L'état du match MUST pouvoir être lu sans authentification : points de chaque camp, nombre de soutiens par camp, temps restant, phase (`a_venir`, `en_cours`, `sprint`, `termine`), et le camp choisi par le lecteur connecté.
- **FR-005** : La page du match MUST se mettre à jour au plus toutes les 3 secondes pendant le direct, et s'arrêter d'interroger à la fin.
- **FR-006** : À l'heure de fin, le match MUST être clos à la lecture : vainqueur (le plus de points) ou nul, une seule fois.
- **FR-007** : Le modèle de points MUST permettre d'ajouter plus tard des points de cadeaux sans changer le vote gratuit.

**Match vidéo**

- **FR-008** : En format `createurs`, seuls les deux créateurs désignés MUST pouvoir publier audio et vidéo dans la salle du match, et seulement entre 15 minutes avant le début et la fin. Les spectateurs connectés reçoivent un accès en lecture seule.
- **FR-009** : La page MUST offrir un mode « score seul » qui ne charge aucune vidéo.
- **FR-010** : L'administration MUST pouvoir couper le micro d'un créateur ou l'exclure du direct.

**Grand Quiz**

- **FR-011** : L'administration MUST pouvoir programmer un Grand Quiz : titre, heure de début, nombre de questions (5 à 30, 15 par défaut), durée d'une question (8 à 20 s, 10 par défaut), durée de la pause de révélation (3 à 10 s, 5 par défaut), modules sources.
- **FR-012** : À la publication, le système MUST tirer les questions parmi les épreuves jouables à choix unique des modules choisis, et refuser la publication s'il n'y en a pas assez. La liste tirée n'est exposée qu'une question à la fois, à son heure.
- **FR-013** : Le déroulé MUST être calculé depuis l'heure de début. La question k s'affiche de `début + (k − 1) × (durée + pause)` à `+ durée` ; la révélation suit pendant la pause.
- **FR-014** : Un membre actif MUST pouvoir s'inscrire jusqu'à la fin de la première question ; son pays (origine, à défaut résidence) est figé à l'inscription.
- **FR-015** : Un joueur en jeu MUST pouvoir répondre une seule fois par question, dans la durée de la question plus 2 secondes de tolérance réseau. La correction se fait sur le serveur.
- **FR-016** : Une mauvaise réponse, ou l'absence de réponse à la fin d'une question, MUST éliminer le joueur à cette question.
- **FR-017** : La bonne réponse MUST n'être exposée qu'après la fin de la question, avec la part de bonnes réponses et les survivants par pays.
- **FR-018** : À la fin du quiz, les vainqueurs MUST être les survivants ; à défaut, les joueurs éliminés à la question la plus avancée. Les pays sont classés par survivants, puis par bonnes réponses.
- **FR-019** : Chaque bonne réponse MUST rapporter le score de jeu de son épreuve. Être vainqueur MUST attribuer la distinction « Champion du Grand Quiz ». Aucun point d'engagement.

**Fil, page Activités et administration**

- **FR-020** : Le fil MUST annoncer au plus un match et un quiz à la fois : à venir dans les 24 h (compte à rebours), en cours (accès direct) ou terminés depuis moins de 48 h (résultat).
- **FR-021** : La section « En ce moment » de la page Activités MUST placer en tête un match ou un quiz en cours.
- **FR-022** : Un rendez-vous publié MUST pouvoir être annulé ou modifié tant qu'il n'a pas commencé, et plus après.
- **FR-023** : Toute mutation d'administration MUST être journalisée.
- **FR-024** : Une activité de direct (voix, inscription ou réponse au quiz) MUST compter pour la série de jours joués.

### Key Entities

- **Match en direct** : titre, thème, deux pays, format, créateurs éventuels, début, durée, sprint, état, points et soutiens par camp, vainqueur.
- **Voix de match** : le choix d'un membre (camp, points, comptée ou non, instant).
- **Grand Quiz** : titre, début, nombre et durée des questions, pause, modules, liste tirée, état.
- **Inscription au quiz** : un joueur, son pays figé, la question où il a été éliminé, ses bonnes réponses.
- **Réponse au quiz** : la réponse d'un joueur à une question, correcte ou non, et son instant.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** : Pendant un match, un spectateur voit le score mis à jour en moins de 3 secondes après un vote, sur une connexion mobile ordinaire.
- **SC-002** : Un quiz de 15 questions de 10 s plus 5 s de pause se déroule en moins de 4 minutes, sans intervention de l'administration, pour tous les joueurs à la même cadence.
- **SC-003** : 100 % des réponses envoyées après le chrono (au-delà de la tolérance) sont refusées, et la bonne réponse n'apparaît dans aucune réponse du serveur avant la fin de la question.
- **SC-004** : La page d'un match sans vidéo consomme moins de 50 Ko par minute de direct (état interrogé toutes les 3 secondes).
- **SC-005** : Dans les 4 semaines suivant le lancement, au moins un rendez-vous hebdomadaire réunit plus de 100 participants (cible de pilotage).

## Assumptions

- **Temps universel** pour toutes les heures ; l'affichage se fait en heure de Dakar.
- **Interrogation périodique** (2 à 3 s) d'un état léger plutôt qu'une connexion poussée. C'est suffisant au volume visé, et plus robuste sur les réseaux mobiles africains.
- **Vidéo** : LiveKit, déjà utilisé par Afrolang et les événements en direct.
- **Podium des soutiens** : avec les seules voix gratuites, tous les soutiens se valent. Le podium des 3 plus gros soutiens arrivera avec les cadeaux. En attendant, la page montre le nombre de soutiens par camp et le pays d'où ils viennent le plus.
- **Validation juridique** (absence de qualification en jeu d'argent) : à faire hors code avant le branchement des cadeaux.
- **Hors périmètre** :
  - les cadeaux dans les matchs, en attente de CinetPay ;
  - la Journée d'un pays et la Fresque d'Afrique (Lot 4) ;
  - les notifications de rappel avant un rendez-vous.

## Dependencies

- Features 013 (épreuves, score de jeu, modules), 016 (cartes du fil, intercalation) et 017 (série d'activité, page Activités, « En ce moment »).
- LiveKit (configuration existante) pour le format vidéo.
- Référentiel des pays (`shared.pays`).
