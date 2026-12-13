# Feature Specification: « Pose le pays » et « Le Tour d'Afrique »

**Feature Branch**: `020-pose-le-pays-tour-afrique`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Rendre le jeu plus ludique, façon ludo-éducatif junior. (1) « Pose le pays » : désigner des pays sur la carte d'Afrique, retour visuel immédiat, épreuves dérivées des fiches pays (nom, capitale, drapeau). (2) Mode aventure « Le Tour d'Afrique » : la carte sert de plateau, une étape de 5 épreuves par pays, 1 à 3 étoiles, déblocage progressif, progression persistée, mascotte griot, animations, sons, écran de fin. Score de jeu seulement, aucun point d'engagement. Mécaniques inspirées de Seterra et des parcours junior, sans reprise de nom ni de look."

## Contexte

Le porteur du projet trouve les interfaces de jeu « assez basiques » : quelle que soit l'épreuve, le joueur lit, choisit, valide, recommence. Les Lots 1 à 4 ont enrichi **ce qu'on joue** (types de réponse, concours, ligues, direct, événements) ; cette feature enrichit **la façon dont on le vit**.

**Ce qui existe déjà** (feature 014) : le type de réponse « carte ». Une épreuve demande de désigner un pays, et le joueur clique sur la carte d'Afrique ou choisit dans une liste. Trois dérivations le produisent : le pays d'une capitale, d'un site, d'un peuple. Cette feature **ne recrée pas ce type**. Elle s'appuie dessus de trois façons :

| Apport | S'inspire de | Ce qui change pour le joueur |
|---|---|---|
| **Pose le pays** : un jeu dédié, rapide, enchaîné sur la carte | Quiz de cartes (Seterra) | Un geste unique et répété, le chrono, la carte qui s'allume pays par pays |
| **Le Tour d'Afrique** : un parcours de pays à débloquer | Parcours ludo-éducatifs junior (années 2000) | Une progression visible, des étoiles, l'envie de « finir la carte » |
| **Un habillage ludique commun** : mascotte, animations, sons, écran de fin | Les mêmes | Chaque réponse fait quelque chose, chaque fin se célèbre |

### Décisions prises par le porteur du projet (2026-12-03)

- **Point de départ du Tour** : le pays d'origine du membre. À défaut, son pays de résidence. À défaut, un pays de départ fixe défini dans le paramétrage du jeu.
- **Mascotte** : un griot simple, bâti sur des ressources libres, pour ne pas bloquer la livraison. L'emplacement et les réactions sont prévus pour qu'une illustration définitive le remplace plus tard sans toucher au reste.

### Décisions héritées

- **H2** (2026-10-04) : le jeu ne crédite **aucun point d'engagement**. Seuls le score de jeu et la réputation bougent, et tout gain passe par le crédit à clé d'idempotence.
- **Aucune tâche de fond** : progression, étoiles et déblocages se calculent à la réponse ou à la lecture.
- **La bonne réponse ne part jamais avant la réponse** : l'horloge et la correction restent tenues par le serveur.
- **Accessibilité de la carte** (014, FR-010) : tout pays reste désignable par une liste, sans désavantage de temps.
- **Inspiration de mécaniques seulement** : aucun nom, personnage, visuel ni son repris d'un jeu existant.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Jouer à « Pose le pays » (Priority: P1)

Depuis la page Activités, un membre lance « Pose le pays ». Il choisit une zone (toute l'Afrique ou l'une des cinq régions) et un indice : **le nom** du pays, **sa capitale** ou **son drapeau**. La carte de la zone s'affiche en grand, et une consigne apparaît : « Où est le Burkina Faso ? ».

Il clique. Si c'est juste, le pays **s'allume en vert** et la question suivante arrive aussitôt. Sinon, le pays cliqué **clignote en rouge**, le bon pays s'allume, et la partie continue. Une série compte 10 questions. Un chrono tourne et un compteur de bonnes réponses d'affilée s'affiche. À la fin, la carte montre tous les pays joués, colorés selon le résultat, avec le score, le temps et le meilleur résultat personnel sur cette combinaison zone × indice.

**Why this priority** : c'est le changement le plus visible pour le moindre effort. Le type de réponse, la carte et la correction existent déjà. On ajoute le rythme, le retour immédiat et le récapitulatif.

