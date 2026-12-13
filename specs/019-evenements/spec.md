# Feature Specification: Les événements — Journée d'un pays, Mémoire des familles, défis vidéo, Fresque d'Afrique

**Feature Branch**: `019-evenements`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Lot 4 de la gamification : les événements. Journée d'un pays, concours annuel « Mémoire des familles », défis vidéo (spec 015), Fresque d'Afrique."

## Contexte

Les Lots 1 à 3 ont installé le jeu au quotidien (fil, batailles, ligues) et le direct (matchs, Grand Quiz). Le Lot 4 apporte les **temps forts du calendrier** : des événements datés, annoncés, dont la communauté parle avant et après. Chacun sert un des 10 projets :

| Événement | S'inspire de | Projet servi |
|---|---|---|
| **Journée d'un pays**, une fois par mois | Community Day de Pokémon GO | 8 Tourisme, « Découvre ton continent » |
| **Mémoire des familles**, concours annuel de photos anciennes et de récits | Wiki Loves Africa | 6 Mémoires |
| **Défis vidéo** de 60 secondes | Duo et Stitch de TikTok | 10 Langues, Afrolang |
| **Fresque d'Afrique**, une fois par an, 72 heures | r/place | 1 Unité, diaspora |

### Décisions prises par le porteur du projet (2026-12-03)

