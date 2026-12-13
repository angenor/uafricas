# Feature Specification: En cuisine — comprendre un plat en le préparant

**Feature Branch**: `029-en-cuisine`

**Created**: 2026-12-03

**Status**: Draft

**Input**: Lot E de `specs/analyse-immersion-activites.md` : « des jeux qui permettent de comprendre la gastronomie africaine, dans un environnement immersif capable de nous envoyer concocter le repas, comprendre les ingrédients qui ont concouru à mettre en place ce plat ». Six recettes de départ, construites sur les recettes déjà publiées dans les fiches pays.

## Contexte

Les fiches pays portent déjà 54 recettes rédigées pour UAfricas, avec ingrédients, étapes, histoire et photo créditée. On les lit ; on ne les « fait » pas. Et l'on ignore ce qu'elles racontent du monde : le manioc, l'arachide, la tomate et le piment du mafé sont arrivés des Amériques ; le teff de l'injera est africain ; les lentilles du koshari viennent du Croissant fertile ; le curcuma du bobotie vient d'Asie.

« En cuisine » met le joueur au marché, puis aux fourneaux, puis à table : choisir les bons ingrédients, découvrir d'où ils viennent, remettre la préparation dans l'ordre, lire l'histoire du plat. Habillage `DESIGN.md` (« Carnet de route »).

Six recettes de départ, toutes issues du contenu publié des fiches pays : tigadèguèna ou mafé (Mali), injera (Éthiopie), koshari (Égypte), bobotie (Afrique du Sud), riz jollof (Nigeria), matapa (Mozambique).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Faire son marché (Priority: P1)

Un membre ouvre « En cuisine » et choisit un plat. Il arrive au marché : un étal de dix ingrédients environ, ceux du plat mêlés à des intrus vraisemblables. Il remplit son panier en touchant les ingrédients, puis le vérifie. Chaque ingrédient se retourne : bon ou non, et surtout **d'où il vient** (Afrique, Amériques, Asie, Proche-Orient, Europe, ou produit local), avec une phrase sur son arrivée. Un récapitulatif par région d'origine résume les provenances du panier.

**Why this priority**: c'est le savoir que l'analyse demande (« comprendre les ingrédients qui ont concouru à ce plat ») et l'entrée du jeu. Seul, il a déjà de la valeur.

**Independent Test**: ouvrir un plat, composer un panier avec une erreur, le vérifier, constater les bons et les intrus et l'origine de chacun ; recommencer jusqu'au panier juste.

**Acceptance Scenarios**:

1. **Given** un plat ouvert, **When** le marché s'affiche, **Then** les ingrédients du plat et 4 intrus sont mélangés sur l'étal, chacun avec son nom.
2. **Given** l'étal, **When** le membre touche un ingrédient, **Then** il passe dans le panier ; le toucher à nouveau l'en retire.
3. **Given** un panier, **When** le membre le vérifie, **Then** chaque ingrédient de l'étal indique s'il appartient au plat et d'où il vient ; les ingrédients du plat oubliés sont signalés.
4. **Given** un panier juste, **When** il est vérifié, **Then** le membre passe aux fourneaux ; sinon il peut corriger et revérifier.
5. **Given** les provenances du panier, **When** la vérification s'affiche, **Then** une phrase les résume (« 3 ingrédients sur 6 sont venus des Amériques »).

---

### User Story 2 - Aux fourneaux et à table (Priority: P1)

Après le marché, le membre lit les étapes de préparation de la recette, une à une, puis l'histoire du plat avec sa photo et son crédit, et un lien vers la fiche pays. Il lance alors l'épreuve : trois questions sur l'écran de partie habituel (remettre la préparation dans l'ordre, retrouver un ingrédient venu d'ailleurs, situer le pays). Rejouable ; seule la première bonne réponse à une épreuve rapporte.

**Why this priority**: l'épreuve fait le jeu et ancre la mémoire ; elle réutilise la recette déjà publiée.

**Independent Test**: terminer le marché, parcourir les étapes et l'histoire, lancer l'épreuve, vérifier correction et score ; la rejouer : aucun score sur une épreuve déjà réussie.

**Acceptance Scenarios**:

1. **Given** le marché réussi, **When** le membre avance, **Then** les étapes de préparation de la recette s'affichent une à une, puis l'histoire, la photo créditée et le lien vers la fiche.
2. **Given** l'histoire lue, **When** le membre lance l'épreuve, **Then** une partie de toutes les épreuves jouables du plat s'ouvre sur l'écran de partie.
3. **Given** une épreuve déjà réussie, **When** elle l'est de nouveau, **Then** elle ne rapporte rien ; aucun point d'engagement n'est jamais crédité.
4. **Given** un visiteur, **When** il lance l'épreuve, **Then** on lui demande de se connecter ; le marché, les étapes et l'histoire restent libres.

---

### User Story 3 - La carte des cuisines (Priority: P2)

La page « En cuisine » montre les plats disponibles avec leur photo, leur pays et l'état du membre : non cuisiné, marché réussi (mémorisé sur l'appareil), maîtrisé (toutes les épreuves réussies). Un compteur dit combien de plats sont maîtrisés.

**Why this priority**: la boucle de retour, et un pas de plus vers le carnet commun ; aucun stockage nouveau.