**Independent Test** : lancer une série « Afrique de l'Ouest × drapeau », répondre juste puis faux, vérifier les couleurs, le chrono, le compteur d'affilée, le score crédité au journal des gains et le meilleur résultat personnel.

**Acceptance Scenarios**:

1. **Given** une série lancée sur une région, **When** la carte s'affiche, **Then** seuls les pays de cette région sont jouables, les autres sont visibles mais grisés.
2. **Given** une question affichée, **When** le membre désigne le bon pays, **Then** le pays passe au vert en moins d'une demi-seconde et la question suivante s'enchaîne.
3. **Given** une question affichée, **When** le membre désigne un mauvais pays, **Then** son choix s'affiche en rouge, le bon pays s'allume en vert, et la série continue.
4. **Given** l'indice « drapeau », **When** la question s'affiche, **Then** elle montre le drapeau du pays, sans son nom.
5. **Given** un micro-État (Cap-Vert, Seychelles, Comores…), **When** il est demandé, **Then** il est désignable par une zone agrandie ou par la liste, sans pénalité de temps.
6. **Given** une série terminée, **When** le récapitulatif s'affiche, **Then** il montre le score, le temps, la plus longue série juste, et signale un nouveau record personnel s'il y en a un.
7. **Given** une série terminée, **When** on consulte le journal des gains, **Then** le gain y figure une seule fois, sans aucun point d'engagement.

---

### User Story 2 - Faire « Le Tour d'Afrique » (Priority: P1)

Un membre ouvre « Le Tour d'Afrique ». La carte du continent est un **plateau** : quelques pays sont ouverts, les autres sont voilés avec un cadenas. Chaque pays ouvert est une **étape** de 5 épreuves sur ce pays, tous types mélangés (choix, carte, ordre, paires). Ce sont les épreuves déjà jouables de la plateforme.

À la fin d'une étape, il obtient **1, 2 ou 3 étoiles** selon ses bonnes réponses. Une étape réussie (au moins 1 étoile) **ouvre les pays voisins**. Il peut rejouer une étape pour améliorer ses étoiles : seule la meilleure est gardée. Sa progression est conservée d'une visite à l'autre et d'un appareil à l'autre. Un compteur montre « 12 pays visités sur 55 · 27 étoiles ».

**Why this priority** : c'est l'apport qui donne envie de revenir. La partie ponctuelle devient un parcours qu'on veut terminer.

**Independent Test** : avec un compte neuf, ouvrir le Tour, jouer une étape, vérifier les étoiles et l'ouverture des voisins, se reconnecter ailleurs et retrouver la progression, rejouer l'étape et vérifier que seule la meilleure note reste.

**Acceptance Scenarios**:

1. **Given** un membre qui n'a jamais joué au Tour, **When** il l'ouvre, **Then** son point de départ est ouvert (voir FR-012), et les autres pays sont voilés.
2. **Given** une étape ouverte, **When** il la lance, **Then** il reçoit 5 épreuves rattachées à ce pays, d'au moins deux types différents quand le vivier le permet.
3. **Given** une étape terminée avec 5/5, **When** le bilan s'affiche, **Then** il obtient 3 étoiles. 4/5 donne 2 étoiles, 3/5 donne 1 étoile, et en dessous de 3/5 l'étape n'est pas réussie.
4. **Given** une première étape réussie, **When** il revient sur le plateau, **Then** les pays voisins sont ouverts, avec une animation d'ouverture.
5. **Given** une étape déjà notée 2 étoiles, **When** il la rejoue et obtient 1 étoile, **Then** elle garde 2 étoiles.
6. **Given** une étape rejouée, **When** il répond juste, **Then** il gagne le score de jeu seulement sur les épreuves qu'il n'avait jamais jouées, et une étoile déjà obtenue ne rapporte pas de prime une seconde fois.
7. **Given** un pays qui a moins de 5 épreuves jouables, **When** le plateau s'affiche, **Then** ce pays est marqué « bientôt », ne bloque pas le parcours, et ses voisins restent atteignables par un autre chemin.

---

### User Story 3 - Être accompagné et récompensé (Priority: P2)

