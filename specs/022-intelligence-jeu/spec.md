# Feature Specification: Intelligence du jeu — qualité des questions, mesure, calibration et enchaînement adaptatif

**Feature Branch**: `022-intelligence-jeu`

**Created**: 2026-12-03

**Status**: Draft

**Input**: Analyse du 2026-12-03. Certaines questions se devinent sans rien savoir, la difficulté n'est ni mesurée ni utilisée, et l'enchaînement des questions ne s'ajuste pas au joueur. Quatre lots : A (qualité des questions), B (mesure), C (calibration), D (enchaînement adaptatif).

## Contexte

Le socle de jeu (features 013 à 021) sait dériver des épreuves du contenu publié, les servir sans jamais livrer la bonne réponse avant la réponse, et varier les séries (une épreuve par source, rotation des formes et des modules, pas de question qui donne la réponse d'une autre). Il ne sait rien de la **difficulté réelle** d'une épreuve ni du **niveau** d'un joueur.

### Constats mesurés en local (2026-12-03)

Base de test : 1 357 épreuves jouables, 442 réponses, 14 joueurs. Les taux sont des indices ; les défauts de structure sont certains.

- **Difficulté figée et inutilisée** : 1 319 épreuves sur 1 366 ont la difficulté 1, valeur par défaut de toute épreuve dérivée. Elle ne joue que sur le score ; le tirage l'ignore ; aucune réponse ne la corrige. Écarts observés : vrai ou faux 93 % de bonnes réponses en 0,9 s, contre 14 % pour l'auteur d'une citation et 0 % pour « le plus vaste ».
- **Mauvaises réponses invraisemblables** : tirées au hasard sur tout le continent, une fois pour toutes. « Khartoum est la capitale de quel pays ? » propose Lesotho, Burundi, Tanzanie : on élimine sans savoir.
- **Indices lexicaux** : pour la monnaie, 24 épreuves sur 55 (44 %) ont une bonne réponse qui contient le nom du pays (« Somalie » → « Shilling somalien »), entourée de mauvaises réponses qui nomment d'autres pays (« Dinar libyen »).
- **Enchaînement sans progression** : la série est variée mais ni graduée, ni ajustée au joueur, et une question ratée n'est jamais reposée (un membre ne revoit pas ce qu'il a déjà vu).

### Référents

- Pelánek, *Applications of the Elo rating system in adaptive educational systems* (2016) — niveau du joueur et difficulté de la question estimés ensemble, réponse par réponse.
- Papoušek, Pelánek & Stanislav, *Adaptive practice of facts in domains with varied prior knowledge* (2014) — pratique adaptative de la géographie ; mauvaises réponses choisies parmi les confusions réelles des joueurs ; cible de réussite autour de 75 %.
- Haladyna, Downing & Rodriguez, *A review of multiple-choice item-writing guidelines* (2002) — toutes les propositions doivent être plausibles et homogènes.
- Gierl et al., *Developing, analyzing, and using distractors* (2017) ; Gierl & Haladyna, *Automatic Item Generation* (2012) — analyse des mauvaises réponses, génération automatique d'items.
- Settles & Meeder, *A trainable spaced repetition model for language learning* (2016) — répétition espacée.

### Décisions prises par le porteur du projet (2026-12-03)

- **Vrai ou faux** : retiré des parties sous sa forme à deux choix, remplacé par « Laquelle de ces affirmations est vraie ? » (1 vraie parmi 4) ; gardé tel quel dans la carte « Vrai ou fake » du fil.
- **Révisions** : une question « À revoir » réussie rapporte la moitié des points, arrondie à l'entier supérieur.
- **Maîtrise** : montrée au membre en cinq paliers nommés par région et par module ; le chiffre reste caché.

### Décisions héritées

- **H2** : le jeu ne crédite aucun point d'engagement, seulement le score de jeu.
- **La bonne réponse ne part jamais avant la réponse.**
- **Aucune tâche de fond** : tout calcul se fait à la réponse ou à la lecture.
- **Une épreuve n'est servie que si elle est servable** (une seule définition) et **un gain passe toujours par la même règle de crédit**.
- **Variété** : une épreuve par source avant toute deuxième, et jamais une question qui donne la réponse d'une autre. L'adaptation ne lève jamais ces règles.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Des mauvaises réponses qui font hésiter (Priority: P1) — Lot A

