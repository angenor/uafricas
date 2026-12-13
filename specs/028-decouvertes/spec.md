# Feature Specification: Les Découvertes — l'atelier des inventeurs

**Feature Branch**: `028-decouvertes`

**Created**: 2026-12-03

**Status**: Draft

**Input**: Lot D de `specs/analyse-immersion-activites.md` : « un jeu qui nous permet de voir les inventeurs africains avec leur invention et, si possible, les explications de leur invention, dans un environnement immersif ». Un atelier où l'on prend un objet, où l'on comprend comment il fonctionne pas à pas sur un schéma qu'on fait avancer soi-même, où l'on découvre qui l'a conçu, où et quand, puis où l'on passe une courte épreuve. Dix premières découvertes, toutes sourcées.

## Contexte

Les activités font jouer sur des pays, des langues, des proverbes. Rien ne montre ce que l'Afrique a inventé, calculé, soigné, bâti. Les listes « d'inventeurs africains » qui circulent en ligne mélangent faits établis et affirmations gonflées ; la plateforme ne publie que ce qu'une source sérieuse soutient.

« Les Découvertes » est un **lieu**, pas une liste : un atelier où chaque objet attend sur un établi. On le prend, on le fait fonctionner, on rencontre son auteur, puis on vérifie ce qu'on a compris. Habillage : `DESIGN.md` (« Carnet de route »).

Les dix premières découvertes : l'os d'Ishango (compter), l'acier des Haya (fondre le fer), la pyramide de Djéser (bâtir en pierre), al-Qarawiyyin (enseigner), les manuscrits de Tombouctou (transmettre), la tomodensitométrie d'Allan Cormack (voir à l'intérieur du corps), la femtochimie d'Ahmed Zewail (filmer une réaction chimique), le Cardiopad d'Arthur Zang (soigner à distance), l'éolienne de William Kamkwamba (produire son électricité), le laboratoire de datation au carbone 14 de Cheikh Anta Diop (dater le passé).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Entrer dans l'atelier et comprendre un objet (Priority: P1)

Un membre ouvre « Les Découvertes ». Il voit l'atelier : des objets posés, chacun avec son schéma au trait, son domaine (mathématiques, médecine, énergie…) et une époque, rangés le long d'une frise du plus ancien au plus récent. Il en choisit un. L'écran de la découverte montre l'objet en grand et une question d'accroche ; il fait avancer le schéma étape par étape (bouton « Étape suivante », flèches du clavier, ou en touchant le schéma) : chaque étape anime une partie du schéma et l'explique en deux ou trois phrases. À la dernière étape, l'auteur, son pays et son époque sont révélés, avec un lien vers sa fiche quand elle existe et la liste des sources.

**Why this priority**: c'est l'expérience demandée : voir l'invention et comprendre comment elle marche. Sans épreuve, elle a déjà une valeur ; sans elle, l'épreuve n'a pas de sens.

**Independent Test**: ouvrir l'atelier, vérifier que les dix découvertes sont rangées de la plus ancienne à la plus récente, en ouvrir une, parcourir toutes ses étapes au clavier et au toucher, vérifier que l'auteur n'apparaît qu'à la fin et que les sources sont listées.

**Acceptance Scenarios**:

1. **Given** l'atelier, **When** il s'affiche, **Then** les découvertes publiées apparaissent sur une frise, de la plus ancienne à la plus récente, chacune avec son schéma, son titre, son domaine et son époque.
2. **Given** l'atelier, **When** le membre choisit un domaine, **Then** seules les découvertes de ce domaine restent visibles.
3. **Given** une découverte ouverte, **When** le membre avance d'une étape, **Then** le schéma change pour montrer cette étape et le texte de l'étape s'affiche ; il peut revenir en arrière.
4. **Given** une découverte ouverte, **When** le membre n'a pas atteint la dernière étape, **Then** le nom de l'auteur n'est pas affiché (le titre parle de l'objet, pas de la personne).
5. **Given** la dernière étape, **When** elle s'affiche, **Then** l'auteur, son pays, l'époque, un lien vers la fiche de la personnalité si elle existe et les sources (titres et liens) sont montrés.
6. **Given** un appareil réglé pour réduire les animations, **When** le membre avance, **Then** le schéma change d'état sans transition animée.
7. **Given** un lecteur d'écran, **When** le membre avance, **Then** le texte de l'étape est annoncé et le schéma a une description textuelle de l'étape en cours.

---

### User Story 2 - Vérifier ce qu'on a compris (Priority: P1)

À la fin d'une découverte, le membre lance « Passer l'épreuve » : trois épreuves sur cette découverte, jouées sur l'écran de partie habituel (chronomètre, correction, griot). Par exemple : une question sur le principe, remettre les étapes de fonctionnement dans l'ordre, situer le pays sur la carte. Il peut la rejouer ; seule la première bonne réponse à une épreuve rapporte du score.

