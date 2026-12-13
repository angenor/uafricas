# Feature Specification: Le Tour d'Afrique en voyage

**Feature Branch**: `025-tour-afrique-voyage`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Le Tour d'Afrique en voyage (Lot B de la proposition specs/maquettes-activites/jeu-immersif.html). Le Tour d'Afrique existant (feature 020 : étapes de 5 épreuves par pays, étoiles par proportion 100/80/60 %, pays voisins ouverts par réussite, départ au pays d'origine, prime par étoile, score à la découverte seulement) devient un voyage immersif, SANS changer ses règles de score ni de progression. Trois moments : la carte du voyage, l'arrivée dans un pays, les rencontres. Le décor d'un pays est éditable au back-office, avec repli quand il manque. Contraintes : anti-fuite, crédits, mobile 3G, accessibilité, plein écran, 0 point d'engagement, sac et passeport dérivés des étapes réussies. Premier contenu : Afrique de l'Ouest et les 6 pays des visites guidées."

## Contexte

Le Tour d'Afrique (feature 020) fonctionne : le joueur traverse le continent pays par pays, chaque pays est une étape de 5 épreuves notée de 1 à 3 étoiles, et réussir un pays ouvre ses voisins. Mais l'expérience ressemble à n'importe quelle série de questions : on choisit un pays dans une liste ou sur une carte, puis on répond à cinq questions sur fond blanc. On ne sent ni le voyage, ni le pays où l'on arrive.

Cette feature habille le même jeu en **voyage** : une carte du monde où l'on déplace son pion, une **arrivée** en grand dans chaque pays (photo, ambiance, salut local), des **rencontres** avec des habitants qui posent les questions, un **passeport** qui se tamponne et un **sac de souvenirs** qui se remplit. Les règles de score, d'étoiles et de progression ne changent pas : seul l'habillage change.

Maquette de référence : `specs/maquettes-activites/jeu-immersif.html`, section 3.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Voyager sur la carte (Priority: P1)

Un membre ouvre le Tour d'Afrique. L'écran entier est une carte du continent, sans menu du site autour. Son pion — le griot — est posé sur le dernier pays atteint. Les pays où il peut aller brillent ; ceux qu'il a réussis portent un tampon ; les autres restent voilés. En haut, son passeport (pays tamponnés sur 55) et ses étoiles. En bas, son sac de souvenirs. Il touche un pays voisin : le pion part le long d'un trajet en pointillés, avec un bruit de route, et arrive dans le pays.

**Why this priority**: c'est le changement que le joueur voit en premier et qui donne le sentiment de voyager. Il suffit, seul, à transformer le Tour : même sans décor de pays, partir de la carte et y revenir après chaque étape crée la boucle du voyage.

**Independent Test**: ouvrir le Tour avec un compte qui a déjà réussi deux pays, vérifier que le pion est sur le dernier pays réussi, que les voisins ouverts se distinguent des pays voilés, toucher un voisin, voir le trajet puis l'étape de ce pays démarrer.

**Acceptance Scenarios**:

1. **Given** un membre qui n'a encore réussi aucun pays, **When** il ouvre le Tour, **Then** son pion est posé sur son pays de départ (règle existante : origine, puis résidence, puis pays de départ par défaut) et ce pays brille comme première destination.
2. **Given** un membre qui a réussi plusieurs pays, **When** il ouvre le Tour, **Then** son pion est posé sur le dernier pays réussi, les pays réussis portent un tampon, les pays ouverts brillent et les pays voilés ne sont pas touchables.
3. **Given** la carte du voyage, **When** le membre touche un pays ouvert, **Then** le pion suit un trajet animé d'environ 2 secondes jusqu'à ce pays, puis l'arrivée s'affiche.
4. **Given** un membre qui a demandé moins d'animations sur son appareil, **When** il touche un pays, **Then** le pion change de pays sans trajet animé.
5. **Given** un membre qui a coupé le son du jeu, **When** il voyage, **Then** aucun son n'est joué, ni bruit de route ni ambiance.
6. **Given** un visiteur non connecté, **When** il ouvre le Tour, **Then** il voit la carte et peut toucher son pays de départ par défaut, mais le voyage lui demande de se connecter avant la première étape.
7. **Given** un pays « bientôt disponible » (pas assez d'épreuves), **When** le membre le touche, **Then** le pion ne part pas et une bulle du griot indique que ce pays n'est pas encore jouable ; il reste traversable comme aujourd'hui.

---

### User Story 2 - Arriver dans un pays et y faire des rencontres (Priority: P1)

Le pion arrive au Mali. L'écran montre une grande photo du pays, le salut « I ni ce ! » avec sa traduction (« Bonjour, en bambara »), le nom du pays et trois habitants à rencontrer. Une ambiance sonore se lance si le membre a déjà touché l'écran et n'a pas coupé le son. Il touche « Partir à la rencontre » : chaque épreuve de l'étape lui est posée par l'un des habitants, dans une bulle, sur un fond tiré du pays. Les réponses s'affichent en cartes. À chaque bonne réponse, l'habitant lui tend un souvenir **emballé** ; les paquets s'ouvrent à la fin de l'étape et rejoignent le sac. Après la dernière épreuve, si l'étape est réussie, le passeport se tamponne avec la date, puis le joueur revient sur la carte, où les nouveaux voisins brillent.

**Why this priority**: c'est le cœur de l'immersion demandée : « avoir l'impression de naviguer dans le jeu, et que les questions viennent à nous ». Sans ce moment, la carte ne mène qu'à la même série de questions qu'avant.

**Independent Test**: pour un pays doté d'un décor complet, lancer l'étape, vérifier la photo, le salut et sa traduction, les trois habitants, que chacune des 5 épreuves est posée par un habitant, qu'une bonne réponse montre un souvenir, et que le tampon apparaît en fin d'étape réussie.

**Acceptance Scenarios**:

1. **Given** un pays au décor complet, **When** le pion y arrive, **Then** l'arrivée montre sa photo en plein écran avec son crédit, son salut local et sa traduction, son nom et trois habitants ; le nom de la langue du salut n'est révélé qu'à la fin de l'étape.
2. **Given** l'arrivée, **When** le membre lance les rencontres, **Then** les 5 épreuves de l'étape s'enchaînent, chacune posée par l'un des trois habitants à tour de rôle, avec le même chronomètre, la même correction et le même score qu'aujourd'hui.
3. **Given** une rencontre, **When** le membre répond juste, **Then** l'habitant lui tend un souvenir emballé, sans en montrer le contenu ; à la fin de l'étape, les souvenirs gagnés sont déballés (nom, image, crédit).
4. **Given** une rencontre, **When** le membre répond faux ou laisse filer le temps, **Then** la bonne réponse est montrée comme aujourd'hui, l'habitant réagit, et aucun souvenir n'est offert.
5. **Given** la fin de l'étape, **When** elle atteint au moins une étoile, **Then** le passeport se tamponne avec le nom du pays et la date du jour, les étoiles s'affichent, puis le retour à la carte montre les voisins nouvellement ouverts.
6. **Given** la fin de l'étape, **When** elle n'atteint aucune étoile, **Then** aucun tampon n'est posé, le griot encourage à rejouer, et le retour à la carte ne change rien.
7. **Given** un membre qui quitte en cours d'étape, **When** il revient, **Then** il retrouve l'étape là où les règles actuelles la laissent (reprise ou épreuve comptée sans réponse), sans perte de progression du voyage.

---

### User Story 3 - Retrouver son passeport et son sac de souvenirs (Priority: P2)

Depuis la carte, le membre ouvre son passeport : une page par pays réussi, avec le tampon, la date de la première réussite et les étoiles. Il ouvre son sac : les souvenirs gagnés, rangés par pays, chacun avec son image, son nom et son crédit.

**Why this priority**: c'est ce qui donne envie de revenir et de compléter la collection, mais le voyage (P1) est déjà jouable sans ces deux vues.

**Independent Test**: avec un compte qui a réussi trois pays avec des nombres d'étoiles différents, ouvrir le passeport et le sac, vérifier les tampons, les dates et le nombre de souvenirs par pays.

**Acceptance Scenarios**:

1. **Given** un membre qui a réussi 3 pays, **When** il ouvre son passeport, **Then** il voit 3 tampons, chacun avec la date de la première réussite et la meilleure note en étoiles.
2. **Given** un pays réussi avec 2 étoiles et dont le décor compte 3 souvenirs, **When** le membre ouvre son sac, **Then** 2 souvenirs de ce pays y figurent et le 3ᵉ est montré comme « à gagner ».
3. **Given** un membre qui améliore sa note d'un pays de 2 à 3 étoiles, **When** il ouvre son sac, **Then** le 3ᵉ souvenir de ce pays y figure.
4. **Given** un pays réussi sans souvenir dans son décor, **When** le membre ouvre son sac, **Then** ce pays n'y apparaît pas, mais son tampon figure au passeport.

---

### User Story 4 - Composer le décor d'un pays au back-office (Priority: P2)

Un administrateur ouvre la liste des 55 pays du Tour, voit pour chacun ce qui manque (photo, son, salut, habitants, souvenirs), et compose le décor : il téléverse ou choisit une photo libre et saisit son crédit, choisit un son d'ambiance, saisit le salut et sa traduction, désigne trois habitants et jusqu'à trois souvenirs parmi les médias libres du jeu. Il prévisualise l'arrivée telle que la verra le joueur, puis publie.

**Why this priority**: sans back-office, chaque pays demande une modification livrée par l'équipe technique ; le contenu de départ (US5) peut cependant être livré par un jeu de données semé, ce qui permet de jouer avant que le back-office existe.

**Independent Test**: composer le décor d'un pays qui n'en a pas, le publier, puis ouvrir l'arrivée de ce pays côté membre et y retrouver chaque élément.

**Acceptance Scenarios**:

1. **Given** la liste des pays, **When** l'administrateur l'ouvre, **Then** chaque pays montre l'état de son décor (complet, partiel, absent) et ce qui manque.
2. **Given** un décor en cours, **When** l'administrateur ajoute une photo sans crédit, **Then** la publication est refusée tant que l'auteur, la licence et la source ne sont pas renseignés.
3. **Given** une photo téléversée, **When** elle est enregistrée, **Then** ses métadonnées (dont la géolocalisation) sont retirées et elle est réduite à 1600 px de côté au plus.
4. **Given** un décor publié, **When** l'administrateur le dépublie, **Then** le pays revient à l'habillage de repli sans que la progression d'aucun joueur ne change.
5. **Given** chaque modification de décor, **When** elle est enregistrée, **Then** elle figure au journal d'audit.

---

### User Story 5 - Un premier voyage déjà habité (Priority: P3)

À la livraison, les pays d'Afrique de l'Ouest et les pays des six visites guidées ont un décor complet, tiré de médias sous licence libre déjà présents ou ajoutés et crédités. Les autres pays ont l'habillage de repli et restent jouables.

**Why this priority**: c'est du contenu ; il dépend de l'existence du voyage (US1, US2) mais pas l'inverse.

**Independent Test**: voyager dans trois pays d'Afrique de l'Ouest et un pays hors de la liste, vérifier le décor complet des trois premiers et le repli du quatrième.

**Acceptance Scenarios**:

1. **Given** la livraison, **When** on fait le compte des décors, **Then** au moins 19 pays (les 16 d'Afrique de l'Ouest plus l'Éthiopie, le Zimbabwe et l'Afrique du Sud) ont un décor complet.
2. **Given** un pays sans décor, **When** le pion y arrive, **Then** l'arrivée montre le drapeau du pays en grand, aucun son, un habitant générique et aucun souvenir, et l'étape se joue normalement.

---

### Edge Cases

- **Photo de décor qui répond à une épreuve** : une épreuve « Quel est ce site ? » ou « Dans quelle ville se trouve ce monument ? » ne doit pas être posée sur la photo de ce même site. Pendant les rencontres, la photo du pays n'est jamais montrée nette derrière une question : elle est floutée et assombrie, et une épreuve qui porte son propre média le montre à la place, comme aujourd'hui.
- **Salut ou son qui répond à une épreuve** : une épreuve « Dans quelle langue dit-on… ? » ne doit pas être précédée du nom de cette langue. À l'arrivée, le salut est montré avec sa traduction mais sans le nom de la langue, révélé en fin d'étape ; l'ambiance ne joue jamais pendant une rencontre et ne peut pas être l'enregistrement d'une épreuve de langue.
- **Souvenir qui répond à une épreuve** : un souvenir (plat, instrument, tissu) montré après la première réponse pourrait souffler une épreuve suivante de la même étape. Les souvenirs restent emballés pendant les rencontres et ne sont déballés qu'à la fin de l'étape ; ils ne sont pas envoyés au navigateur avant.
- **Photo d'un site sur lequel porte une épreuve** : si la photo du décor montre un site touristique du pays, les épreuves tirées de ce site sont écartées des étapes de ce pays.
- **Décor partiel** : chaque élément manquant a son propre repli (photo → drapeau, son → silence, salut → « Bienvenue » sans langue, habitant → habitant générique, souvenirs → aucun). Un décor partiel n'empêche jamais de jouer.
- **Pays réussi avant cette feature** : le passeport et le sac le montrent comme les autres ; la date du tampon est celle de la première réussite déjà enregistrée.
- **Étape rejouée** : rejouer un pays déjà réussi ne pose pas un second tampon ; une meilleure note met à jour les étoiles du tampon et peut ajouter des souvenirs.
- **Décor modifié après coup** : si un administrateur change les souvenirs d'un pays, le sac des joueurs montre les souvenirs du décor actuel, au nombre de leurs étoiles.
- **Son sur mobile** : aucun son n'est chargé ni joué avant le premier geste du joueur sur l'écran.
- **Réseau lent** : la carte s'affiche avant les photos ; l'arrivée montre d'abord le drapeau du pays puis la photo dès qu'elle est chargée ; une photo qui ne charge pas laisse le drapeau.
- **Joueur au clavier ou lecteur d'écran** : chaque pays touchable est atteignable au clavier, la liste des pays reste disponible comme alternative à la carte, chaque image a une alternative texte et le trajet animé n'empêche pas d'agir.

## Requirements *(mandatory)*

### Functional Requirements

**Règles inchangées**

- **FR-001** : Le voyage DOIT reprendre sans modification les règles du Tour d'Afrique de la feature 020 : composition d'une étape (5 épreuves du pays), chronomètre, correction, score à la découverte seulement, étoiles par proportion, prime par étoile, ouverture des voisins, pays de départ, pays « bientôt disponibles » traversables.
- **FR-002** : Le voyage NE DOIT créditer aucun point d'engagement ; seul le score de jeu existant est crédité, par les mêmes mécanismes qu'aujourd'hui.
- **FR-003** : Le passeport et le sac DOIVENT être déduits des étapes déjà réussies et de leurs meilleures notes ; ils NE DOIVENT PAS introduire de nouvel état de score ni de nouvelle source de gain.

**Carte du voyage (US1)**

- **FR-004** : La carte du voyage DOIT occuper tout l'écran, sans la navigation du site, avec une sortie explicite vers la page Activités.
- **FR-005** : Le pion DOIT être posé sur le dernier pays réussi, ou à défaut sur le pays de départ du joueur.
- **FR-006** : La carte DOIT distinguer visuellement les pays réussis (tampon), ouverts (mis en valeur), bientôt disponibles et voilés ; seuls les pays ouverts ou réussis lancent un voyage.
- **FR-007** : Toucher un pays ouvert DOIT animer le pion le long d'un trajet jusqu'à ce pays, en 2,5 secondes au plus, puis afficher l'arrivée ; l'animation DOIT être supprimée quand le joueur a demandé moins d'animations.
- **FR-008** : La carte DOIT afficher en permanence le nombre de pays tamponnés sur 55, le total des étoiles, un accès au passeport et un accès au sac.
- **FR-009** : Une liste des pays touchables DOIT rester disponible comme alternative à la carte (clavier, lecteur d'écran, petits pays).

**Arrivée et rencontres (US2)**

- **FR-010** : L'arrivée DOIT montrer la photo du pays en plein écran avec son crédit, le nom du pays, le salut local et sa traduction, et les habitants à rencontrer.
- **FR-011** : Chaque épreuve de l'étape DOIT être présentée par un habitant du décor, les trois habitants se relayant ; la bulle de l'habitant contient l'énoncé de l'épreuve.
- **FR-012** : Pendant une rencontre, la photo du pays DOIT être floutée et assombrie ; ni le salut, ni le son d'ambiance, ni aucun souvenir NE DOIVENT être présentés avant la correction de l'épreuve.
- **FR-013** : Une bonne réponse DOIT faire apparaître, après la correction, un souvenir **emballé** dont le contenu n'est pas révélé ; en fin d'étape, les souvenirs gagnés (selon FR-017) sont déballés. Le contenu des souvenirs NE DOIT PAS être transmis au joueur avant la fin de l'étape. Ce moment est un habillage et ne modifie pas le score.
- **FR-013b** : Le nom de la langue du salut NE DOIT être révélé qu'en fin d'étape. Si la photo du décor est rattachée à un site touristique du pays, les épreuves tirées de ce site NE DOIVENT PAS être tirées dans les étapes de ce pays.
- **FR-014** : En fin d'étape, si au moins une étoile est obtenue, l'écran DOIT montrer le tampon du pays avec la date du jour et les étoiles, puis ramener à la carte où les voisins nouvellement ouverts sont signalés.
- **FR-015** : Les sons (trajet, ambiance) DOIVENT respecter le réglage de son du jeu, ne DOIVENT être chargés qu'après le premier geste du joueur, et l'ambiance DOIT pouvoir être coupée à tout moment.

**Passeport et sac (US3)**

- **FR-016** : Le passeport DOIT lister les pays réussis avec, pour chacun, la date de la première réussite et la meilleure note en étoiles.
- **FR-017** : Le sac DOIT montrer, pour chaque pays réussi, autant de souvenirs de son décor que d'étoiles obtenues (3 au plus), dans l'ordre fixé par le décor ; les souvenirs restant à gagner sont montrés comme tels.
- **FR-018** : Chaque souvenir DOIT afficher son nom, son image et le crédit de son média.

**Décor et back-office (US4)**

- **FR-019** : Un décor de pays DOIT pouvoir porter : une photo et son crédit (auteur, licence, source), un son d'ambiance facultatif et son crédit, un salut, la langue du salut et sa traduction, trois habitants, et jusqu'à trois souvenirs ordonnés.
- **FR-020** : Les habitants DOIVENT être des illustrations remplaçables sous licence libre (ou produites par la plateforme), avec un nom d'affichage et une alternative texte ; un habitant générique sert de repli.
- **FR-021** : Les souvenirs DOIVENT être choisis parmi les médias libres du jeu déjà crédités, ou ajoutés avec leur crédit.
- **FR-022** : Un administrateur DOIT pouvoir voir l'état du décor des 55 pays, composer un décor, le prévisualiser, le publier et le dépublier ; seuls les décors publiés sont servis aux joueurs.
- **FR-023** : La publication d'un décor DOIT être refusée si un média n'a pas de crédit complet.
- **FR-024** : Une photo téléversée DOIT être débarrassée de ses métadonnées et réduite à 1600 px de côté au plus avant d'être servie.
- **FR-025** : Toute création, modification, publication ou dépublication de décor DOIT être journalisée dans l'audit.
- **FR-026** : Chaque élément absent d'un décor DOIT avoir un repli (drapeau, silence, salut neutre, habitant générique, aucun souvenir) ; un pays sans décor DOIT rester entièrement jouable.

**Accessibilité et performance**

- **FR-027** : Chaque image (photo, habitant, souvenir, tampon) DOIT avoir une alternative texte ; toutes les actions DOIVENT être réalisables au clavier.
- **FR-028** : La carte du voyage DOIT être utilisable avant le chargement des photos ; l'arrivée DOIT afficher le drapeau du pays tant que la photo n'est pas chargée.

**Contenu de départ (US5)**

- **FR-029** : À la livraison, les 16 pays d'Afrique de l'Ouest, l'Éthiopie, le Zimbabwe et l'Afrique du Sud DOIVENT avoir un décor publié complet, entièrement crédité, sous licence libre ; ce contenu DOIT pouvoir être rejoué sans doublon sur un autre environnement.

### Key Entities

- **Décor de pays** : l'habillage d'un pays dans le voyage. Rattaché à un pays ; porte la photo et son crédit, le son d'ambiance et son crédit, le salut, sa langue et sa traduction, l'état (brouillon, publié) et ses habitants et souvenirs. Un pays a au plus un décor.
- **Habitant** : un personnage qui pose les questions. Illustration, nom d'affichage, alternative texte, crédit. Réutilisable d'un pays à l'autre ; un habitant générique sert de repli.
- **Souvenir** : un objet du pays offert au joueur. Nom, image, crédit, rang dans le décor (1 à 3).
- **Passeport** (dérivé) : la liste des pays réussis par un joueur, avec date de première réussite et meilleure note. Calculé depuis les étapes réussies existantes, jamais stocké à part.
- **Sac** (dérivé) : pour chaque pays réussi, les souvenirs de rang inférieur ou égal au nombre d'étoiles. Calculé, jamais stocké à part.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** : Un joueur passe de la carte au premier habitant d'un pays en moins de 10 secondes, trajet compris.
- **SC-002** : 100 % des 55 pays restent jouables, qu'ils aient un décor complet, partiel ou aucun.
- **SC-003** : Pour un même joueur et une même série de réponses, le score, les étoiles, les primes et les pays ouverts sont identiques avant et après la feature.
- **SC-004** : Aucune épreuve d'étape n'est présentée avec, à l'écran et net, un média ou un texte du décor qui en donne la réponse (vérifié sur toutes les épreuves des 19 pays décorés).
- **SC-005** : 100 % des médias affichés dans le voyage (photos, sons, habitants, souvenirs) montrent un crédit complet.
- **SC-006** : Sur une connexion mobile lente, la carte du voyage est utilisable en moins de 3 secondes et une arrivée montre au moins le drapeau en moins d'une seconde.
- **SC-007** : Le voyage se parcourt entièrement au clavier, et avec animations réduites aucun trajet n'est animé.
- **SC-008** : Dans le mois suivant la mise en ligne, la part des joueurs du Tour qui enchaînent au moins deux pays dans une même visite augmente nettement par rapport au mois précédent (objectif indicatif : +30 %).

## Assumptions

- Les règles et données de la feature 020 (étapes, étoiles, primes, plateau calculé, pays de départ, première réussite) restent la source de vérité ; la date de tampon est celle de la première réussite déjà enregistrée par cette feature.
- Une étape garde 5 épreuves ; trois habitants suffisent, ils se relaient (le premier pose les épreuves 1 et 4, le deuxième les épreuves 2 et 5, le troisième l'épreuve 3).
- Le nombre de souvenirs d'un pays dans le sac suit les étoiles (1 étoile = 1 souvenir) : c'est la façon la plus simple de dériver le sac sans nouvel état, et elle récompense l'amélioration d'une note.
- Les habitants sont des illustrations produites dans le style du griot existant (remplaçables), et non des photos de personnes réelles.
- Les saluts locaux sont saisis par l'équipe éditoriale à partir de sources vérifiables ; le contenu de départ est préparé par la plateforme, comme les seeds 014 et 015.
- Les photos de départ viennent des médias libres déjà présents (`public/medias-jeu/sites`, `visites`, `panoramas`) ou de nouvelles photos sous licence libre ajoutées avec leur crédit ; les sons d'ambiance viennent des sons libres existants, à l'exclusion des enregistrements de langue utilisés par des épreuves.
- Le gabarit plein écran des parties (`africans-jeu`), le griot, les sons du jeu et le réglage de son existants sont réutilisés.
- La page actuelle du Tour (en-tête de jeu, carte et fiche de pays) est remplacée par la carte du voyage ; l'ancienne présentation n'est pas conservée en parallèle.

## Hors périmètre

- Toute modification des règles de score, d'étoiles, de primes ou d'ouverture des pays.
- De nouvelles épreuves ou de nouveaux types d'épreuves (les rencontres posent les épreuves existantes).
- Des récompenses nouvelles (points d'engagement, badges ou distinctions liés aux souvenirs).
- Le parcours de langue Afrolang (Lot C), traité dans une feature distincte.
