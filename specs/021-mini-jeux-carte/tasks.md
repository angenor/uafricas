# Tasks: Mini-jeux de carte

`B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`.

## Phase 1 : Socle

- [x] T001 Migration `B/doc/bd/schemas/45_jeu_mini_jeux.sql` : cadre `mystere`, indice `silhouette` (partie et record), `jeu.essai_mystere`, `jeu.puzzle_partie`, `jeu.record_puzzle`, origine de gain `puzzle`, coordonnées des capitales des 55 pays. Ajouter `\ir` dans `schema.sql`.
- [x] T002 Recopier les contours des 55 pays dans `B/src/constants/contours_afrique.json`, et ajouter le crédit CC BY 4.0.

## Phase 2 : A, Silhouette (US1)

- [x] T003 `B/src/services/silhouette.rs` : analyse des tracés, remplissage pair-impair suréchantillonné, PNG 256 × 256.
- [x] T004 Forme `silhouette` dans `B/src/services/jeu_derivation.rs`, avec l'image générée à la dérivation.
- [x] T005 Indice `silhouette` dans `B/src/services/jeu_pose.rs` et dans le filtre de zone.
- [x] T006 `F/pages/activites/pose-le-pays.vue` : image et quatre propositions, carte allumée à la correction.

## Phase 3 : B, Pays mystère (US2)

- [x] T007 Forme `mystere` (indices dans `valeurs`).
- [x] T008 `B/src/services/jeu_mystere.rs` : distance, direction, essai ; délai de 120 s et score dégressif dans `services/jeu.rs` ; `/repondre` refusé pour ce cadre.
- [x] T009 Routes `POST /api/jeu/mystere/parties`, `POST /api/jeu/parties/{id}/essai`.
- [x] T010 `F/composables/usePaysMystere.ts`, `F/pages/activites/pays-mystere.vue`.

## Phase 4 : C, Puzzle (US3)

- [x] T011 Routes `GET /api/jeu/puzzle/records`, `POST /api/jeu/puzzle/parties`, `POST /api/jeu/puzzle/parties/{id}/terminer` : temps serveur, garde des 1 s par pièce, record, prime unique.
- [x] T012 `F/composables/usePuzzle.ts`, `F/pages/activites/puzzle.vue`.

## Phase 5 : Finitions

- [x] T013 Tuiles sur `F/pages/activites/index.vue`.
- [x] T014 Recette, mise à jour de CLAUDE.md, commit.

## Écarts et constats

- **Relecture de l'autre session**, intégrée avant le code :
  - les épreuves mystère sont exclues de tous les autres tirages ;
  - l'analyseur des contours gère les exposants et le `m` qui suit un `z` ;
  - l'expiration passe par `/repondre` avec une réponse vide ;
  - les mauvaises réponses de la Silhouette sont tirées dans la même région.
- **Cadrage des silhouettes** : sur les sous-tracés d'au moins 2 % de la plus grande aire. Sinon les îles du Prince-Édouard écrasaient l'Afrique du Sud.
- **Indice « région » du Pays mystère** : donné seulement sur toute l'Afrique, puisque dans une région il n'apprend rien.
- **Mise en page** : carte en pleine largeur, griot et liste en dessous, sur « Pose le pays », Pays mystère et Puzzle. Côte à côte, la colonne centrale du gabarit réduisait la carte à environ 130 px.
- **`NOMS_PAYS_FR`** porte désormais les accents. Il n'est comparé qu'après normalisation.
- **Non traité, préexistant (014, 020)** : l'URL d'un drapeau (`flagcdn.com/<iso>.svg`) donne le code du pays avant la réponse. Voir le rapport de livraison.
- **Non vérifié** : le cas `suspecte` du puzzle à l'écran, les sons audibles, le contrôle de types.
