# Tasks: Les événements

`B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`. Recette : `quickstart.md`.

## Phase 1 : Socle

- [x] T001 Migration `B/doc/bd/schemas/43_jeu_evenements.sql` (journée, colonnes de concours et de participation, format vidéo, fresque, règles et badges), avec `\ir` dans `schema.sql`.

## Phase 2 : A, Journée d'un pays (US1, P1)

- [x] T002 `B/src/services/jeu_journee.rs` : journée du jour, multiplicateur, modules jouables, carte du fil, distinction.
- [x] T003 Brancher le multiplicateur dans `crediter` (`B/src/services/jeu.rs`) et passer l'épreuve depuis la partie et le Vrai ou fake.
- [x] T004 Handlers public et admin, routes, carte `journee_pays` du fil.
- [x] T005 Front : `F/composables/useJournees.ts`, `F/pages/activites/journees/[id].vue`, `F/components/jeu/fil/CarteJourneeFil.vue`, fil, « En ce moment » et rail.
- [x] T006 [P] Back-office des journées.

## Phase 3 : B, Mémoire des familles (US2, P1)

- [x] T007 Backend : `collection`, `recit_requis`, `recit`, `annee` dans le dépôt, la modération, la confrontation, la galerie, les résultats ; endpoint de la galerie permanente.
- [x] T008 Front : champs du dépôt, affichage du récit (confrontation, galerie, résultats, modération), page `F/pages/activites/memoire-des-familles.vue`, formulaire admin du concours.

## Phase 4 : C, défis vidéo (US3, P2)

- [x] T009 ffmpeg dans `B/Dockerfile` ; `B/src/services/video.rs` (durée, remux sans métadonnées, vignette).
- [x] T010 Dépôt et remplacement vidéo, délai minimal de visionnage, déclaration « ne se lit pas ».
- [x] T011 Front : dépôt vidéo avec choix de l'aperçu, confrontation vidéo (lecture exclusive, choix après lancement), galerie et résultats, modération, format au formulaire admin.

## Phase 5 : D, Fresque d'Afrique (US4, P2)

- [x] T012 `B/src/services/jeu_fresque.rs` et handlers : image complète, rattrapage, pose, effacement, fin et distinction, carte du fil.
- [x] T013 Front : `F/pages/activites/fresques/[id].vue` (canevas, zoom, palette, délai), carte du fil.
- [x] T014 [P] Back-office des fresques, avec rasterisation de la silhouette.

## Phase 6 : Finitions

- [x] T015 Recette, CLAUDE.md.