Le membre lit « Khartoum est la capitale de quel pays ? » et voit Soudan, Soudan du Sud, Égypte, Tchad. Pour répondre, il doit savoir. À la partie suivante, la même question peut revenir avec d'autres mauvaises réponses, tout aussi plausibles : il ne peut pas se souvenir de « celle qui n'était pas là la dernière fois ».

**Why this priority** : c'est le défaut que l'on remarque en jouant, et il se corrige sans attendre de données.

**Independent Test** : servir 50 fois chaque forme dont la réponse est un pays, une capitale ou une monnaie ; vérifier la proximité des mauvaises réponses, l'absence de bonne réponse parmi elles, et qu'elles varient d'une présentation à l'autre.

**Acceptance Scenarios**:

1. **Given** une épreuve dont la réponse est un pays, **When** elle est présentée, **Then** ses mauvaises réponses sont prises d'abord parmi les voisins du pays, puis dans sa région, puis ailleurs seulement si ces viviers sont épuisés.
2. **Given** une épreuve dont la réponse est une capitale, **When** elle est présentée, **Then** les mauvaises réponses sont des capitales de pays voisins ou de la même région.
3. **Given** une épreuve sur une monnaie, **When** elle est présentée, **Then** les mauvaises réponses sont des monnaies de la même famille quand elle existe (shillings, francs, dinars…), sinon de la même région.
4. **Given** une comparaison numérique (le plus peuplé, le plus vaste), **When** elle est présentée, **Then** les valeurs en jeu sont assez proches pour exiger de savoir, et l'écart avec la bonne réponse n'est jamais nul.
5. **Given** une même épreuve présentée deux fois au même membre, **When** il la revoit, **Then** les mauvaises réponses peuvent différer, mais restent toutes fausses.
6. **Given** une série partagée (duel, défi du jour ou de la semaine, Grand Quiz), **When** plusieurs joueurs reçoivent la même épreuve, **Then** ils voient exactement les mêmes propositions.

---

### User Story 2 - Aucune question ne se devine par le texte (Priority: P1) — Lot A

L'administrateur dérive des épreuves. Celles dont la bonne réponse se trahit (elle reprend un mot de l'énoncé, ou elle est la seule proposition à porter un indice) sont corrigées par le choix des mauvaises réponses quand c'est possible, sinon marquées avec la raison, et ne deviennent jouables qu'après décision de l'administrateur. Les épreuves déjà jouables sont contrôlées de la même façon.

**Why this priority** : 44 % des questions de monnaie se résolvent par simple correspondance de mots.

**Independent Test** : relancer le contrôle sur le stock actuel ; vérifier que « Somalie : quelle est sa monnaie ? » propose plusieurs shillings, ou est marquée, et qu'aucune épreuve jouable ne garde un indice détecté non traité.

**Acceptance Scenarios**:

1. **Given** une épreuve dont la bonne réponse contient un mot significatif de l'énoncé, **When** le contrôle passe, **Then** il cherche des mauvaises réponses qui portent le même trait (« Shilling kényan », « Shilling ougandais », « Shilling tanzanien ») ; s'il en trouve, l'indice est neutralisé ; sinon l'épreuve est marquée « indice dans l'énoncé ».
2. **Given** une épreuve dont la bonne réponse est la seule à se distinguer par sa forme (seule à nommer un pays, seule beaucoup plus longue, seule au format différent), **When** le contrôle passe, **Then** elle est traitée de la même façon.
3. **Given** une épreuve marquée, **When** l'administrateur l'ouvre en revue, **Then** il voit la raison, le mot ou le trait en cause, et peut la corriger, la rejeter ou l'accepter en connaissance de cause.
4. **Given** une épreuve de type vrai ou faux, **When** elle est servie, **Then** elle n'est plus servie seule dans une partie : elle devient « Laquelle de ces affirmations est vraie ? », une affirmation vraie parmi trois fausses du même thème ; le vrai ou faux à deux choix ne reste que dans la carte « Vrai ou fake » du fil.

---

### User Story 3 - La santé des épreuves, d'un coup d'œil (Priority: P2) — Lot B