Tout au long de « Pose le pays » et du Tour, une **mascotte**, un griot, accompagne le joueur. Elle accueille, encourage après une erreur, félicite une série juste et raconte en une phrase ce qu'on vient d'apprendre sur le pays. Chaque réponse produit un **retour sensible** : animation, son court, légère secousse en cas d'erreur. Chaque fin de série ou d'étape a son **écran de célébration** : étoiles qui tombent une à une, score qui défile, bouton « Rejouer » et bouton « Étape suivante ».

Le joueur peut couper le son, et ce choix est gardé. S'il a demandé à son appareil de réduire les animations, les animations sont remplacées par de simples transitions.

**Why this priority** : c'est ce qui transforme l'impression « basique » en impression « jeu ». Mais US1 et US2 fonctionnent sans, d'où P2.

**Independent Test** : jouer une série avec le son, puis le couper, recharger et vérifier qu'il reste coupé ; activer « réduire les animations » sur l'appareil et vérifier l'absence d'animation ; vérifier que la mascotte réagit à une bonne réponse, à une erreur et à la fin.

**Acceptance Scenarios**:

1. **Given** une bonne réponse, **When** elle est corrigée, **Then** un son court et une animation la saluent, et la mascotte réagit.
2. **Given** le son coupé, **When** le joueur revient le lendemain, **Then** le son est toujours coupé.
3. **Given** un appareil réglé pour réduire les animations, **When** le joueur joue, **Then** aucune animation de mouvement n'est jouée et toute l'information reste lisible.
4. **Given** une étape terminée, **When** l'écran de fin s'affiche, **Then** les étoiles obtenues s'affichent une à une, avec « Rejouer » et, si un nouveau pays s'est ouvert, « Étape suivante ».
5. **Given** une erreur, **When** la correction s'affiche, **Then** la mascotte encourage sans jamais moquer.

---

### User Story 4 - Préparer les épreuves de pays (Priority: P2)

Un administrateur lance la dérivation. En plus des épreuves « carte » existantes (capitale, site, peuple), la plateforme lui en propose deux nouvelles par pays : **« Où est ce pays ? »** (par son nom) et **« À quel pays est ce drapeau ? »**. Il les passe en revue comme les autres. Un tableau de couverture lui montre, pays par pays, combien d'épreuves jouables chacun a pour le Tour, et lesquels sont « bientôt ».

**Why this priority** : sans vivier suffisant par pays, le Tour a des trous. Ce tableau dit où saisir ou dériver en priorité.

**Independent Test** : lancer la dérivation, vérifier qu'une épreuve par nom et une par drapeau sont proposées pour chaque pays d'Afrique, en valider quelques-unes, et vérifier que le tableau de couverture se met à jour.

**Acceptance Scenarios**:

1. **Given** la dérivation lancée, **When** elle se termine, **Then** elle propose au plus une épreuve « nom » et une épreuve « drapeau » par pays d'Afrique, sans doublon avec une épreuve déjà proposée.
2. **Given** le tableau de couverture, **When** l'administrateur l'ouvre, **Then** il voit pour chaque pays le nombre d'épreuves jouables, par type, et le statut « prêt » (au moins 5) ou « bientôt ».

### Edge Cases