**Independent Test**: réussir un marché sans l'épreuve, maîtriser un autre plat, vérifier les deux états et le compteur.

**Acceptance Scenarios**:

1. **Given** un plat dont toutes les épreuves ont été réussies, **When** la page s'affiche, **Then** il porte le tampon « Maîtrisé ».
2. **Given** un plat dont le marché a été réussi sur cet appareil, **When** la page s'affiche, **Then** il porte « Marché fait ».
3. **Given** un membre connecté, **When** la page s'affiche, **Then** le compteur indique les plats maîtrisés sur le nombre publié.

---

### User Story 4 - Six plats et un référentiel d'ingrédients (Priority: P2)

À la mise en service, six plats sont jouables, rattachés aux recettes existantes, avec leurs ingrédients clés et leurs intrus, et un référentiel d'23 ingrédients dont l'origine est vérifiée.

**Acceptance Scenarios**:

1. **Given** une base vierge de ce contenu, **When** il est appliqué, **Then** 6 plats, 23 ingrédients et 18 épreuves jouables existent.
2. **Given** le contenu déjà appliqué, **When** il est rejoué, **Then** rien n'est créé en double.
3. **Given** une origine discutée (oignon, koshari), **When** elle s'affiche, **Then** la phrase le dit.

### Edge Cases

- **Recette dépubliée ou supprimée** : le plat disparaît de la page et ses épreuves ne sont plus servies (règle commune des épreuves rattachées à une source).
- **Photo de recette absente** : la carte et l'histoire s'affichent sans photo.
- **Panier vide** : « Vérifier » reste inactif.
- **Ingrédient sans origine claire** (produit d'élevage, poisson) : rangé « produit local », sans carte.
- **Marché sur un petit écran** : l'étal passe en grille de 2 colonnes, le panier en bandeau.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Un plat DOIT être rattaché à une recette publiée des fiches pays ; ses étapes, son histoire, sa photo et son crédit en viennent.
- **FR-002**: Le marché DOIT présenter les ingrédients clés du plat (4 à 6) mêlés à 4 intrus, dans un ordre aléatoire.
- **FR-003**: La vérification du panier DOIT montrer, pour chaque ingrédient de l'étal, s'il appartient au plat et son origine (région et phrase), et signaler les ingrédients oubliés.
- **FR-004**: Le marché NE DOIT rapporter aucun score : c'est un parcours d'apprentissage ; le score vient de l'épreuve.
- **FR-005**: Les étapes de préparation et l'histoire DOIVENT s'afficher après le marché, avec la photo et son crédit et un lien vers la recette dans la fiche pays.
- **FR-006**: Le membre connecté DOIT pouvoir lancer une partie des épreuves jouables du plat (au moins 2) sur l'écran de partie existant ; rejouable, score à la première bonne réponse seulement, aucun point d'engagement.
- **FR-007**: Les épreuves d'un plat DOIVENT utiliser les types existants (ordre, choix, carte), être rattachées à la recette comme source, et passer la revue habituelle.
- **FR-008**: La page DOIT indiquer « Maîtrisé » (calculé depuis les réponses) et « Marché fait » (mémorisé sur l'appareil).
- **FR-011**: Seules les recettes du contenu déployé des fiches pays (seed 016) DOIVENT servir de plats de départ : une recette semée seulement en local n'existe pas en production.
- **FR-009**: Un référentiel d'ingrédients DOIT porter, pour chacun, une région d'origine parmi Afrique, Amériques, Asie, Proche-Orient, Europe, produit local, et une phrase vérifiée ; une origine discutée est présentée comme telle.
- **FR-010**: Six plats de départ, 23 ingrédients et trois épreuves par plat DOIVENT être fournis, rejouables sans doublon.

### Key Entities

- **Plat** : une recette des fiches pays mise en jeu ; accroche, ingrédients clés (4 à 6), intrus (4), état de publication.
- **Ingrédient** : nom, région d'origine, phrase d'origine (domestication, arrivée en Afrique).
- **Épreuve de plat** : une épreuve du jeu dont la source est la recette, jouée dans une partie dédiée ou mélangée.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un membre fait le marché d'un plat et lit sa vérification en moins de 2 minutes.
- **SC-002**: 100 % des origines d'ingrédients affichées sont soutenues par une source citée dans la recherche du lot.
- **SC-003**: 6 plats et 18 épreuves jouables dès la mise en service ; rejouer le contenu ne crée aucun doublon.
- **SC-004**: À 375 px, l'étal, le panier et la vérification tiennent sans défilement horizontal.
- **SC-005**: Rejouer une épreuve déjà réussie ne fait jamais monter le score.

## Assumptions

- **Gestes de cuisine** (piler, tamiser, régler le feu) : hors de ce lot ; ils viendront comme un mini-jeu à part.
- **Images d'ingrédients** : pas de photo tierce dans ce lot ; chaque ingrédient est une étiquette au nom, colorée par sa région d'origine.
- **Score** : celui des épreuves ordinaires, à la découverte seulement (cadre de partie dédié, comme les Découvertes).
- **Marché fait** : préférence de confort en local ; « Maîtrisé » se calcule au serveur.
- **Saisie au back-office** : hors périmètre ; le contenu vient d'un seed généré ; les épreuves se revoient au back-office existant.
