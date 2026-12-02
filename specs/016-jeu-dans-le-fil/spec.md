# Feature Specification: Le jeu entre dans le fil d'actualité

**Feature Branch**: `016-jeu-dans-le-fil`

**Created**: 2026-12-02

**Status**: Draft

**Input**: User description: "Lot 1 de la gamification : « le jeu entre dans le fil d'actualité ». Batailles photo « Qui l'emporte ? » autonomes et thématiques (roi de la colline, cote Elo), carte « Vrai ou fake ? » jouable en un tap, cartes de résultats (duels, concours, batailles), intercalées environ toutes les 6 publications, visibles par tous, vote après connexion. Pas de points d'engagement, anti-fraude, faible bande passante, modération, aucune tâche de fond."

## Contexte

La page Activités (features 013 et 014) propose quiz, défis, duels, Championship et concours de photos. Rien de cela n'apparaît dans le fil d'actualité, la page d'accueil « Publications de la Communauté » : un membre qui ne va pas sur /activites ne sait pas que la communauté joue. Cette feature fait du fil le premier terrain de jeu, avec des gestes d'un seul tap.

Elle est le Lot 1 de la proposition « Activités Africans, version 2 » (décembre 2026). Les batailles servent en priorité les projets 7 (héritage) et 8 (tourisme) d'Africans World, la carte « Vrai ou fake ? » le projet 5 (désinformation).

**Décisions déjà prises par le porteur du projet (2026-12-02)** :
- les batailles photo sont **autonomes** : elles ne réutilisent pas les concours de la feature 014 ;
- les cartes de jeu sont **visibles par tous**, y compris les visiteurs non connectés ; voter ou répondre demande d'être connecté ;
- les cartes sont **intercalées** dans le fil, environ une toutes les 6 publications.

**Décisions héritées** : le jeu ne rapporte aucun point d'engagement (décision H2 du 2026-10-04), seulement du score de jeu et de la réputation.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Voter dans une bataille photo depuis le fil (Priority: P1)

En faisant défiler le fil, un membre tombe sur une carte « Qui l'emporte ? » : deux photos côte à côte (par exemple « Attiéké poisson braisé » contre « Thiéboudienne »), une question (« Quel plat te donne le plus envie ? ») et le temps restant. Il tape une photo. La carte révèle aussitôt le pourcentage de votes de chaque photo et, pour chacune, le pays dont viennent le plus de votes. Il ne peut pas voter une seconde fois dans cette manche.

**Why this priority**: c'est le geste qui fait entrer le jeu dans le fil et la mécanique demandée explicitement (« comme les batailles TikTok »). Seule, elle rend déjà le fil plus vivant.

**Independent Test**: créer une bataille avec deux photos depuis le back-office, ouvrir le fil avec un compte membre, voter, vérifier le score affiché et le refus d'un second vote.

**Acceptance Scenarios**:

1. **Given** une bataille active dont la manche en cours n'est pas terminée, **When** un membre connecté tape une photo, **Then** son vote est enregistré et la carte affiche le pourcentage de chaque photo, le nombre de votes et le pays majoritaire de chaque photo.
2. **Given** un membre qui a déjà voté dans cette manche, **When** il revoit la carte, **Then** la carte affiche directement le résultat et son choix, sans permettre de revoter.
3. **Given** un visiteur non connecté, **When** il voit la carte, **Then** il voit les deux photos, la question, le temps restant et le nombre de votes, mais pas les pourcentages ; **When** il tape une photo, **Then** on l'invite à se connecter, et après connexion il revient au fil sur la même carte pour voter.
4. **Given** un membre dont le compte n'est pas actif (en attente de vérification, suspendu), **When** il tape une photo, **Then** son vote est refusé avec un message qui explique pourquoi.

---

### User Story 2 - Le roi de la colline : une bataille qui dure (Priority: P1)