- **Pays sans voisin terrestre** (îles : Madagascar, Maurice, Cap-Vert, Comores, Seychelles, São Tomé-et-Principe) : chacun est rattaché à un ou deux pays côtiers proches, qui l'ouvrent comme un voisin.
- **Pays « bientôt » sur le seul chemin** : il ne bloque jamais. Ses voisins s'ouvrent aussi à partir des voisins du pays « bientôt » (on le traverse).
- **Pays d'origine inconnu ou hors Afrique** : le départ est un pays fixe (voir FR-012).
- **Série abandonnée** (fermeture de l'onglet) : les réponses déjà données restent créditées, aucune étoile n'est attribuée, et l'étape se rejoue depuis le début.
- **Réponse arrivée après la fin du temps** : la règle existante du serveur s'applique, avec la même tolérance que pour les autres parties.
- **Épreuve retirée en cours d'étape** : elle est neutralisée. L'étape se note alors sur les épreuves restantes, avec les mêmes proportions.
- **Même pays demandé deux fois dans une série** « Pose le pays » : impossible tant que la zone en contient au moins 10. Dans une région plus petite, la série est plus courte.
- **Journée d'un pays** (019) : une bonne réponse sur le pays du jour, dans le Tour ou dans « Pose le pays », bénéficie du multiplicateur du jour, comme partout ailleurs.
- **Écran étroit** : sur téléphone, la carte d'une région est agrandie pour que chaque pays continental reste visable au doigt. Sinon, la liste prend le relais.

## Requirements *(mandatory)*

### Functional Requirements

**Pose le pays**

- **FR-001** : Un membre DOIT pouvoir lancer une série « Pose le pays » en choisissant une zone (toute l'Afrique ou l'une des cinq régions) et un indice (nom, capitale, drapeau).
- **FR-002** : Une série compte 10 questions, ou le nombre de pays de la zone s'il est inférieur. Elle ne demande jamais deux fois le même pays.
- **FR-003** : Chaque question DOIT être une épreuve « carte » jouable du vivier, tirée par les règles de tirage existantes. Aucune question n'est fabriquée hors du vivier revu.
- **FR-004** : Après chaque réponse, la plateforme DOIT montrer en vert le pays attendu et, s'il diffère, en rouge le pays désigné, puis enchaîner sans action supplémentaire.
- **FR-005** : La série affiche un chrono, le nombre de bonnes réponses et la série juste en cours. Le récapitulatif montre la carte de tous les pays joués colorés par résultat, le score, le temps et le meilleur résultat personnel de la combinaison zone × indice.
- **FR-006** : Le meilleur résultat personnel est conservé par membre et par combinaison zone × indice : meilleur score, puis meilleur temps en cas d'égalité.

**Le Tour d'Afrique**

- **FR-007** : Le plateau représente les 55 pays d'Afrique de la carte du jeu. Chacun est dans l'un de ces états : voilé, ouvert, réussi (1 à 3 étoiles), « bientôt ».
- **FR-008** : Une étape tire 5 épreuves jouables rattachées au pays, de types variés quand le vivier le permet, jamais deux fois la même dans une étape.
- **FR-009** : Les étoiles d'une étape valent 3 pour 5/5, 2 pour 4/5, 1 pour 3/5 et 0 en dessous. Seule la meilleure note obtenue est conservée.
- **FR-010** : Réussir une étape (au moins 1 étoile) ouvre tous ses voisins. Les voisins sont les pays limitrophes, plus des rattachements définis pour les îles.
- **FR-011** : Un pays « bientôt » (moins de 5 épreuves jouables) ne bloque jamais : quand un de ses voisins est réussi, ses propres voisins s'ouvrent aussi.
- **FR-012** : Le point de départ d'un nouveau joueur est son pays d'origine. À défaut, c'est son pays de résidence, et à défaut un pays de départ fixe défini dans le paramétrage du jeu. Le point de départ est fixé à la première ouverture du Tour et ne change plus, même si le membre change de pays d'origine. Si ce pays est « bientôt », ses voisins sont ouverts d'emblée.
- **FR-013** : La progression (états, étoiles, compteurs) est conservée par membre et identique sur tous ses appareils.
- **FR-014** : Chaque bonne réponse à une épreuve que le membre n'avait encore jamais jouée, quel que soit le mode, crédite le score de jeu habituel. Rejouer ne rapporte plus rien sur cette épreuve. La même règle vaut pour « Pose le pays ». Une prime de score est créditée la première fois seulement qu'une étoile est obtenue sur une étape, avec une clé d'idempotence par membre, pays et étoile.
- **FR-015** : Atteindre des paliers de pays réussis (par exemple 10, 27 et 55) attribue une distinction visible dans le profil de jeu, à 0 point d'engagement.

**Habillage ludique**

- **FR-016** : Une mascotte griot accompagne « Pose le pays » et le Tour. Elle a au moins ces réactions : accueil, bonne réponse, erreur, série juste (3 d'affilée et plus), fin. Elle peut aussi dire une phrase d'apprentissage sur le pays. Le premier visuel est un griot simple, bâti sur des ressources libres. Chaque réaction est une illustration distincte et remplaçable, pour qu'une illustration définitive prenne sa place sans changer le comportement.
- **FR-017** : Chaque bonne réponse, erreur et fin de série ou d'étape produit un retour sonore court et une animation. L'erreur ne coupe jamais la lecture de la correction.
- **FR-018** : Le joueur peut couper et rétablir le son à tout moment. Ce choix est mémorisé.
- **FR-019** : Quand l'appareil demande la réduction des animations, aucune animation de mouvement n'est jouée. L'information reste entièrement transmise.
- **FR-020** : Tous les visuels et sons ajoutés sont créés pour la plateforme ou sous licence libre compatible (CC0 de préférence). Leur licence et leur source sont tracées.
- **FR-021** : Aucun nom, personnage, visuel, son ni mise en page n'est repris d'un jeu existant.

**Administration**

- **FR-022** : La dérivation propose, pour chaque pays d'Afrique, une épreuve « carte » par le nom et une par le drapeau, soumises à la revue comme les autres.
- **FR-023** : Un tableau de couverture montre, par pays, le nombre d'épreuves jouables par type et le statut « prêt » ou « bientôt ».
- **FR-024** : Les mutations administratives (revue d'épreuves) restent journalisées comme aujourd'hui.

### Key Entities

- **Série « Pose le pays »** : une partie avec une zone et un indice, ses 10 questions, son score et son temps. Elle se rattache aux parties existantes.
- **Record « Pose le pays »** : pour un membre et une combinaison zone × indice, le meilleur score et le meilleur temps.
- **Voisinage** : pour chaque pays d'Afrique, la liste des pays qu'il ouvre (frontières terrestres et rattachements des îles). C'est une donnée de référence, revue une fois.
- **Étape du Tour** : pour un membre et un pays, l'état, la meilleure note en étoiles, la date de la première réussite. C'est l'unique source de la progression.
- **Partie d'étape** : une partie de 5 épreuves rattachée à une étape. Sa note met à jour l'étape si elle la dépasse.
- **Ressource ludique** : un visuel ou un son de l'habillage, avec sa source et sa licence.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** : Une série « Pose le pays » de 10 questions se joue en moins de 2 minutes par un joueur moyen. Le retour sur chaque réponse apparaît en moins d'une demi-seconde.
- **SC-002** : Dans le mois suivant la mise en ligne, au moins 30 % des membres qui jouent lancent au moins une fois « Pose le pays » ou le Tour.
- **SC-003** : Parmi les membres qui réussissent une première étape du Tour, au moins 40 % en réussissent une deuxième dans la semaine.
- **SC-004** : Au moins 45 des 55 pays sont « prêts » (5 épreuves jouables ou plus) à la mise en ligne.
- **SC-005** : Un joueur au clavier ou au lecteur d'écran termine une série « Pose le pays » sans désavantage de temps mesurable par rapport à un joueur à la souris.
- **SC-006** : Aucune série ni étape ne crédite de point d'engagement, et aucune prime d'étoile n'est créditée deux fois (vérifiable dans le journal des gains).
- **SC-007** : Sur téléphone, chaque pays continental d'une région se désigne au doigt du premier coup dans au moins 9 cas sur 10.

## Assumptions

- **Le type de réponse « carte » de la 014 est réutilisé tel quel** : correction serveur, liste accessible, clé opaque. « Pose le pays » ne crée pas de nouveau type de réponse, seulement un enchaînement et un habillage.
- **Les cinq régions** sont celles déjà définies côté Afripulse.
- **55 pays** : ceux de la carte d'Afrique déjà utilisée par le jeu et Afripulse, la même liste que le référentiel des territoires.
- **Les drapeaux** viennent du service déjà utilisé par le projet. La table des voisinages est saisie une fois depuis une source géographique de référence du domaine public, puis revue.
- **Les sons** sont des ressources CC0, courtes et légères (moins de 30 Ko chacune), chargées à la première interaction pour respecter la faible bande passante.
- **Le score de jeu par bonne réponse** et le temps majoré par type suivent les règles existantes. Seules la prime d'étoile et les distinctions sont nouvelles, à 0 point d'engagement.
- **Hors périmètre** : mode multijoueur du Tour, Tour hors d'Afrique, classement spécifique au Tour (le Championship existant s'applique), autres mini-jeux (silhouette, chaud-froid, puzzle), qui pourront suivre sur le même habillage.
- **Visiteurs non connectés** : comme pour toutes les parties, jouer demande un compte. Un visiteur voit la page et la carte, avec une invitation à se connecter.