L'administrateur ouvre « Santé des épreuves ». Il voit, pour chaque épreuve, le taux de bonnes réponses, le temps médian, si elle sépare les bons joueurs des autres, et combien de fois chaque mauvaise réponse a été choisie. Un filtre isole les épreuves à traiter : trop faciles, trop dures, qui ne départagent pas, ou avec une mauvaise réponse que personne ne choisit.

**Why this priority** : sans mesure, on ne sait pas si les corrections du lot A ont marché, et les lots C et D n'ont rien sur quoi s'appuyer.

**Independent Test** : jouer des séries avec plusieurs comptes de test aux profils différents, puis vérifier les indicateurs et les signalements de l'écran.

**Acceptance Scenarios**:

1. **Given** une épreuve à 30 réponses comptées ou plus, **When** l'administrateur ouvre l'écran, **Then** il voit le taux de bonnes réponses, le temps médian, l'indice de discrimination et la part de chaque mauvaise réponse.
2. **Given** une épreuve à moins de 30 réponses comptées, **When** elle est affichée, **Then** elle porte « données insuffisantes » et n'est signalée pour aucun défaut statistique.
3. **Given** une épreuve réussie à plus de 90 %, **When** l'écran est filtré « à traiter », **Then** elle apparaît comme « trop facile » ; à moins de 20 %, comme « trop dure » ; avec une discrimination nulle ou négative, comme « ne départage pas » ; avec une mauvaise réponse choisie par moins de 5 % des réponses, comme « mauvaise réponse morte ».
4. **Given** une épreuve signalée, **When** l'administrateur la traite (correction, retrait ou « garder telle quelle »), **Then** sa décision est journalisée et le signalement ne revient que si les chiffres changent nettement depuis.
5. **Given** une épreuve dont l'énoncé ou les propositions sont modifiés, **When** elle redevient jouable, **Then** ses mesures repartent de zéro.

---

### User Story 4 - Une difficulté mesurée, un score qui la reflète (Priority: P2) — Lot C

À chaque réponse comptée, le niveau du joueur et la difficulté de l'épreuve s'ajustent l'un par rapport à l'autre : réussir une question dure fait davantage monter le joueur, une question souvent ratée par de bons joueurs devient plus difficile. Le score gagné dépend de la difficulté mesurée, plus de la valeur saisie à la création. Le membre voit sa maîtrise progresser par région et par module.

**Why this priority** : c'est le cœur de l'intelligence du jeu ; il remplace une difficulté déclarée à 1 partout par une difficulté réelle.

**Independent Test** : rejouer l'historique des réponses existantes, vérifier que les épreuves notoirement faciles (vrai ou faux, nom sur la carte) se retrouvent en bas et les plus ratées en haut ; jouer une épreuve difficile et vérifier le score gagné.

**Acceptance Scenarios**:

1. **Given** un membre qui répond pour la première fois à une épreuve, **When** la réponse est corrigée, **Then** son niveau dans le module et la région de l'épreuve, ainsi que la difficulté de l'épreuve, sont mis à jour dans la même opération que la correction.
2. **Given** un membre qui répond à une épreuve déjà jouée, **When** la réponse est corrigée, **Then** son niveau peut évoluer, mais la difficulté de l'épreuve ne bouge pas (une épreuve déjà vue est plus facile pour ce membre-là).
3. **Given** une épreuve à 4 propositions, **When** sa difficulté est estimée, **Then** la part de réussite due au hasard (1 sur 4, ou 1 sur 2 pour un vrai ou faux) est prise en compte.
4. **Given** une bonne réponse, **When** le score est crédité, **Then** il vaut 1, 2 ou 3 points selon la tranche de difficulté mesurée de l'épreuve au moment de la réponse ; une épreuve aux données insuffisantes garde sa difficulté déclarée ; le score gagné n'est jamais recalculé ensuite.
5. **Given** un membre sur son espace « Mes activités », **When** il consulte sa progression, **Then** il voit sa maîtrise par région et par module en **paliers nommés** (cinq paliers) avec une jauge vers le palier suivant ; la valeur chiffrée du niveau n'est jamais montrée.
6. **Given** une réponse jugée suspecte (trop rapide pour avoir été lue), **When** elle est corrigée, **Then** elle compte pour le score comme aujourd'hui, mais n'ajuste ni le niveau ni la difficulté.