**Why this priority**: c'est ce qui fait un jeu de l'atelier et ce qui ancre l'apprentissage ; c'est aussi ce qui alimente le carnet.

**Independent Test**: terminer une découverte, lancer l'épreuve, répondre, vérifier la correction et le score, la relancer et vérifier qu'une épreuve déjà réussie ne rapporte plus rien.

**Acceptance Scenarios**:

1. **Given** une découverte, **When** le membre lance son épreuve, **Then** une partie de toutes les épreuves jouables de cette découverte (3 au départ) s'ouvre sur l'écran de partie plein écran.
2. **Given** la partie terminée, **When** le bilan s'affiche, **Then** un bouton ramène à l'atelier.
3. **Given** une épreuve déjà réussie dans une partie précédente, **When** le membre la réussit à nouveau, **Then** elle ne rapporte aucun score (seule la découverte rapporte, comme au Tour d'Afrique).
4. **Given** un visiteur non connecté, **When** il lance l'épreuve, **Then** on lui demande de se connecter ; l'atelier et les étapes lui restent accessibles.
5. **Given** une découverte dont moins de 2 épreuves sont jouables, **When** elle s'affiche, **Then** le bouton d'épreuve est absent et l'atelier reste consultable.

---

### User Story 3 - Le carnet des découvertes (Priority: P2)

Dans l'atelier, chaque objet porte l'état du membre : non ouvert, parcouru, compris (toutes ses épreuves réussies au moins une fois). Un compteur « 4 découvertes comprises sur 10 » se lit en tête de l'atelier.

**Why this priority**: c'est le premier pas du carnet commun demandé par l'analyse (lot C) ; il donne envie de revenir sans rien coûter de nouveau.

**Independent Test**: parcourir une découverte sans l'épreuve, en réussir une autre entièrement, vérifier les deux états et le compteur ; vérifier que rien n'est stocké en plus des réponses déjà enregistrées.

**Acceptance Scenarios**:

1. **Given** une découverte dont toutes les épreuves jouables ont été réussies au moins une fois, **When** l'atelier s'affiche, **Then** elle porte le tampon « Comprise ».
2. **Given** une découverte dont toutes les étapes ont été vues sur cet appareil, **When** l'atelier s'affiche, **Then** elle porte la mention « Parcourue » (mémorisée localement, sans compte requis).
3. **Given** un membre connecté, **When** l'atelier s'affiche, **Then** le compteur indique le nombre de découvertes comprises sur le nombre publié.

---

### User Story 4 - Dix découvertes de départ (Priority: P2)

À la mise en service, dix découvertes existent avec leur schéma, de 4 à 6 étapes, leur auteur, leur pays, leur époque, au moins une source chacune, et trois épreuves chacune.

**Why this priority**: sans contenu, rien à visiter. Le contenu est soigné : chaque affirmation est soutenue par une source citée.

**Independent Test**: appliquer le contenu deux fois, vérifier 10 découvertes, leurs étapes et 30 épreuves jouables, sans doublon.

**Acceptance Scenarios**:

1. **Given** une base vierge de ce contenu, **When** il est appliqué, **Then** 10 découvertes publiées, 4 à 6 étapes chacune, 3 épreuves jouables chacune existent.
2. **Given** le contenu déjà appliqué, **When** il est rejoué, **Then** rien n'est créé en double.
3. **Given** une découverte dont un point est discuté par les historiens (calendrier lunaire d'Ishango, températures des fours haya), **When** l'étape concernée s'affiche, **Then** le texte le dit (« selon les fouilles de… », « une hypothèse discutée »).

### Edge Cases

- **Schéma absent ou illisible** : l'écran affiche le texte des étapes sans schéma ; la découverte reste lisible.
- **Personnalité absente des fiches pays** : l'auteur est affiché sans lien.
- **Découverte collective ou sans auteur unique** (os d'Ishango, acier des Haya, manuscrits) : l'« auteur » est un peuple, une ville ou « auteur inconnu » ; la révélation de fin dit « qui » au sens large.
- **Découverte retirée** : elle disparaît de l'atelier ; ses épreuves ne sont plus servies ; les scores acquis restent.
- **Rejouer l'épreuve** : autorisé sans limite ; aucun score après la première bonne réponse à chaque épreuve.
- **Étapes au clavier** : flèche droite et gauche, Espace avance ; aucun raccourci actif quand un champ a le focus.
- **Atelier sans découverte publiée** : un état vide explique que l'atelier ouvre bientôt.

## Requirements *(mandatory)*

### Functional Requirements

**Atelier**

- **FR-001**: Le système DOIT présenter les découvertes publiées dans un atelier, rangées par date du plus ancien au plus récent, avec schéma, titre, domaine et époque.
- **FR-002**: Le membre DOIT pouvoir filtrer l'atelier par domaine.
- **FR-003**: L'atelier DOIT être consultable sans compte.

**Découverte**

- **FR-004**: Une découverte DOIT se parcourir par étapes (4 à 6), chacune associant un état du schéma et un texte court ; le membre avance et recule par boutons, clavier et toucher.
- **FR-005**: Le nom de l'auteur NE DOIT apparaître qu'à la dernière étape ; avant, la découverte est désignée par son objet.
- **FR-006**: La dernière étape DOIT montrer l'auteur, le pays, l'époque, les sources (titre et lien) et, si elle existe, un lien vers la fiche de la personnalité sur la plateforme.
- **FR-007**: Un point discuté par les historiens DOIT être présenté comme tel dans le texte.
- **FR-008**: Le schéma DOIT avoir une description textuelle par étape, et les transitions DOIVENT respecter la préférence « réduire les animations ».

**Épreuve**

- **FR-009**: Le membre connecté DOIT pouvoir lancer, depuis une découverte, une partie de ses seules épreuves jouables, sur l'écran de partie existant.
- **FR-010**: Une épreuve d'une découverte NE DOIT rapporter du score qu'à la première bonne réponse du membre (rejouable sans gain), et aucun point d'engagement.
- **FR-011**: Les épreuves d'une découverte DOIVENT utiliser les types existants (choix, ordre, carte) et passer par la revue habituelle.
- **FR-012**: Les épreuves des découvertes DOIVENT aussi pouvoir être servies dans une partie « Découvertes » mélangée.

**Carnet**

- **FR-013**: L'atelier DOIT indiquer, pour un membre connecté, les découvertes « comprises » (toutes leurs épreuves jouables réussies au moins une fois), calculées depuis ses réponses, sans table nouvelle de progression.
- **FR-014**: L'atelier DOIT indiquer les découvertes « parcourues » sur cet appareil, mémorisées localement.

**Contenu**

- **FR-015**: Dix découvertes de départ DOIVENT être fournies, chacune avec au moins une source vérifiable, un schéma dessiné pour la plateforme, 4 à 6 étapes et 3 épreuves, rejouables sans doublon.
- **FR-016**: Aucune affirmation exagérée ou non sourcée (« inventeur de la fibre optique », « père d'Internet ») NE DOIT être publiée.

### Key Entities

- **Découverte** : un objet, un savoir ou une technique ; titre, objet décrit sans l'auteur, accroche, domaine, époque (libellé et année de tri, négative avant notre ère), pays, auteur (personne, peuple ou « inconnu »), lien éventuel vers une personnalité des fiches pays, schéma et sa description, sources, état de publication.
- **Étape d'une découverte** : rang, titre, texte, état du schéma à montrer, description textuelle de cet état.
- **Épreuve de découverte** : une épreuve du jeu rattachée à une découverte, jouée dans une partie dédiée ou mélangée.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un membre parcourt toutes les étapes d'une découverte en moins de 3 minutes.
- **SC-002**: 100 % des découvertes de départ citent au moins une source vérifiable, et aucune ne porte d'affirmation contredite par ses sources.
- **SC-003**: Les 10 découvertes et leurs 30 épreuves sont jouables dès la mise en service ; rejouer le contenu ne crée aucun doublon.
- **SC-004**: Sur 375 px de large, l'atelier et l'écran de découverte s'affichent sans défilement horizontal, schéma et texte d'étape visibles ensemble.
- **SC-005**: Rejouer une épreuve déjà réussie ne fait jamais monter le score.

## Assumptions

- **Score** : celui des épreuves ordinaires (selon la difficulté), à la découverte seulement, comme le Tour d'Afrique et les visites ; aucune prime ni distinction à ce stade.
- **Schémas** : dessinés pour la plateforme en SVG (aucune image tierce), au trait, dans la palette de `DESIGN.md` ; une photo réelle de l'objet pourra s'ajouter plus tard.
- **Parcourue** : mémorisée dans le navigateur (préférence de confort) ; « Comprise » se calcule côté serveur.
- **Saisie au back-office** : hors périmètre de ce lot ; le contenu vient d'un seed généré, comme 014–018. Les épreuves, elles, se corrigent et se revoient au back-office existant.
- **Liens vers les personnalités** : par le nom, quand la personne figure dans les fiches pays ; sinon pas de lien.
- **Hors périmètre** : photos des objets, frise interactive zoomable, découvertes proposées par les membres, badges.
