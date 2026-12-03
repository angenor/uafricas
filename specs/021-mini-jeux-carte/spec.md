# Feature Specification: Mini-jeux de carte : Silhouette, Pays mystère, Puzzle

**Feature Branch**: `021-mini-jeux-carte`

**Created**: 2026-12-03

**Status**: Draft

**Input**: Lot 6 de la gamification. Trois mini-jeux sur l'habillage du Lot 5 (griot, sons, carte) : Silhouette (l'ombre d'un pays, le trouver parmi 4), Pays mystère (chaud-froid : distance, direction et un indice de plus à chaque essai, 6 essais), Puzzle (reconstituer la carte d'une région).

## Contexte

Le Lot 5 (feature 020) a donné à la carte d'Afrique un rôle de plateau et un habillage ludique : griot, sons, écrans de fin. Ce lot ajoute trois façons de jouer avec la même carte, chacune exerçant une compétence différente : reconnaître une forme, raisonner par la géographie, assembler.

### Décisions prises par le porteur du projet (2026-12-03)

- **Ordre** : Silhouette, puis Pays mystère, puis Puzzle.
- **Pays mystère, score dégressif** : trouvé au 1er ou 2e essai, score plein ; au 3e ou 4e, moitié ; au 5e ou 6e, un point ; sinon zéro, et le pays est révélé.
- **Puzzle, record seulement** : temps et erreurs gardés comme record personnel par zone, plus une petite prime unique à la première complétion d'une zone. Aucun score par pièce : la forme d'une pièce dit déjà où elle va, un script le résoudrait seul.

### Décisions héritées