---

### User Story 5 - Une série qui monte en intensité et s'ajuste (Priority: P3) — Lot D

Le membre lance une partie libre. Les premières questions sont à sa portée, le cœur de la série le fait réussir environ trois fois sur quatre, la dernière est un défi. S'il enchaîne les erreurs, les questions suivantes s'adoucissent ; s'il réussit tout, elles se corsent.

**Why this priority** : c'est ce qui donne la sensation d'un jeu qui « connaît » le joueur, mais elle dépend du lot C.

**Independent Test** : avec un compte de niveau faible et un compte de niveau élevé, jouer dix parties libres chacun ; vérifier la forme de la série et le taux de réussite moyen.

**Acceptance Scenarios**:

1. **Given** une partie libre, **When** la série est composée, **Then** environ le premier cinquième vise une réussite prédite de 85 à 90 %, le cœur 70 à 75 %, et la dernière question environ 50 %.
2. **Given** une série en cours, **When** le membre répond, **Then** la question suivante tient compte de cette réponse, sans que la bonne réponse d'aucune question future soit connue du navigateur.
3. **Given** un membre sans historique, **When** il lance sa première partie, **Then** son niveau de départ est celui du joueur moyen.
4. **Given** un mode partagé (duel, défi du jour ou de la semaine, Grand Quiz, match en direct, carte « Vrai ou fake »), **When** sa série est composée, **Then** elle n'est pas personnalisée : tous les joueurs reçoivent les mêmes questions, ordonnées de la plus facile à la plus difficile.
5. **Given** un mode à record (Pose le pays, Puzzle), **When** une série est composée, **Then** elle n'est pas personnalisée, pour que les records restent comparables.
6. **Given** une étape du Tour d'Afrique, **When** ses 5 épreuves sont servies, **Then** elles vont de la plus facile à la plus difficile.

---

### User Story 6 - Revoir ce qu'on a raté (Priority: P3) — Lot D

Le membre a raté « la capitale de la Tanzanie ». Un jour plus tard, la question revient dans une partie libre, signalée « À revoir ». S'il la réussit, elle reviendra plus tard encore (3 jours, puis 7) ; s'il la rate, l'intervalle repart du début. Au bout de trois réussites espacées, elle est acquise et ne revient plus.

**Why this priority** : c'est ce qui transforme le jeu en apprentissage, mais seulement une fois que le reste est solide.

**Independent Test** : rater une épreuve, avancer l'horloge d'un jour, lancer une partie libre et vérifier qu'elle revient marquée ; enchaîner les réussites et vérifier les intervalles puis l'arrêt.

**Acceptance Scenarios**:

1. **Given** une épreuve ratée en partie libre ou en série thématique, **When** l'échéance de révision est atteinte, **Then** elle peut revenir dans une partie libre, marquée « À revoir », jusqu'à au plus un cinquième de la série.
2. **Given** une révision réussie, **When** la correction s'affiche, **Then** l'échéance suivante passe à l'intervalle supérieur (1, 3, 7 jours) ; à la troisième réussite, l'épreuve est acquise.
3. **Given** une révision ratée, **When** la correction s'affiche, **Then** l'intervalle revient à 1 jour.
4. **Given** une révision réussie, **When** le score est crédité, **Then** il rapporte la **moitié** des points d'une question neuve de même difficulté, arrondie à l'entier supérieur (3 → 2, 2 → 1, 1 → 1).
5. **Given** une épreuve à réviser devenue non servable (retirée, source dépubliée), **When** une partie est composée, **Then** elle n'est pas servie et sort de la file.

---

### User Story 7 - Des séries thématiques cohérentes (Priority: P3) — Lot D

Le membre choisit « Les monnaies » ou « L'Afrique de l'Est ». La série ne contient que des questions de ce thème, toujours graduées et ajustées à son niveau dans ce thème.

**Why this priority** : c'est la cohérence que le tirage varié ne donne pas ; elle vient en dernier car elle s'appuie sur tout le reste.

