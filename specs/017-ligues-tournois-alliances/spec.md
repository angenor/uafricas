# Feature Specification: Ligues, tournois et Bataille des alliances

**Feature Branch**: `017-ligues-tournois-alliances`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Lot 2 de la gamification : ligues hebdomadaires et séries de jours joués, tournois à élimination directe pour les concours photo, nouvelle page Activités, Bataille des alliances."

## Contexte

Le Lot 1 (feature 016) a fait entrer le jeu dans le fil d'actualité : batailles photo, « Vrai ou fake ? », cartes de résultat. Il manque encore deux choses :
- **une raison de revenir chaque jour** : aujourd'hui, un classement unique décourage les nouveaux, et une série ne compte que les défis du jour ;
- **des affrontements qui font événement**.

Ce lot les apporte, dans l'ordre de priorité fixé par le porteur du projet le 2026-12-03 :
1. **Ligues hebdomadaires et séries de jours joués** : on se compare chaque semaine à un petit groupe de même niveau.
2. **Tournois à élimination directe pour les concours photo** : un tableau, une manche par jour, une finale.
3. **Nouvelle page Activités** : ce qui se joue maintenant d'abord.
4. **Bataille des alliances** : joutes amicales entre peuples liés par une alliance à plaisanterie (projets 9 et 10 d'Africans World).

### Décisions prises par le porteur du projet (2026-12-03)

- Les tournois s'appliquent aux **concours photo** (photos déposées par les membres), pas aux batailles de l'administration.
- Dans une Bataille des alliances, le membre **choisit librement son camp** au moment de répondre, une fois par joute.
- Le gel de série est **gagné en jouant** : aucun achat, ni en argent ni en points d'engagement.

### Décisions héritées

- **H2** : le jeu ne rapporte aucun point d'engagement, seulement du score de jeu et de la réputation.
- **H3** : modération avant publication de tout contenu déposé par un membre.
- **Anti-fraude** : la voix d'un compte créé après l'ouverture d'un vote est enregistrée sans être comptée.
- **Aucune tâche de fond** : tout cycle est résolu au moment où on le lit.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ma ligue de la semaine (Priority: P1)

Un membre qui joue cette semaine est placé dans une ligue d'environ 30 joueurs de sa division, par exemple « Ligue Niger ». Il voit son rang, son score de la semaine, la zone de montée (les 7 premiers) et la zone de descente (les 5 derniers), ainsi que le temps restant avant dimanche minuit. Le lundi suivant, il découvre s'il est monté, descendu ou resté, puis rejoint une nouvelle ligue.

**Why this priority** : c'est le moteur de fidélité le plus éprouvé (Duolingo). Il repose entièrement sur le score de jeu existant, sans contenu nouveau à produire.

**Independent Test** : faire jouer 12 comptes dans la même semaine, vérifier leur placement, leur classement, puis le passage d'une semaine à l'autre en avançant la date.

**Acceptance Scenarios** :

1. **Given** un membre sans activité cette semaine, **When** il gagne son premier score de jeu de la semaine, **Then** il est placé dans une ligue de sa division qui compte moins de 30 membres, ou dans une nouvelle ligue si toutes sont pleines.
2. **Given** une ligue de la semaine en cours, **When** un membre l'ouvre, **Then** il voit les membres classés par score de la semaine, sa propre ligne mise en évidence, la zone de montée, la zone de descente et le temps restant.
3. **Given** une semaine terminée, **When** le membre revient la semaine suivante, **Then** sa division tient compte de son résultat :
   - montée d'une division s'il était dans la zone de montée avec un score positif ;
   - descente s'il était dans la zone de descente ;
   - inchangée sinon.
4. **Given** un membre qui n'a joué aucune semaine depuis plus d'une semaine, **When** il revient, **Then** il redescend d'une division par semaine manquée, sans jamais passer sous la première.
5. **Given** un membre de la plus haute division, **When** il finit dans la zone de montée, **Then** il reste dans cette division et sa première place éventuelle est mise à l'honneur.

---

### User Story 2 - Ma série de jours joués (Priority: P1)

Un membre voit sa série : le nombre de jours consécutifs où il a fait au moins une activité, ses gels en réserve et sa meilleure série. Tous les 7 jours de série, il gagne un gel, deux au plus. S'il manque un jour, un gel est consommé automatiquement à son retour et sa série continue.

**Why this priority** : la série transforme une visite occasionnelle en habitude. Le gel gagné rend la série juste sans rien vendre.

**Independent Test** : enchaîner des activités sur 8 jours simulés, sauter un jour, revenir, puis vérifier la série, la consommation du gel et la remise à zéro quand les gels manquent.

**Acceptance Scenarios** :

1. **Given** un membre sans activité aujourd'hui, **When** il fait une activité comptée, **Then** sa série augmente de 1 si sa dernière activité date d'hier, et reste inchangée si elle date d'aujourd'hui.
2. **Given** une série qui atteint un multiple de 7, **When** la journée est comptée, **Then** le membre gagne un gel, sans dépasser 2 en réserve.
3. **Given** un membre qui a manqué N jours et qui a au moins N gels, **When** il revient, **Then** N gels sont consommés et sa série continue.
4. **Given** un membre qui a manqué plus de jours qu'il n'a de gels, **When** il revient, **Then** sa série repart à 1 et ses gels restants sont conservés.
5. **Given** les activités suivantes : une partie terminée, un défi terminé, un vote de bataille, une réponse « Vrai ou fake ? », un vote de concours ou de tournoi, une réplique publiée ou un vote de Bataille des alliances, **When** l'une d'elles est faite, **Then** la journée compte.

---

### User Story 3 - Champion et Légende locale de chaque module (Priority: P2)

Sur la page de chaque module (Afrolang, Codimoi, Afripulse, FactCheck), deux titres sont affichés :
- le **Champion** : le meilleur score du module sur les 90 derniers jours ;
- la **Légende locale** : le membre qui a joué au module le plus de jours différents sur les 90 derniers jours.

Les deux titres apparaissent aussi sur le profil de leur détenteur.

**Why this priority** : récompenser l'assiduité autant que le talent, comme Strava avec ses « Local Legends ». Une première place devient ainsi atteignable pour le plus grand nombre.

**Independent Test** : faire jouer trois comptes avec des profils différents (un fort score, un très assidu, un mixte) et vérifier les deux titres.

**Acceptance Scenarios** :

1. **Given** un module joué par plusieurs membres, **When** sa page s'affiche, **Then** elle montre le Champion et la Légende locale des 90 derniers jours, avec leur score et leur nombre de jours.
2. **Given** une égalité, **When** le titre est attribué, **Then** il revient à celui qui a atteint la valeur le premier.
3. **Given** un module sans aucun joueur sur 90 jours, **When** sa page s'affiche, **Then** aucun titre n'apparaît.

---

### User Story 4 - Le tournoi d'un concours photo (Priority: P1)

L'administration crée un concours au format « tournoi », avec un tableau de 16 ou 32 photos, par exemple « Mémoire des familles ». Une fois l'appel à photos et la modération terminés, les photos sont réparties dans le tableau.
- **S'il y a plus de photos que de places** : une phase de qualification, le vote à l'aveugle existant, désigne les mieux classées.
- **Sinon** : les photos sont tirées au sort, et les meilleures têtes de série sont exemptées du premier tour.

Chaque tour dure 24 heures. Chaque match du tour est une carte de vote dans le fil, et la photo qui a le plus de voix passe au tour suivant. La finale désigne le vainqueur.

**Why this priority** : c'est le format qui rend un concours lisible et dramatique. Il sert directement le concours annuel « Mémoire des familles » (projet 6).

**Independent Test** : créer un concours tournoi à 16 places avec 20 photos publiées, enchaîner qualification, huitièmes, quarts, demies et finale en avançant les échéances, voter à chaque tour, puis vérifier le podium.

**Acceptance Scenarios** :

1. **Given** un concours tournoi dont la phase de dépôt est close, **When** le tableau est constitué, **Then** il contient exactement le nombre de places choisi, ou toutes les photos publiées s'il y en a moins, avec des exemptions au premier tour.
2. **Given** un tour ouvert, **When** un membre vote dans un match, **Then** sa voix est enregistrée une seule fois par match. Il ne peut pas voter dans un match où figure sa propre photo, et les auteurs restent anonymes jusqu'aux résultats.
3. **Given** un tour échu, **When** quiconque consulte le concours ou le fil, **Then** chaque match est tranché par les voix comptées, la meilleure tête de série passant en cas d'égalité, et le tour suivant s'ouvre.
4. **Given** la finale tranchée, **When** les résultats sont publiés, **Then** le podium est le suivant : vainqueur, finaliste, puis les deux demi-finalistes ex aequo à la 3ᵉ place. Les récompenses des concours s'appliquent : score de jeu, réputation et distinction « Lauréat ».
5. **Given** moins de 4 photos publiées à la fin du dépôt, **When** le tableau devrait être constitué, **Then** le concours est annulé avec un motif, comme un concours ordinaire sous le seuil.
6. **Given** un concours tournoi avec jury, **When** la finale est tranchée, **Then** le jury peut décerner son prix pendant la délibération, distinct du prix du public.

---

### User Story 5 - Les matchs de tournoi dans le fil (Priority: P1)

Pendant un tour, le fil montre des cartes « Tournoi Mémoire des familles · quart de finale », avec deux photos et un vote d'un tap, comme les batailles du Lot 1. À la fin du tournoi, une carte de podium est publiée.

**Why this priority** : un tournoi invisible n'attire personne. Le fil est l'endroit où la communauté vote.

**Independent Test** : avec un tournoi au stade des quarts, charger le fil, voter dans un match, puis vérifier que le match suivant non voté est proposé.

**Acceptance Scenarios** :

1. **Given** un tour ouvert, **When** le fil se charge, **Then** au plus 2 cartes de match de tournoi y sont intercalées, d'abord celles où le lecteur n'a pas voté.
2. **Given** un visiteur, **When** il tape une photo, **Then** il est invité à se connecter, comme pour les batailles.

---

### User Story 6 - La nouvelle page Activités (Priority: P2)

La page Activités s'ouvre sur ce qui se joue maintenant : tournoi en cours, bataille en cours. Viennent ensuite :
- les batailles et joutes ouvertes ;
- les défis du jour et de la semaine ;
- les modules.

Un rail montre ma ligue (division, rang, zone), ma série (jours, gels) et les concours en cours.

**Why this priority** : elle rassemble tout ce que les lots 1 et 2 ajoutent. Elle vient après les mécaniques qu'elle présente.

**Independent Test** : ouvrir la page avec un tournoi, une bataille, une joute et des défis en cours, connecté puis déconnecté, puis vérifier l'ordre des sections et le contenu du rail.

**Acceptance Scenarios** :

1. **Given** des activités en cours, **When** la page s'affiche, **Then** l'ordre est : « En ce moment », batailles et joutes ouvertes, défis, modules.
2. **Given** un membre connecté, **When** la page s'affiche, **Then** le rail montre sa ligue, sa série et les concours en cours ; un visiteur voit une invitation à se connecter à la place de la ligue et de la série.
3. **Given** aucune activité en cours, **When** la page s'affiche, **Then** la section « En ce moment » disparaît et le reste de la page s'affiche normalement.
4. **Given** un téléphone, **When** la page s'affiche, **Then** le rail passe sous le contenu principal et aucun élément ne déborde.

---

### User Story 7 - La Bataille des alliances (Priority: P3)

L'administration crée une joute entre deux peuples liés par une alliance à plaisanterie, par exemple Sérères et Peuls. La joute compte trois manches de 24 heures, chacune avec son défi : compléter un proverbe, une taquinerie traditionnelle, dire un mot dans sa langue.

Un membre choisit son camp, une fois pour toute la joute, puis publie au plus une réplique par manche : un texte, et en option un audio de 30 secondes. Les répliques passent en modération avant publication. La communauté vote pour la meilleure réplique de chaque manche. Le camp qui remporte 2 manches gagne la joute.

**Why this priority** : c'est la mécanique la plus originale et la plus proche des missions (valeurs, langues, alliances interethniques). Elle demande aussi du contenu et une modération nouveaux, d'où sa place en dernier.

**Independent Test** : créer une joute de 3 manches, publier des répliques dans les deux camps, modérer, voter, faire échoir les manches, puis vérifier le vainqueur de chaque manche et de la joute.

**Acceptance Scenarios** :

1. **Given** une joute ouverte, **When** un membre publie sa première réplique, **Then** il choisit son camp, et ce choix vaut pour toute la joute.
2. **Given** une réplique soumise, **When** elle n'est pas encore modérée, **Then** seul son auteur la voit, marquée « en attente » ; une fois acceptée, elle apparaît à tous et peut recevoir des voix.
3. **Given** une manche ouverte, **When** un membre vote, **Then** il vote pour une seule réplique publiée de la manche, jamais la sienne, une fois par manche.
4. **Given** une manche échue, **When** quiconque consulte la joute ou le fil, **Then** la réplique qui a le plus de voix comptées remporte la manche pour son camp (égalité si deux répliques de camps différents sont à égalité), et la manche suivante s'ouvre.
5. **Given** les trois manches closes, **When** la joute est consultée, **Then** elle affiche le camp vainqueur (ou l'égalité), les répliques gagnantes et leurs auteurs.
6. **Given** une réplique gagnante, **When** l'administration la verse dans Codimoi, **Then** elle y devient une publication au nom de son auteur. Le membre accepte cette possibilité en soumettant sa réplique.
7. **Given** les manches closes dans la semaine, **When** la semaine se termine, **Then** l'auteur de la réplique gagnante la plus votée reçoit le titre « Griot de la semaine », affiché sur la page Activités et sur son profil.
8. **Given** une réplique signalée plus de 10 fois, **When** le seuil est franchi, **Then** elle est suspendue en attendant la décision de l'administration.

---

### Edge Cases

- **Ligue presque vide** : une ligue de moins de 20 membres n'applique pas les zones de 7 et de 5. Le premier quart monte (au moins 1 membre), le dernier sixième descend. Un membre à 0 point ne monte jamais.
- **Égalité de score dans une ligue** : départagée par l'instant où le score a été atteint (le premier arrivé devant).
- **Score annulé par l'administration** (gains annulés pour triche) : le classement de la semaine et la ligue se recalculent à la lecture.
- **Changement de jour à minuit** : les jours de série, les semaines de ligue et les échéances se comptent en temps universel, et l'affichage le précise (« fin de semaine dimanche à minuit, heure de Dakar »).
- **Activité en plein passage de jour** : une activité compte pour le jour où elle est enregistrée.
- **Tournoi avec un nombre de photos qui n'est pas une puissance de 2** : les exemptions du premier tour vont aux mieux classées (qualification) ou sont tirées au sort (pas de qualification).
- **Photo de tournoi suspendue ou retirée en cours de tournoi** : son adversaire passe le tour sans vote ; si elle est déjà qualifiée pour le tour suivant, son prochain adversaire est exempté.
- **Match sans aucune voix** : la meilleure tête de série passe.
- **Manche de joute sans réplique publiée** dans un camp : l'autre camp remporte la manche s'il a au moins une réplique publiée ; sans aucune réplique, la manche est nulle.
- **Changement de camp** : impossible une fois une réplique soumise dans la joute, même rejetée.
- **Réplique rejetée** : son auteur voit le motif et peut soumettre une autre réplique tant que la manche est ouverte.
- **Ton** : une réplique qui vise une communauté avec mépris, un sujet politique ou religieux qui divise, est rejetée avec le motif « hors du ton des alliances ». Les règles sont affichées avant la première réplique.

## Requirements *(mandatory)*

### Functional Requirements

**Ligues hebdomadaires**

- **FR-001** : Le système MUST compter au moins 5 divisions ordonnées, de la plus basse à la plus haute : Baobab, Niger, Zambèze, Sahara, Kilimandjaro.
- **FR-002** : Une semaine de ligue MUST aller du lundi 00:00 au dimanche 23:59:59, en temps universel.
- **FR-003** : Un membre MUST être placé dans une ligue de la semaine à sa première activité qui rapporte du score de jeu dans la semaine, dans une ligue de sa division qui compte moins de 30 membres, sinon dans une nouvelle. Aucun placement n'est fait à l'avance.
- **FR-004** : Le classement d'une ligue MUST être le score de jeu gagné (non annulé) depuis le début de la semaine, à égalité départagée par l'instant où le score a été atteint.
- **FR-005** : À la fin de la semaine, MUST monter les 7 premiers ayant un score positif, et MUST descendre les 5 derniers, pour une ligue de 20 membres ou plus. Sous 20 membres, MUST monter le premier quart (au moins 1 membre) et descendre le dernier sixième (arrondi inférieur).
- **FR-006** : La division d'un membre à son placement MUST résulter de sa dernière semaine jouée. S'y ajoute une descente d'une division par semaine pleine sans activité, sans passer sous Baobab ni au-dessus de Kilimandjaro.
- **FR-007** : Un membre MUST pouvoir consulter sa ligue en cours (rang, score, zones, temps restant) et le résultat de sa semaine précédente (montée, descente, maintien).
- **FR-008** : Atteindre la division Kilimandjaro MUST attribuer une distinction. La montée et la descente ne MUST NOT créditer de points d'engagement.

**Séries de jours joués**

- **FR-009** : Le système MUST tenir, pour chaque membre, une série de jours d'activité distincte de la série de défis du jour existante : jours consécutifs, meilleure série, gels en réserve, dernier jour compté.
- **FR-010** : Compte comme activité : une partie terminée (quel que soit son cadre), un défi terminé, un vote de bataille, un vote de concours ou de tournoi, une réplique de joute publiée ou soumise, un vote de joute.
- **FR-011** : Chaque fois que la série atteint un multiple de 7, le membre MUST gagner un gel, deux au plus en réserve.
- **FR-012** : À une activité après N jours manqués, le système MUST consommer N gels si la réserve suffit, la série continuant. Sinon, la série repart à 1 et les gels sont conservés.
- **FR-013** : Les gels MUST NOT pouvoir s'acheter, ni en argent ni en points d'engagement.

**Titres par module**

- **FR-014** : Pour chaque module, le système MUST désigner le Champion (plus haut score de jeu du module, non annulé, sur 90 jours glissants) et la Légende locale (plus grand nombre de jours distincts avec au moins une réponse dans le module, sur 90 jours glissants), à égalité départagée par l'antériorité.
- **FR-015** : Les deux titres MUST être affichés sur la page du module et sur le profil du détenteur.

**Tournois de concours**

- **FR-016** : Un concours photo MUST pouvoir être créé au format « tournoi », avec une taille de tableau de 8, 16 ou 32 et une durée de tour de 12 à 72 heures (24 par défaut).
- **FR-017** : À la clôture du dépôt et de la modération :
  - au-delà de la taille du tableau, une phase de qualification (le vote à l'aveugle existant, pour la durée de vote prévue) MUST désigner les photos retenues, dans l'ordre du classement existant ;
  - sinon, toutes les photos publiées entrent dans le tableau, placées par tirage au sort.
- **FR-018** : Le tableau MUST placer les têtes de série selon l'usage (1 contre la dernière, 2 contre l'avant-dernière…), et exempter du premier tour les mieux classées quand le nombre de photos n'est pas une puissance de 2.
- **FR-019** : Un concours tournoi qui compte moins de 4 photos publiées à la fin du dépôt MUST être annulé avec un motif.
- **FR-020** : Chaque tour MUST ouvrir simultanément tous ses matchs, pour la durée du tour. Un membre vote au plus une fois par match ; il ne voit et ne vote jamais un match où figure sa propre photo.
- **FR-021** : À l'échéance d'un tour, chaque match MUST être tranché à la lecture par les voix comptées. En cas d'égalité ou d'absence de voix, la meilleure tête de série passe. Une photo suspendue ou retirée perd son match sans vote.
- **FR-022** : La voix d'un compte créé après l'ouverture du tour MUST être enregistrée sans être comptée.
- **FR-023** : Après la finale, le podium MUST être : vainqueur, finaliste, et les deux demi-finalistes 3ᵉ ex aequo. Le prix du jury reste distinct et optionnel. Les récompenses existantes des concours s'appliquent, sans point d'engagement.
- **FR-024** : Les auteurs des photos MUST rester anonymes jusqu'à la publication des résultats.
- **FR-025** : Le fil MUST pouvoir présenter au plus 2 cartes de match de tournoi par chargement, d'abord celles où le lecteur n'a pas voté, plus la carte de podium à la fin.
- **FR-026** : La page d'un concours tournoi MUST montrer le tableau complet : tours passés avec les vainqueurs, tour en cours avec les matchs ouverts.

**Page Activités**

- **FR-027** : La page Activités MUST présenter, dans cet ordre : « En ce moment » (tournoi au tour en cours, bataille la plus suivie, joute ouverte), puis les batailles et joutes ouvertes, les défis, les modules.
- **FR-028** : Un rail MUST montrer au membre connecté sa ligue (division, rang, zone, temps restant), sa série (jours, gels) et les concours en cours. Le titre « Griot de la semaine » y figure quand il est attribué.
- **FR-029** : Un visiteur MUST voir la page sans ligue ni série, avec une invitation à se connecter.

**Bataille des alliances**

- **FR-030** : L'administration MUST pouvoir enregistrer des alliances : deux peuples, leur description, les pays concernés.
- **FR-031** : L'administration MUST pouvoir créer une joute sur une alliance : date d'ouverture, 3 manches de 12 à 72 heures (24 par défaut), un défi rédigé par manche.
- **FR-032** : Un membre actif MUST choisir son camp à sa première réplique dans une joute ; ce camp est définitif pour la joute.
- **FR-033** : Un membre MUST pouvoir soumettre au plus une réplique en attente ou publiée par manche : un texte de 280 caractères au plus, et en option un audio de 30 secondes au plus.
- **FR-034** : Toute réplique MUST passer par une modération avant publication ; un rejet porte un motif visible par l'auteur, qui peut soumettre une autre réplique tant que la manche est ouverte.
- **FR-035** : Un membre MUST pouvoir voter une fois par manche pour une réplique publiée de cette manche, jamais la sienne. Le nombre de voix n'est montré qu'après son vote ou à la clôture.
- **FR-036** : À l'échéance d'une manche, le système MUST désigner la réplique gagnante (le plus de voix comptées, la plus ancienne en cas d'égalité dans le même camp, égalité de manche si deux camps sont à égalité) et ouvrir la manche suivante, à la lecture.
- **FR-037** : Le camp qui remporte le plus de manches MUST remporter la joute ; sinon la joute est nulle.
- **FR-038** : L'administration MUST pouvoir verser une réplique gagnante dans Codimoi, au nom de son auteur, ce que l'auteur accepte en soumettant.
- **FR-039** : Le titre « Griot de la semaine » MUST être attribué à l'auteur de la réplique gagnante qui a reçu le plus de voix comptées parmi les manches closes de la semaine.
- **FR-040** : Une réplique signalée par plus de 10 membres distincts MUST être suspendue jusqu'à décision de l'administration.
- **FR-041** : Le fil MUST pouvoir présenter une carte de joute (manche ouverte : défi, répliques publiées, vote) et une carte de résultat de joute, au plus une de chaque par chargement.

**Transverses**

- **FR-042** : Aucune mécanique de ce lot ne MUST créditer de points d'engagement ; le score de jeu et la réputation peuvent évoluer selon les règles existantes.
- **FR-043** : Toute création, modification, modération et décision de l'administration MUST être journalisée.
- **FR-044** : Toutes les transitions (fin de semaine, tour de tournoi, manche de joute) MUST se faire à la lecture, une seule fois même en cas de lectures simultanées.

### Key Entities

- **Division** : un niveau de ligue, avec son rang et son nom.
- **Ligue** : un groupe d'au plus 30 membres d'une division pour une semaine donnée.
- **Membre de ligue** : la place d'un membre dans une ligue, et son résultat de fin de semaine (montée, maintien, descente).
- **Série d'activité** : par membre, jours consécutifs, meilleure série, gels, dernier jour compté.
- **Tournoi** : le format d'un concours, avec sa taille de tableau et sa durée de tour.
- **Tour** et **Match** : les étapes du tableau, et l'affrontement de deux photos d'un tour (avec têtes de série, vainqueur, voix).
- **Voix de match** : le choix d'un membre dans un match, comptée ou non.
- **Alliance** : deux peuples liés par une alliance à plaisanterie.
- **Joute** : une Bataille des alliances, avec ses 3 manches, ses défis et son vainqueur.
- **Camp** : le choix d'un membre pour une joute.
- **Réplique** : la réponse d'un membre à une manche (texte, audio, état de modération).
- **Voix de joute** : le choix d'une réplique par un membre dans une manche.
- **Titre** : Champion, Légende locale, Griot de la semaine, calculés à la lecture.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** : Un membre voit sa ligue, son rang et sa série en un seul coup d'œil depuis la page Activités, sans navigation supplémentaire.
- **SC-002** : 100 % des passages de semaine, de tour et de manche testés se résolvent une seule fois, même avec des consultations simultanées.
- **SC-003** : Un concours tournoi de 16 photos se déroule de la qualification à la finale sans aucune intervention de l'administration après sa création.
- **SC-004** : Dans les 30 jours suivant le lancement, la part des membres actifs qui jouent au moins 3 jours par semaine augmente de 20 % (cible de pilotage).
- **SC-005** : Aucune réplique de joute n'est visible par un autre membre avant d'avoir été acceptée en modération.
- **SC-006** : Les voix des comptes créés après l'ouverture d'un tour ou d'une manche n'entrent dans aucun résultat, dans 100 % des cas testés.
- **SC-007** : La page Activités s'affiche sur téléphone sans débordement horizontal et charge ses sections principales en moins de 2 secondes sur une connexion mobile ordinaire.

## Assumptions

- **Temps universel** pour les jours, les semaines et les échéances. L'affichage le dit en heure de Dakar (UTC+0), proche de la majorité des membres d'Afrique de l'Ouest.
- **Divisions** : 5 suffisent au lancement ; une sixième pourra s'ajouter quand les ligues de Kilimandjaro se rempliront.
- **Pas de prime de score** pour la montée en ligue : elle gonflerait le Championship. La récompense est la division elle-même, plus la distinction Kilimandjaro.
- **Têtes de série** : avec qualification, l'ordre du classement existant du concours ; sans qualification, un tirage au sort.
- **Audio des répliques** : mêmes contrôles que les extraits sonores d'épreuves (format reconnu, 1 Mo au plus).
- **Alliances** : saisies par l'administration à partir des alliances connues, comme le cousinage entre Sérères et Peuls ou entre Dogons et Bozos. Aucune liste n'est imposée par le système.
- **Journée du pays** : prévue au rail par la proposition, elle relève du Lot 4 et n'est pas dans ce lot.
- **Hors périmètre** : matchs en direct et cadeaux (Lot 3), défis vidéo (spec 015), ligues entre amis, notifications de fin de semaine.

## Dependencies

- Features 013 (score de jeu, gains, modules, pays du joueur, extraits sonores), 014 (concours : dépôt, modération, vote à l'aveugle, classement, jury, récompenses) et 016 (cartes du fil, intercalation, réponse à cadre « fil »).
- Codimoi (versement d'une réplique gagnante).
- Profil membre (affichage des titres).
