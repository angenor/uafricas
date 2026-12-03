# Tasks: Le direct — Match en direct et Grand Quiz

`B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`. Recette : `quickstart.md`.

## Phase 1 : Socle

- [ ] T001 Migration `B/doc/bd/schemas/42_jeu_direct.sql`, avec `\ir` dans `schema.sql`. Contenu :
  - les tables du data-model ;
  - le CHECK de `jeu.gain` élargi à `quiz` ;
  - la règle et le badge « Champion du Grand Quiz ».
- [ ] T002 Créer `B/src/models/jeu_direct.rs` : rows, états, requêtes.

## Phase 2 : US1 et US4, match sans vidéo (P1)

- [ ] T003 Créer `B/src/services/jeu_direct.rs` : partie match (phase, clôture sous verrou, voter, état, liste).
- [ ] T004 Créer `B/src/handlers/jeu_direct.rs` (match) et déclarer les routes.
- [ ] T005 Ajouter la carte `direct` au fil (`B/src/services/jeu_fil.rs`, `B/src/models/jeu_bataille.rs`).
- [ ] T006 [P] Créer `F/composables/useDirect.ts` (match et quiz).
- [ ] T007 Front, match : créer `F/components/jeu/BarreScoreDirect.vue` et `F/pages/activites/directs/[id].vue`, avec interrogation toutes les 3 s, arrêtée à la fin.
- [ ] T008 Front, fil : créer `F/components/jeu/fil/CarteDirectFil.vue` et brancher le fil et « En ce moment ».

## Phase 3 : US2, Grand Quiz (P1)

- [ ] T009 Ajouter le quiz dans `B/src/services/jeu_direct.rs` : tirage, calendrier, éliminations paresseuses, inscription, réponse, état, crédit et distinction.
- [ ] T010 Ajouter les handlers et routes du quiz, et la carte `grand_quiz` du fil.
- [ ] T011 Créer `F/components/jeu/QuestionQuiz.vue` et `F/pages/activites/quiz/[id].vue`, avec interrogation toutes les secondes et chrono recalé sur le serveur.

## Phase 4 : US5, administration (P1)

- [ ] T012 Créer `B/src/handlers/admin/jeu_direct.rs` : programmation, publication, annulation (match et quiz), et déclarer les routes.
- [ ] T013 [P] Front d'administration : `F/composables/useAdminDirect.ts`, `F/pages/admin/activites/{directs,quiz}/…` et les entrées de navigation.

## Phase 5 : US3, vidéo (P2)

- [ ] T014 Ajouter le jeton LiveKit scopé (`GET /directs/{id}/jeton`), la coupure de micro et l'exclusion d'un créateur par l'administration.
- [ ] T015 Créer `F/components/jeu/VideoDirect.vue` (deux tuiles et bascule « score seul ») et l'intégrer à la page du match.

## Phase 6 : Finitions

- [ ] T016 Brancher les activités du direct sur la série de jours joués (`noter_activite`), dérouler la recette et mettre à jour CLAUDE.md.