**Independent Test** : lancer chaque thème du catalogue, vérifier qu'aucune question n'en sort, et que les règles de variété restent tenues.

**Acceptance Scenarios**:

1. **Given** le catalogue de thèmes, **When** le membre l'ouvre, **Then** il voit les régions d'Afrique et les familles de questions (capitales, monnaies, drapeaux, peuples et langues, cuisine et sites, personnalités et citations, proverbes), chacune avec le nombre de questions disponibles.
2. **Given** un thème choisi, **When** la série est composée, **Then** toutes ses questions relèvent du thème, avec la même gradation qu'une partie libre.
3. **Given** un thème qui compte moins de questions servables que la taille d'une série, **When** le catalogue s'affiche, **Then** le thème est indiqué comme indisponible plutôt que servi incomplet.

---

### Edge Cases

- **Démarrage à froid** : peu de joueurs et peu de réponses. La difficulté de départ d'une épreuve vient de la moyenne de sa forme, ajustée par la difficulté déclarée par l'administrateur ; elle ne bascule sur la mesure qu'au seuil de réponses comptées.
- **Pays sans voisin terrestre** (Madagascar, Maurice, Seychelles, Comores, Cap-Vert, São Tomé-et-Principe) : leurs mauvaises réponses viennent des pays les plus proches et de la même région.
- **Bonne réponse partagée** (le franc CFA pour 14 pays, une langue officielle commune) : aucune mauvaise réponse ne peut être une autre bonne réponse ; la règle actuelle reste en vigueur.
- **Vivier insuffisant** : si une épreuve n'a pas trois mauvaises réponses plausibles et distinctes, elle reprend le vivier élargi (tout le continent) plutôt que de n'être pas servie, et le signale dans la santé des épreuves.
- **Épreuve saisie** (Afrolang, épreuves rédigées à la main) : ses mauvaises réponses sont celles de l'auteur et ne sont pas retirées ; elle est mesurée, calibrée et contrôlée comme les autres.
- **Carte, ordre, paires** : pas de mauvaises réponses à tirer ; ces épreuves sont mesurées et calibrées, et leur part de hasard est celle de leur type.
- **Réponses concurrentes** à la même épreuve : deux corrections simultanées ne perdent aucune mise à jour de difficulté.
- **Abus** : plusieurs comptes qui ratent exprès pour faire baisser une difficulté. Seule la première réponse de chaque compte compte, les réponses suspectes ne comptent pas, et un compte ne pèse jamais plus qu'un autre.
- **Mode partagé et propositions retirées** : un duel différé joué à 48 h d'écart montre aux deux joueurs les mêmes propositions, même si le vivier a changé entre-temps.

## Requirements *(mandatory)*

### Functional Requirements

**Lot A — Qualité des questions**

- **FR-001** : Chaque forme dérivée MUST avoir un **vivier de mauvaises réponses plausibles**, classé par proximité : voisins, puis même région, puis le reste du continent pour une réponse pays ; capitales de pays voisins ou de la même région pour une capitale ; même famille, puis même région pour une monnaie ; valeurs proches pour une comparaison numérique.
- **FR-002** : Les mauvaises réponses d'une épreuve dérivée à choix MUST être tirées dans ce vivier **à chaque présentation**, les plus proches favorisées, et jamais égales à une bonne réponse possible.
- **FR-003** : Une fois assez de réponses recueillies, le vivier MUST favoriser les **confusions réellement observées** (mauvaises réponses souvent choisies pour cette épreuve ou pour ce pays).
- **FR-004** : Les propositions effectivement présentées MUST être enregistrées avec la réponse, pour permettre la correction, la mesure de chaque mauvaise réponse et l'égalité entre joueurs.
- **FR-005** : Dans une série partagée (duel, défi du jour ou de la semaine, Grand Quiz, match en direct, carte du fil), les propositions MUST être fixées une fois pour la série et identiques pour tous les joueurs.
- **FR-006** : Un **contrôle anti-indice** MUST s'appliquer à la dérivation et, une fois, à tout le stock jouable : bonne réponse qui reprend un mot significatif de l'énoncé, ou seule proposition qui se distingue par un trait (nom de pays, longueur, format).
- **FR-007** : Une épreuve à indice détecté MUST d'abord être corrigée par le choix de mauvaises réponses portant le même trait ; à défaut, elle MUST être marquée avec la raison, et ne MUST plus être servie tant que l'administrateur ne l'a pas corrigée ou acceptée explicitement.
- **FR-008** : Une épreuve vrai ou faux MUST ne plus être servie seule hors du fil ; dans une partie, les affirmations MUST être présentées en « Laquelle de ces affirmations est vraie ? » (une vraie, trois fausses du même thème), et un thème qui n'a pas trois fausses affirmations MUST ne pas produire cette question.