Une bataille thématique (« Plats d'Afrique », « Sites à voir une fois dans sa vie ») contient une file de photos. Deux photos s'affrontent pendant une manche (24 h par défaut). À la fin de la manche, la photo qui a le plus de votes reste en place (« tenant ») et affronte la photo suivante de la file. La carte affiche la série de victoires du tenant (« 4 victoires d'affilée »). Chaque vote ajuste aussi une cote Elo des deux photos, qui donne un classement vivant du thème.

**Why this priority**: sans enchaînement, une bataille s'arrête au bout de 24 h et le fil se vide. Le roi de la colline fait vivre un thème pendant des semaines avec une seule action de l'administration.

**Independent Test**: créer une bataille de trois photos avec une manche courte, voter, laisser la manche expirer, rouvrir le fil et vérifier que le gagnant affronte la troisième photo et que sa série vaut 1.

**Acceptance Scenarios**:

1. **Given** une manche dont l'échéance est passée, **When** quiconque ouvre le fil ou la bataille, **Then** la manche est close à cet instant (sans tâche de fond), le gagnant est le tenant de la manche suivante et sa série de victoires est augmentée de 1.
2. **Given** une manche close à égalité de votes, **When** la manche suivante s'ouvre, **Then** le tenant sortant conserve sa place (le challenger doit faire mieux que lui).
3. **Given** une manche close sans aucun vote compté, **When** la manche suivante s'ouvre, **Then** le tenant conserve sa place et sa série n'augmente pas.
4. **Given** une file épuisée (chaque photo a déjà affronté le tenant), **When** la dernière manche se termine, **Then** la bataille se termine, son tenant est déclaré champion du thème et une carte de fin de bataille est publiée dans le fil.
5. **Given** une bataille en cours, **When** l'administration ajoute des photos à la file, **Then** elles affronteront le tenant à la suite, et une bataille terminée peut être relancée de la même façon.
6. **Given** une bataille, **When** on ouvre sa page de classement, **Then** les photos sont classées par cote Elo, avec leur nombre de manches gagnées et jouées.

---

### User Story 3 - L'administration crée et pilote les batailles (Priority: P1)

Un administrateur crée une bataille : titre (« Plats d'Afrique »), question posée aux membres, durée d'une manche, projet servi. Il compose la file de photos en les choisissant dans le contenu déjà publié (photos de recettes, de sites touristiques et de personnalités des fiches pays) ou en déposant une photo. Chaque photo porte un libellé court (« Thiéboudienne, Saint-Louis ») et, quand elle vient du contenu, un lien vers sa fiche d'origine. Il peut ordonner la file, retirer une photo, suspendre ou reprendre la bataille, et suivre les votes.

**Why this priority**: sans création côté administration, aucune bataille n'existe ; l'US1 en dépend.

**Independent Test**: créer une bataille de quatre photos (trois issues de recettes, une déposée), la publier, vérifier qu'elle apparaît dans le fil, puis la suspendre et vérifier qu'elle disparaît.

**Acceptance Scenarios**:

1. **Given** le back-office, **When** l'administrateur crée une bataille avec moins de deux photos, **Then** la publication est refusée.
2. **Given** une photo déposée, **When** elle est enregistrée, **Then** ses métadonnées de localisation sont retirées et une vignette légère est produite pour le fil.
3. **Given** une photo choisie dans une fiche (recette, site, personnalité), **When** cette fiche est retirée ou dépubliée, **Then** la photo cesse d'être présentée (comme une épreuve dont la source disparaît) et la manche en cours se poursuit avec le tenant ou, s'il s'agit du tenant, se clôt au profit du challenger.
4. **Given** une bataille suspendue, **When** un membre ouvre le fil, **Then** aucune carte de cette bataille n'apparaît et les votes déjà enregistrés sont conservés.
5. **Given** une bataille, **When** l'administrateur ouvre son suivi, **Then** il voit la manche en cours, les votes comptés et écartés, le classement Elo et l'historique des manches.

---

### User Story 4 - « Vrai ou fake ? » en un tap (Priority: P2)

Une carte du fil présente une affirmation tirée des vérifications de faits publiées (par exemple « La ZLECAf a été signée par 54 pays africains »). Le membre tape « Vrai » ou « Fake ». La carte révèle la bonne réponse, l'explication, la part de la communauté qui a bien répondu et un lien vers la vérification complète.

**Why this priority**: c'est la carte la moins chère à produire (les épreuves existent déjà) et elle sert directement la lutte contre la désinformation. Elle passe après les batailles, qui sont le cœur de la demande.

**Independent Test**: avec au moins une épreuve « vrai ou faux » jouable, ouvrir le fil, répondre, vérifier la correction, l'explication et qu'une autre affirmation est proposée la fois suivante.

**Acceptance Scenarios**:

1. **Given** une épreuve « vrai ou faux » jouable à laquelle le membre n'a jamais répondu, **When** il répond depuis la carte, **Then** la carte affiche la bonne réponse, l'explication, le pourcentage de bonnes réponses de la communauté et un lien vers la vérification.
2. **Given** une épreuve à laquelle le membre a déjà répondu (dans le fil ou dans une partie), **When** le fil se charge, **Then** elle ne lui est plus proposée.
3. **Given** une bonne réponse, **When** elle est enregistrée, **Then** le membre gagne le score de jeu d'une bonne réponse sans bonus de rapidité, et aucun point d'engagement.
4. **Given** un visiteur non connecté, **When** il tape une réponse, **Then** on l'invite à se connecter avant de révéler la correction.
5. **Given** aucune épreuve disponible pour ce membre, **When** le fil se charge, **Then** aucune carte « Vrai ou fake ? » n'apparaît.

---

### User Story 5 - Les résultats arrivent dans le fil (Priority: P2)

Le fil montre des cartes de résultat :
- **fin de manche ou de bataille** : la photo gagnante, son score et sa série, avec un lien vers la bataille ;
- **podium d'un concours** terminé : les trois photos lauréates et leurs auteurs, avec un lien vers les résultats ;
- **duel terminé** entre deux amis : les deux joueurs, le score et le vainqueur.

**Why this priority**: les résultats donnent envie de participer et font voir les gagnants, mais ils n'ont de sens qu'une fois les jeux en place.

**Independent Test**: terminer un duel entre deux comptes amis, clore une manche de bataille et un concours, puis vérifier les trois cartes dans le fil des bons publics.

**Acceptance Scenarios**:

1. **Given** une manche close dans les 48 dernières heures, **When** le fil se charge, **Then** une carte de résultat de cette manche peut être intercalée.
2. **Given** un concours dont les résultats sont publiés depuis moins de 7 jours, **When** le fil se charge, **Then** une carte de podium peut être intercalée, visible par tous.
3. **Given** un duel terminé depuis moins de 48 heures, **When** le fil d'un ami de l'un des deux joueurs se charge, **Then** la carte du duel peut y apparaître ; **When** un visiteur ou un membre qui n'est ami d'aucun des deux joueurs consulte le fil, **Then** la carte n'y apparaît pas.
4. **Given** un duel terminé par forfait ou sans issue, **When** le fil se charge, **Then** aucune carte n'est publiée pour ce duel.

---

### User Story 6 - Des cartes intercalées, jamais envahissantes (Priority: P1)

Les cartes de jeu se glissent entre les publications de la communauté, environ une toutes les 6 publications, sans jamais se suivre, en alternant les types. Le filtre « Activités » du fil ne montre qu'elles ; les autres filtres (Codimoi, FactCheck, Marché…) n'en montrent aucune.

**Why this priority**: c'est la condition pour que le jeu soit vu sans dégrader le fil ; elle s'applique dès la première carte livrée.

**Independent Test**: charger un fil de 30 publications avec des batailles, des affirmations et des résultats disponibles, et compter les cartes de jeu et leur espacement.

**Acceptance Scenarios**:

1. **Given** un fil de N publications et des cartes de jeu disponibles, **When** il s'affiche, **Then** il contient au plus une carte de jeu par tranche de 6 publications, la première n'arrivant pas avant la 3ᵉ publication, et jamais deux cartes de jeu consécutives ni deux cartes du même type à la suite.
2. **Given** un fil de moins de 3 publications, **When** il s'affiche, **Then** les cartes de jeu disponibles s'ajoutent à la fin (au plus deux).
3. **Given** le filtre « Activités », **When** il est choisi, **Then** seules les cartes de jeu apparaissent ; **Given** tout autre filtre sauf « Tout », **Then** aucune carte de jeu n'apparaît.
4. **Given** aucune carte de jeu disponible, **When** le fil s'affiche, **Then** il est identique au fil actuel.
5. **Given** une carte de jeu dont le chargement échoue, **When** le fil s'affiche, **Then** le reste du fil s'affiche normalement.

---

### Edge Cases

- **Deux manches de la même bataille dans un même fil** : une bataille ne présente que sa manche en cours ; ses résultats passés passent par la carte de résultat, jamais deux cartes de la même bataille dans un fil.
- **Vote au moment de l'échéance** : un vote reçu après l'échéance de la manche est refusé (« cette manche vient de se terminer ») et la carte affiche le résultat final ; l'heure de référence est celle du serveur.
- **Deux ouvertures simultanées à l'échéance** : la clôture d'une manche est faite une seule fois ; deux lectures concurrentes ne créent pas deux manches suivantes.
- **Vote multiple par rafraîchissement ou double tap** : un seul vote par membre et par manche, quel que soit le nombre de requêtes.
- **Comptes créés pour voter** : un compte créé après le début de la manche peut voter, mais sa voix est enregistrée sans être comptée dans le score ni dans la cote Elo (même règle silencieuse que les concours : il n'en est pas informé).
- **Pays inconnu d'un votant** : sa voix compte, mais n'entre pas dans le calcul du pays majoritaire ; si aucun votant d'une photo n'a de pays connu, la carte n'affiche pas de pays pour elle.
- **Photo tenant retirée par l'administration** : la manche en cours est close, le challenger devient tenant sans victoire ajoutée à sa série.
- **Bataille d'une seule photo restante** : elle ne peut pas être présentée ; elle reste en attente jusqu'à l'ajout d'une photo.
- **Affirmation dont la vérification est modifiée** : comme pour toute épreuve dérivée, elle cesse d'être servie tant qu'elle n'a pas été revue.
- **Faible connexion** : les cartes chargent des vignettes légères ; la photo en grand format n'est chargée qu'à l'ouverture de la bataille.
- **Duel entre deux comptes dont l'un a supprimé l'amitié** : la carte n'apparaît qu'aux amis restants de chacun des deux joueurs.

## Requirements *(mandatory)*

### Functional Requirements

**Batailles photo**

- **FR-001**: L'administration MUST pouvoir créer une bataille avec : titre, question posée aux membres, durée d'une manche (de 6 h à 72 h, 24 h par défaut), projet d'Africans World servi (facultatif) et file ordonnée de photos.
- **FR-002**: Une photo de bataille MUST provenir soit d'une photo déjà publiée d'une recette, d'un site touristique ou d'une personnalité des fiches pays, soit d'un dépôt de l'administration ; elle porte un libellé court (80 caractères au plus) et, si elle vient d'une fiche, un lien vers cette fiche.
- **FR-003**: Une photo déposée MUST être débarrassée de ses métadonnées de localisation et accompagnée d'une vignette légère, avec les mêmes contrôles de format et de taille que les photos des épreuves de jeu.
- **FR-004**: Une bataille MUST avoir au moins deux photos présentables pour être publiée ; une bataille peut être suspendue, reprise et relancée par l'ajout de photos.
- **FR-005**: Une bataille publiée MUST présenter à tout instant au plus une manche en cours, opposant le tenant et le challenger suivant de la file.
- **FR-006**: La clôture d'une manche échue et l'ouverture de la suivante MUST se faire à la lecture (sans tâche de fond), une seule fois même en cas de lectures simultanées.
- **FR-007**: À la clôture, la photo qui a le plus de voix comptées MUST devenir ou rester tenant ; en cas d'égalité ou d'absence de voix, le tenant sortant reste en place sans victoire ajoutée ; le gagnant voit sa série de victoires augmenter de 1, le perdant voit sa série remise à zéro.
- **FR-008**: Quand chaque photo de la file a affronté le tenant, la bataille MUST se terminer et déclarer son tenant champion du thème.
- **FR-009**: Un membre MUST pouvoir voter une seule fois par manche, pour l'une des deux photos ; le vote est définitif.
- **FR-010**: Seuls les membres dont le compte est actif MUST pouvoir voter ; une voix émise par un compte créé après le début de la manche MUST être enregistrée sans être comptée, sans en informer le votant.
- **FR-011**: Chaque voix comptée MUST mettre à jour la cote Elo des deux photos de la manche ; une photo commence avec une cote identique pour toutes.
- **FR-012**: Après son vote, un membre MUST voir, pour chaque photo : le pourcentage de voix comptées, le nombre total de voix et le pays d'où viennent le plus de voix comptées (pays d'origine du votant, à défaut son pays de résidence).
- **FR-013**: Chaque bataille MUST offrir une page publique : manche en cours, classement des photos par cote Elo (manches jouées et gagnées) et historique des manches.
- **FR-014**: Une photo dont la fiche d'origine est retirée ou dépubliée MUST cesser d'être présentée ; si c'est le tenant, la manche en cours est close au profit du challenger sans victoire ajoutée.
- **FR-015**: L'administration MUST pouvoir suivre une bataille : manche en cours, voix comptées et écartées, classement, historique ; toute création, modification, suspension et suppression MUST être journalisée.

**Vrai ou fake ?**

- **FR-016**: Le fil MUST pouvoir présenter à un membre une épreuve « vrai ou faux » du module FactCheck, jouable, à laquelle il n'a jamais répondu.
- **FR-017**: La réponse MUST être corrigée par le serveur, qui ne révèle la bonne réponse qu'après réception de la réponse ; la carte affiche alors la bonne réponse, l'explication, la part de bonnes réponses de la communauté et un lien vers la vérification d'origine.
- **FR-018**: Une épreuve répondue depuis le fil MUST compter comme répondue partout (elle n'est plus servie en partie) et rapporter, si la réponse est bonne, le score de jeu d'une bonne réponse sans bonus de rapidité.

**Cartes de résultat**

- **FR-019**: Le fil MUST pouvoir présenter une carte de résultat pour une manche close depuis moins de 48 h et pour une bataille terminée depuis moins de 7 jours, visible par tous.
- **FR-020**: Le fil MUST pouvoir présenter une carte de podium pour un concours dont les résultats sont publiés depuis moins de 7 jours, visible par tous.
- **FR-021**: Le fil MUST pouvoir présenter une carte de résultat pour un duel terminé par une victoire ou un nul depuis moins de 48 h, uniquement aux deux joueurs et à leurs amis.

**Fil d'actualité**

- **FR-022**: Les cartes de jeu MUST être intercalées dans le fil : au plus une par tranche de 6 publications, la première après la 2ᵉ publication, jamais deux cartes de jeu consécutives, jamais deux cartes du même type à la suite.
- **FR-023**: Le fil MUST gagner un filtre « Activités » qui ne montre que les cartes de jeu ; les filtres thématiques existants n'en montrent aucune.
- **FR-024**: Les cartes de jeu MUST être visibles par les visiteurs non connectés ; un vote ou une réponse d'un visiteur MUST l'inviter à se connecter puis le ramener sur la même carte du fil.
- **FR-025**: Un visiteur MUST voir le nombre de voix d'une manche, mais pas les pourcentages, tant qu'il n'a pas voté.
- **FR-026**: L'échec du chargement des cartes de jeu MUST laisser le reste du fil intact.
- **FR-027**: Les cartes du fil MUST charger des vignettes légères ; les photos en grand format ne sont chargées qu'à l'ouverture de la page d'une bataille.

**Règles transverses**

- **FR-028**: Les actions de ces cartes MUST NOT créditer de points d'engagement ; seuls le score de jeu (FR-018) et la réputation peuvent évoluer.
- **FR-029**: Le vote et la réponse MUST être protégés contre la répétition (double tap, rafraîchissement, requêtes concurrentes).

### Key Entities

- **Bataille** : un thème de vote. Titre, question, durée de manche, projet servi, état (brouillon, publiée, suspendue, terminée), champion éventuel.
- **Photo de bataille** : une image en lice dans une bataille. Libellé, origine (fiche d'origine ou dépôt), vignette, rang dans la file, cote Elo, manches jouées et gagnées, série de victoires en cours, présentable ou non.
- **Manche** : l'affrontement d'un tenant et d'un challenger. Bataille, deux photos, ouverture, échéance, clôture, gagnant, voix comptées par photo.
- **Voix de bataille** : le choix d'un membre dans une manche. Membre, photo choisie, instant, comptée ou écartée, pays du votant au moment du vote.
- **Réponse « Vrai ou fake ? »** : une réponse à une épreuve isolée, de même nature qu'une réponse en partie (épreuve, membre, réponse, correcte ou non), sans partie.
- **Carte de jeu du fil** : une vue calculée, non stockée, qui présente au fil une manche, une affirmation ou un résultat.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un membre peut voter dans une bataille depuis le fil en un seul tap, et voit le résultat en moins d'une seconde après son tap sur une connexion mobile ordinaire.
- **SC-002**: Sur un fil de 30 publications avec des cartes disponibles, on compte entre 3 et 5 cartes de jeu, jamais deux à la suite.
- **SC-003**: Une bataille de 10 photos, créée une seule fois par l'administration, fait vivre le fil pendant 9 manches consécutives sans autre intervention.
- **SC-004**: 100 % des votes répétés (double tap, rafraîchissement, requêtes simultanées) n'aboutissent qu'à une seule voix enregistrée.
- **SC-005**: Les voix des comptes créés après le début d'une manche n'entrent ni dans le score ni dans la cote Elo, dans 100 % des cas testés.
- **SC-006**: Un fil chargé avec des cartes de jeu ne pèse pas plus de 30 % de plus qu'un fil sans carte de jeu.
- **SC-007**: Dans les 30 jours suivant le lancement, au moins 20 % des membres actifs qui ont ouvert le fil ont voté au moins une fois dans une bataille (mesure à suivre, cible de pilotage).

## Assumptions

- **Pays du votant** : pays d'origine du membre, à défaut son pays de résidence, comme pour le Championship (feature 013).
- **Cote Elo** : cote de départ et facteur de variation fixés par l'équipe technique, identiques pour toutes les batailles ; la formule exacte n'est pas exposée aux membres.
- **Anti-fraude** : la règle « compte créé après le début de la manche » est la seule écartant des voix à ce stade ; la détection des préférences systématiques des concours n'est pas reprise pour les batailles.
- **Signalement** : les photos de bataille étant choisies ou déposées par l'administration, il n'y a pas de signalement par les membres dans ce lot.
- **Projets servis** : le lien d'une bataille à l'un des 10 projets est une étiquette affichée, sans autre effet.
- **Fil côté client** : le fil reste assemblé par la page à partir de ses sources ; les cartes de jeu sont une source de plus, chargée en parallèle des autres.
- **Hors périmètre** : batailles proposées par les membres, cadeaux et matchs en direct (Lot 3), tournois à élimination (Lot 2), notifications de fin de manche.

## Dependencies

- Features 013 (schéma de jeu, épreuves FactCheck, duels, réponses, score de jeu, pays du joueur) et 014 (concours et résultats).
- Fiches pays d'Afripulse (recettes, sites touristiques, personnalités et leurs photos).
- Amitiés du schéma social (visibilité des cartes de duel).
- Lot 0 (`016-assainissement-gamification`) : non requis techniquement, mais à déployer avant de mettre le jeu en avant.