- **H2** : aucun point d'engagement, seulement le score de jeu.
- **La bonne réponse ne part jamais avant la réponse** pour tout ce qui rapporte du score (Silhouette, Pays mystère).
- **Découverte seulement** (020, R2) : dans les modes qui se rejouent, une épreuve ne rapporte qu'à la première réponse du membre.
- **Aucune tâche de fond**, **inspiration de mécaniques seulement** (aucun nom, visuel ni son repris d'un jeu existant).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Silhouette (Priority: P1)

Depuis « Pose le pays », le membre choisit l'indice **Silhouette**. Chaque question montre l'ombre d'un pays, sans aucun nom, et quatre propositions. Il en choisit une. Le bon pays s'allume alors sur la carte, à côté, pour qu'il voie où se trouve la forme qu'il vient de reconnaître.

**Why this priority** : c'est l'ajout le plus simple. Une forme de dérivation nouvelle et un indice de plus dans un mode qui existe.

**Independent Test** : dériver et valider les silhouettes, jouer une série « Afrique de l'Ouest × silhouette », vérifier que l'image servie ne permet pas de déduire le pays, puis vérifier la correction et le record.

**Acceptance Scenarios**:

1. **Given** une série silhouette lancée, **When** une question s'affiche, **Then** elle montre une image de la forme du pays et quatre noms de pays, sans que rien dans la page ne nomme le pays attendu.
2. **Given** une réponse, **When** elle est corrigée, **Then** le bon nom est marqué et le pays s'allume sur la carte de la zone.
3. **Given** une série terminée, **When** le récapitulatif s'affiche, **Then** il montre score, temps et record, comme pour les autres indices.

### User Story 2 - Pays mystère (Priority: P1)

Le membre lance « Pays mystère » sur une zone. Une série compte 5 pays à deviner. Pour chacun, il désigne un pays sur la carte. S'il se trompe, il apprend à quelle **distance** se trouve le pays mystère, dans quelle **direction** (« au sud-est »), s'il se **rapproche** ou s'**éloigne** de son essai précédent, et reçoit un **indice** de plus (région, langue officielle, monnaie, initiale de la capitale). Il a 6 essais. Ses essais restent marqués sur la carte.

**Why this priority** : c'est le jeu le plus neuf. On raisonne avec la carte au lieu de réciter.

**Independent Test** : jouer un pays en 1 essai, un en 3, un en 6 sans le trouver ; vérifier distances, directions, indices, score dégressif et révélation finale.

**Acceptance Scenarios**:

1. **Given** un pays mystère, **When** le membre se trompe, **Then** il reçoit la distance en kilomètres (arrondie), la direction en 8 points, « plus chaud » ou « plus froid » par rapport à l'essai précédent, et un indice nouveau, sans le nom du pays.
2. **Given** le pays trouvé au 1er ou 2e essai, **When** la correction s'affiche, **Then** il gagne 4 points ; au 3e ou 4e, 2 points ; au 5e ou 6e, 1 point. La Journée d'un pays les multiplie comme ailleurs.
3. **Given** 6 essais faux, **When** le sixième est corrigé, **Then** le pays est révélé et rien n'est gagné.
4. **Given** un pays déjà proposé dans la même manche, **When** le membre le redésigne, **Then** l'essai est refusé sans être compté.
5. **Given** le temps de la manche écoulé (2 minutes), **When** le membre veut continuer, **Then** le pays est révélé et compte sans réponse.

### User Story 3 - Puzzle de la carte (Priority: P2)

Le membre choisit une zone. La carte de la zone s'affiche vide, et les pièces (les formes des pays, sans nom) attendent en dessous, mélangées. Il choisit une pièce puis touche l'endroit où elle va. Juste : la pièce se pose et le nom apparaît. Faux : la pièce tremble, et une erreur est comptée. Quand tout est posé, il voit son temps, ses erreurs et son record.

**Why this priority** : c'est le plus plaisant visuellement, mais il ne touche pas au score.

**Independent Test** : compléter une région, vérifier temps (mesuré par le serveur), erreurs, record, prime unique à la première complétion, puis aucune prime à la seconde.

**Acceptance Scenarios**:

1. **Given** un puzzle lancé, **When** le membre pose une pièce au bon endroit, **Then** elle se fixe et le pays se nomme.
2. **Given** une pièce posée au mauvais endroit, **When** il la lâche, **Then** elle revient dans le plateau et une erreur est comptée.
3. **Given** un puzzle terminé, **When** le bilan s'affiche, **Then** le temps est celui mesuré par le serveur, entre le lancement et la fin.
4. **Given** une zone complétée pour la première fois, **When** le bilan s'affiche, **Then** une prime unique est versée ; les fois suivantes, seul le record peut changer.
5. **Given** un clavier ou un lecteur d'écran, **When** il joue, **Then** il peut choisir une pièce puis un pays dans une liste.

### Edge Cases

- Micro-États (Cap-Vert, Seychelles, Comores, Maurice, São Tomé) : silhouettes agrandies pour rester lisibles ; au puzzle, posables par la liste.
- Pays mystère hors de la zone désignée : refusé sans compter d'essai.
- Puzzle abandonné : aucun record, aucune prime ; une nouvelle partie recommence.
- Puzzle terminé trop vite pour être humain (moins d'une seconde par pièce) : la partie est enregistrée mais ne compte ni pour le record ni pour la prime.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001** : La dérivation propose une épreuve « silhouette » par pays : une image de sa forme générée par la plateforme, quatre propositions de pays, revue comme les autres.
- **FR-002** : L'image d'une silhouette ne contient ni nom, ni code, ni coordonnées réutilisables du pays ; son nom de fichier est aléatoire.
- **FR-003** : « Pose le pays » gagne l'indice « silhouette », avec les mêmes zones, séries, records et règle de découverte.
- **FR-004** : Le Pays mystère se joue en séries de 5 pays d'une zone, 6 essais et 2 minutes par pays.
- **FR-005** : Chaque essai faux renvoie la distance (km, arrondie à 50), la direction (8 points), le sens (« plus chaud » ou « plus froid ») et un indice nouveau tant qu'il en reste. Le pays attendu n'est révélé qu'à la fin de la manche.
- **FR-006** : Le score d'un pays mystère trouvé vaut 4, 2 ou 1 selon l'essai (1–2, 3–4, 5–6), multiplié par la Journée d'un pays, et seulement à la découverte.
- **FR-007** : Les distances se mesurent entre les capitales, par la formule du grand cercle.
- **FR-008** : Le puzzle mesure le temps côté serveur, du lancement à la fin, et garde par membre et par zone le meilleur temps (puis le moins d'erreurs).
- **FR-009** : La première complétion d'une zone verse une prime unique de 10 points de score de jeu ; aucune autre récompense n'est attachée au puzzle.
- **FR-010** : Les trois jeux portent le griot, les sons et l'écran de fin du Lot 5, et respectent la réduction des animations.
- **FR-011** : Les contours de la carte (licence CC BY 4.0) sont crédités là où les silhouettes sont décrites.

### Key Entities

- **Épreuve silhouette** : épreuve à choix, image générée, rattachée au pays.
- **Épreuve mystère** : épreuve « carte » dont l'énoncé ne nomme pas le pays, avec une liste d'indices progressifs.
- **Essai mystère** : un pays proposé, son rang dans la manche, sa distance.
- **Partie de puzzle** et **record de puzzle** : zone, début, fin, erreurs, temps.

## Success Criteria *(mandatory)*

- **SC-001** : 55 silhouettes et 55 pays mystères dérivables, au moins 50 de chaque validés à la mise en ligne.
- **SC-002** : Un pays mystère se trouve en moyenne en moins de 4 essais par un joueur qui lit les indices.
- **SC-003** : Aucune réponse de Silhouette ni de Pays mystère n'est déductible des données reçues avant la réponse.
- **SC-004** : Aucune prime de puzzle versée deux fois pour une même zone et un même membre.
- **SC-005** : Le puzzle d'une région se complète au doigt sur un téléphone de 375 px.

## Assumptions

- Coordonnées : celles des capitales, ajoutées au référentiel des pays là où elles manquent.
- Les contours viennent de la carte déjà utilisée (`@svg-maps/world`, CC BY 4.0), recopiés côté serveur pour générer les silhouettes.
- **Risque accepté au puzzle** : un script qui attend une seconde par pièce peut déclarer un puzzle terminé et toucher la prime (10 par zone, 60 au plus pour un membre). Aucun score par pièce, donc rien d'autre à gagner.
- Hors périmètre : classements dédiés, mode à plusieurs, cartes du fil.