**Lot B — Mesure**

- **FR-009** : Le système MUST calculer, pour chaque épreuve, à partir des réponses comptées : taux de bonnes réponses, temps médian des bonnes réponses, indice de discrimination (écart de réussite entre les joueurs de niveau élevé et les autres), part de chaque mauvaise réponse présentée.
- **FR-010** : Une réponse **comptée** est la première réponse d'un compte à une épreuve, non suspecte, hors épreuve injouable ; une absence de réponse dans le temps compte comme un échec.
- **FR-011** : Aucun défaut statistique ne MUST être signalé sous **30 réponses comptées** ; ce seuil et ceux des signalements (90 %, 20 %, 5 %) MUST être réglables par l'administrateur.
- **FR-012** : L'écran « Santé des épreuves » MUST lister les épreuves avec leurs indicateurs, filtrables par module, forme, région et type de défaut (trop facile, trop dure, ne départage pas, mauvaise réponse morte, indice détecté, vivier insuffisant), et donner accès à la correction ou au retrait.
- **FR-013** : La décision de l'administrateur sur un signalement MUST être journalisée (audit), et un signalement traité ne MUST revenir que si l'indicateur concerné a franchi de nouveau son seuil après de nouvelles réponses.
- **FR-014** : Modifier l'énoncé, les propositions ou la bonne réponse d'une épreuve MUST remettre ses mesures et sa difficulté mesurée à zéro.

**Lot C — Calibration**