- **Ordre** : Journée d'un pays, Mémoire des familles, défis vidéo, Fresque d'Afrique.
- **Journée d'un pays** : programmée par l'administration (pays, date, accroche). Aucune rotation automatique.
- **Mémoire des familles** : un récit primé reste dans le concours, qui garde une **galerie permanente**. Aucun versement vers l'arbre généalogique ni vers Librafrica.
- **Défis vidéo** : la plateforme mesure la durée et retire la géolocalisation **côté serveur** (ffmpeg ajouté à l'image du backend). La spec [015](../015-defis-video/spec.md) s'applique telle quelle.

### Décisions héritées

- **H1 à H4** (2026-10-04) : vote à l'aveugle, aucun point d'engagement pour le jeu, modération avant publication, vidéo de 60 s.
- **Aucune tâche de fond** : tout se résout à la lecture.
- **Anti-fraude** : un compte créé après l'ouverture d'un événement peut participer, mais sa voix ou sa pose n'est pas comptée (Fresque : il regarde seulement).
- **Faible bande passante** : vignettes légères, état relu à intervalle court plutôt que temps réel lourd.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Jouer la Journée d'un pays (Priority: P1)

L'administration programme « Journée du Sénégal » le samedi 12 décembre, avec une accroche (« De Gorée au lac Rose ») et, en option, un concours photo éclair sur ses destinations.

**La veille**, une carte d'annonce passe dans le fil. **Le jour J**, la carte devient « C'est aujourd'hui » ; la page de la journée propose de jouer sur le pays dans chaque module qui a des épreuves sur lui, et montre le concours éclair. **Chaque bonne réponse à une épreuve sur ce pays rapporte le double** du score habituel, ce jour-là, quel que soit l'endroit où on la joue. Avoir joué pendant la journée compte pour la distinction « Explorateur du continent » (3 journées).

**Independent Test** : programmer une journée pour aujourd'hui, jouer une partie sur ce pays, vérifier le score doublé dans le journal des gains ; vérifier qu'une épreuve d'un autre pays reste au score normal, et que le lendemain le doublement cesse.

**Acceptance Scenarios**:

1. **Given** une journée publiée pour demain, **When** on ouvre le fil, **Then** une carte d'annonce l'indique, avec le pays et l'accroche.
2. **Given** la journée du jour, **When** un membre répond juste à une épreuve rattachée à ce pays (partie, défi, Vrai ou fake), **Then** son gain est multiplié par 2.
3. **Given** la journée du jour, **When** un membre répond juste à une épreuve d'un autre pays, **Then** son gain est inchangé.
4. **Given** deux journées, **When** l'administration tente d'en publier une seconde le même jour, **Then** c'est refusé.
5. **Given** un membre qui a joué pendant trois journées différentes, **When** il consulte ses badges, **Then** il a « Explorateur du continent ».

---

### User Story 2 - Participer à « Mémoire des familles » (Priority: P1)

Une fois par an, l'administration ouvre le concours « Mémoire des familles ». Un membre dépose une **photo ancienne** de sa famille, avec l'**année approximative** et un **récit** (qui, où, quelle histoire). La modération relit avant publication (H3). Le vote à l'aveugle (014) ou le tournoi (017) départage ; un **prix du jury** et un **prix du public** sont décernés. Après les résultats, la photo et le récit restent dans une **galerie permanente** « Mémoire des familles », édition par édition.

**Independent Test** : créer un concours rattaché à la collection « Mémoire des familles » avec récit obligatoire, déposer avec et sans récit, voter, clore, puis ouvrir la galerie permanente.

**Acceptance Scenarios**:

1. **Given** un concours de la collection avec récit obligatoire, **When** un membre dépose une photo sans récit, **Then** c'est refusé avec un message clair.
2. **Given** un dépôt avec récit, **When** il est publié puis présenté au vote, **Then** le votant voit la photo, l'année et le récit, sans l'auteur.
3. **Given** un concours de la collection terminé, **When** on ouvre la galerie permanente, **Then** on voit les éditions, leurs lauréats (jury et public) puis toutes les participations publiées, avec auteur, année et récit.

---

### User Story 3 - Défis vidéo (Priority: P2)

Repris de la spec [015](../015-defis-video/spec.md), user stories 1 à 4 : dépôt d'une vidéo de 60 s au plus, durée mesurée par la plateforme, géolocalisation retirée, image d'aperçu choisie ; modération en regardant la vidéo ; vote en regardant les deux vidéos, délai minimal de visionnage ; galerie sans lecture automatique.

---

### User Story 4 - Peindre la Fresque d'Afrique (Priority: P2)

Une fois par an, pendant 72 heures, une carte de l'Afrique en pixels s'ouvre à tous. Chaque membre pose **un pixel toutes les 60 secondes**, d'une couleur prise dans une palette de 16. Les pixels n'existent qu'**à l'intérieur de la silhouette du continent**. Tout le monde voit la fresque se remplir (relecture toutes les 3 s). À la fin, la fresque est figée et reste consultable. Chaque participant reçoit la distinction « Bâtisseur de la fresque » dès son premier pixel.

**Independent Test** : ouvrir une fresque, poser des pixels avec deux comptes, vérifier le délai entre deux poses, le refus hors silhouette, la mise à jour chez l'autre compte, puis la fin.

**Acceptance Scenarios**:

1. **Given** une fresque ouverte, **When** un membre pose un pixel dans la silhouette, **Then** il apparaît chez tous les spectateurs en moins de 5 secondes.
2. **Given** un membre qui vient de poser, **When** il pose de nouveau avant 60 s, **Then** c'est refusé et l'écran affiche le temps restant.
3. **Given** un point hors de la silhouette, **When** un membre tente d'y poser, **Then** c'est refusé.
4. **Given** un compte créé après l'ouverture, **When** il tente de poser, **Then** c'est refusé : il peut regarder.
5. **Given** une zone dégradée (insulte, symbole haineux), **When** l'administration l'efface, **Then** les pixels redeviennent vides chez tous.
6. **Given** la fin des 72 heures, **When** on ouvre la fresque, **Then** elle est figée, consultable, et plus aucune pose n'est acceptée.

### Edge Cases

- **Journée sans épreuve sur le pays** dans un module : ce module n'est pas proposé sur la page de la journée.
- **Fuseau** : une journée court de minuit à minuit, heure de Greenwich (heure d'Abidjan et de Dakar), pour tous.
- **Journée annulée** : la carte disparaît, aucun doublement.
- **Mémoire des familles, photo d'une personne vivante** : le règlement rappelle d'avoir son accord ; la modération peut refuser.
- **Fresque, même pixel posé par deux membres au même instant** : le dernier arrivé l'emporte ; les deux poses sont journalisées.
- **Fresque, spectateur hors ligne quelques minutes** : il rattrape les poses manquées ; au-delà de 5 000 poses de retard, il recharge l'image entière.

## Requirements *(mandatory)*

### Functional Requirements

**Journée d'un pays**

- **FR-001** : L'administration programme une journée : pays, date, titre, accroche, multiplicateur (2 par défaut, de 2 à 3), concours éclair facultatif. États : brouillon, publiée, annulée. Une seule journée publiée par date.
- **FR-002** : Le jour J (minuit à minuit UTC), toute bonne réponse à une épreuve rattachée au pays rapporte le score multiplié, en partie libre, en défi et dans « Vrai ou fake ? ». Le doublement passe par le point unique de crédit du score.
- **FR-003** : La page de la journée liste les modules qui ont des épreuves servables sur ce pays, avec un bouton « Jouer » qui lance une partie filtrée sur le pays.
- **FR-004** : Une carte `journee_pays` passe dans le fil la veille (annonce) et le jour même. La page Activités l'affiche dans « En ce moment » et dans son rail.
- **FR-005** : Une partie jouée sur le pays pendant la journée compte une fois par journée pour la distinction « Explorateur du continent » (seuil 3), à 0 point (H2).

**Mémoire des familles**

- **FR-006** : Un concours peut appartenir à la collection « Mémoire des familles » et exiger un récit (40 à 2 000 caractères) ; l'année de la photo est facultative (1850 à l'année en cours).
- **FR-007** : Le récit et l'année s'affichent en modération, au vote (sans auteur), dans la galerie et dans les résultats.
- **FR-008** : Une page publique « Mémoire des familles » présente toutes les éditions terminées : lauréats du jury et du public, puis les participations publiées. Elle reste consultable sans limite de temps.

**Défis vidéo** : FR-001 à FR-023 de la spec 015.

**Fresque d'Afrique**

- **FR-009** : L'administration programme une fresque : titre, début, durée (24 à 168 h, 72 par défaut), délai entre deux poses (10 à 600 s, 60 par défaut), dimensions, silhouette. La silhouette est rasterisée depuis la carte d'Afrique de la plateforme.
- **FR-010** : Un membre actif, dont le compte existait à l'ouverture, pose un pixel à la fois dans la silhouette, avec une des 16 couleurs, au plus une fois par délai. Le serveur vérifie le délai, la silhouette et la fenêtre d'ouverture.
- **FR-011** : L'image complète se charge en une requête (un octet par pixel) ; ensuite, seules les poses nouvelles sont relues, toutes les 3 secondes.
- **FR-012** : L'administration efface une zone rectangulaire ; l'effacement est journalisé et audité.
- **FR-013** : À la fin, la fresque est figée et consultable. Chaque participant reçoit « Bâtisseur de la fresque » (0 point) dès sa première pose.
- **FR-014** : Une carte `fresque` passe dans le fil pendant l'ouverture, avec une vignette de l'état courant.

### Key Entities

- **Journée d'un pays** : pays, date, titre, accroche, multiplicateur, concours éclair, état.
- **Concours** (existant) : gagne `collection` et `recit_requis`, et le format `video`.
- **Participation** (existante) : gagne `recit`, `annee`, et pour une vidéo `duree_ms`, `vignette_url`, `poids_octets`.
- **Fresque** : titre, début, durée, délai, dimensions, silhouette, état.
- **Pixel** et **pose** : l'état courant d'une case, et le journal de chaque pose.

## Success Criteria *(mandatory)*

- **SC-001** : Le jour d'une journée, 100 % des bonnes réponses sur le pays sont multipliées, et 0 % des autres.
- **SC-002** : Un membre dépose une photo ancienne avec récit en moins de 3 minutes.
- **SC-003** : Les critères SC-001 à SC-008 de la spec 015.
- **SC-004** : Une pose de pixel apparaît chez les autres spectateurs en moins de 5 secondes ; une relecture pèse moins de 2 Ko en régime courant.
- **SC-005** : L'image complète d'une fresque de 200 × 200 pèse moins de 60 Ko compressée.
- **SC-006** : Aucun point d'engagement n'est crédité par ces événements (H2).

## Assumptions

- Les épreuves portent déjà un pays (`jeu.epreuve.pays_id`) : la journée n'invente pas de nouveau rattachement.
- Le concours éclair d'une journée est un concours ordinaire, programmé à part et simplement lié à la journée.
- Le prix du public est le classement du vote ; le prix du jury est le podium du jury (014).
- ffmpeg est disponible sur le serveur (image Docker du backend).

## Dépendances

- Features 013 (épreuves, score, parties par pays), 014 (concours), 016 (fil), 017 (tournoi, page Activités), 015 (spec des défis vidéo).