- **FR-015** : Chaque membre MUST avoir un **niveau** global, par module et par région, et chaque épreuve une **difficulté mesurée**, tous mis à jour à chaque réponse comptée, dans la même opération que la correction.
- **FR-016** : La mise à jour MUST suivre un modèle de type Elo qui tient compte de la part de hasard du type de réponse, avec un pas d'ajustement qui décroît à mesure que les réponses s'accumulent (une épreuve ou un joueur bien connus bougent moins).
- **FR-017** : La difficulté initiale d'une épreuve MUST venir de la moyenne de sa forme, ajustée par la difficulté déclarée ; le niveau initial d'un membre MUST être le niveau moyen.
- **FR-018** : L'historique des réponses existantes MUST servir une fois à la calibration initiale.
- **FR-019** : Le score d'une bonne réponse MUST être de 1, 2 ou 3 points selon la tranche de difficulté mesurée au moment de la réponse (la difficulté déclarée tant que les données sont insuffisantes) ; un score gagné n'est jamais recalculé ; les multiplicateurs existants (Journée d'un pays) s'appliquent ensuite comme aujourd'hui.
- **FR-020** : Le membre MUST pouvoir consulter sa maîtrise par région et par module en cinq paliers nommés avec une jauge vers le suivant, sans jamais voir la valeur chiffrée.

**Lot D — Enchaînement**

- **FR-021** : En partie libre, la série MUST être graduée (échauffement, cœur, défi final) selon la réussite prédite par le niveau du membre et la difficulté des épreuves, en visant 70 à 75 % de réussite au cœur ; la cible MUST être réglable par l'administrateur.
- **FR-022** : En partie libre, chaque question MUST être choisie en tenant compte des réponses précédentes de la même série ; la bonne réponse d'une question future ne MUST jamais être envoyée au navigateur.
- **FR-023** : Les modes partagés et les modes à record MUST rester non personnalisés ; les modes partagés et les étapes du Tour d'Afrique MUST ordonner leurs questions de la plus facile à la plus difficile.
- **FR-024** : Les règles de variété existantes (une épreuve par source d'abord, rotation des formes et des modules, aucune question qui donne la réponse d'une autre) MUST primer sur l'adaptation.
- **FR-025** : Une épreuve ratée en partie libre ou en série thématique MUST entrer dans la **file de révision** du membre, avec des intervalles de 1, 3 puis 7 jours ; une révision ratée repart à 1 jour ; trois réussites espacées rendent l'épreuve acquise.
- **FR-026** : Les révisions échues MUST occuper au plus un cinquième d'une partie libre, être marquées « À revoir », et rapporter, quand elles sont réussies, la moitié des points d'une question neuve, arrondie à l'entier supérieur.
- **FR-027** : Le membre MUST pouvoir lancer une série sur un thème du catalogue (régions d'Afrique et familles de questions), graduée comme une partie libre ; un thème trop pauvre pour une série complète MUST être indiqué indisponible.

### Key Entities

- **Épreuve** (existante) : gagne une difficulté mesurée, un nombre de réponses comptées, un état de contrôle anti-indice (raison, trait en cause) et l'état de ses signalements.
- **Vivier de mauvaises réponses** : pour une épreuve dérivée, les mauvaises réponses possibles, chacune avec sa proximité (voisin, région, continent, confusion observée).
- **Présentation** : les propositions réellement montrées pour une réponse, et l'ordre dans lequel elles l'ont été.
- **Niveau du membre** : une valeur par membre et par domaine (global, module, région), avec le nombre de réponses qui l'ont formée.
- **Signalement de santé** : un défaut constaté sur une épreuve, la valeur qui l'a déclenché, la décision de l'administrateur et sa date.
- **Révision** : une épreuve ratée par un membre, son échéance, son palier (1, 3 ou 7 jours) et son nombre de réussites.
- **Thème de série** : une entrée du catalogue (une région ou une famille de formes) et la règle qui dit quelles épreuves en relèvent.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** : Aucune épreuve jouable ne garde un indice détecté non traité ; pour la monnaie, la part de bonnes réponses seules à porter le nom du pays passe de 44 % à 0 %.
- **SC-002** : Sur 1 000 présentations d'épreuves à réponse pays, au moins 90 % ont au moins deux mauvaises réponses voisines ou de la même région.
- **SC-003** : Parmi les épreuves à 30 réponses comptées ou plus, moins de 10 % sont réussies à plus de 90 %, trois mois après la mise en service.
- **SC-004** : En partie libre, pour au moins 80 % des membres actifs ayant joué 20 réponses ou plus, le taux de réussite moyen se situe entre 65 et 80 %.
- **SC-005** : Un administrateur trouve et traite une épreuve défectueuse depuis l'écran de santé en moins d'une minute.
- **SC-006** : Le taux de réussite d'une épreuve en révision est supérieur d'au moins 15 points à celui de la première rencontre.
- **SC-007** : Dans tout mode partagé, 100 % des joueurs d'une même série voient les mêmes questions et les mêmes propositions.
- **SC-008** : Le temps entre la réponse du membre et l'affichage de la correction ne s'allonge pas de façon perceptible (moins d'une seconde dans 95 % des cas).

## Assumptions

- **Aucune nouvelle forme de question** : la feature améliore les 37 formes existantes ; en créer d'autres relève d'une feature à part.
- **Aucune génération de questions par intelligence artificielle** dans cette feature.
- **Régions** : le découpage régional déjà employé par la Silhouette ; **voisinage** : celui du Tour d'Afrique.
- **Familles de monnaies** : établies une fois par l'équipe à partir des 55 pays (franc, shilling, dinar, livre, etc.), modifiables par l'administrateur.
- **Tranches de difficulté** : un tiers des épreuves calibrées dans chaque tranche par défaut, réglable par l'administrateur.
- **Réponse suspecte** : en dessous d'un temps minimal de lecture fixé par forme (par défaut 0,8 s pour un choix), réglable.
- **Engagement** : aucun point d'engagement n'est crédité, conformément à H2 ; le Championship continue de recevoir le score de jeu comme aujourd'hui.
- **Volume** : quelques milliers d'épreuves et quelques dizaines de milliers de réponses par mois ; les indicateurs se calculent à la lecture.
- **Ordre de livraison** : A, puis B, puis C, puis D ; chaque lot est utilisable seul, mais C a besoin des mesures de B et D du niveau de C.
