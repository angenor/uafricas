# Tasks: Ligues, tournois et Bataille des alliances

**Input** : `specs/017-ligues-tournois-alliances/` (plan, spec, research, data-model, contracts/api.md, quickstart)

**Tests** : aucun outillage automatisé ; chaque phase se termine par sa recette de `quickstart.md`.

**Chemins** : `B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`.

## Phase 1 : Setup

- [X] T001 Créer la migration `B/doc/bd/schemas/41_jeu_ligues_tournois_alliances.sql`, idempotente. Elle contient :
  - les divisions semées ;
  - `jeu.ligue` et `jeu.membre_ligue` ;
  - les colonnes de série sur `jeu.joueur` et la fonction `jeu.noter_activite` ;
  - les colonnes du mode tournoi sur `jeu.concours` ;
  - `jeu.match_tournoi` et `jeu.voix_match` ;
  - les 7 tables des alliances ;
  - les 2 règles d'engagement à 0 point et les 2 badges.
- [X] T002 Ajouter `\ir` de la migration 41 dans `B/doc/bd/schema.sql`. L'appliquer deux fois en local.

## Phase 2 : Fondations

- [X] T003 [P] Créer `B/src/models/jeu_ligue.rs` : rows, DTO du tableau du joueur, ligue, titres.
- [X] T004 [P] Créer `B/src/models/jeu_alliance.rs` : rows et DTO des alliances, joutes, manches, répliques, requêtes.
- [X] T005 Ajouter `noter_activite(pool, uid)` dans `B/src/services/jeu.rs` : non bloquant, journalise les erreurs. L'appeler en fin de partie (`apres_fin_de_partie`), après un vote de bataille (`jeu_bataille::voter`), après un vote de confrontation (`jeu_concours::voter`) et après une réponse Vrai ou fake (`jeu_fil::repondre_vrai_ou_fake`).

## Phase 3 : US1, US2, US3 (ligues, séries, titres)

**Test** : quickstart §1 à §3.

- [X] T006 [US1] Créer `B/src/services/jeu_ligue.rs` avec :
  - `semaine_de(date)` ;
  - `placer(conn, uid)` : division selon R2, ligue de moins de 30 membres sous `FOR UPDATE SKIP LOCKED` ou nouvelle ligue, résultat de la semaine précédente figé ;
  - `classement_ligue(pool, ligue_id)` : score et égalité selon R3 ;
  - `zone(rang, n, score, division)` ;
  - `tableau_joueur(pool, uid)` ;
  - `titres_module(pool, code)` et `titres_membre(pool, uid)` (R5) ;
  - l'attribution du badge Kilimandjaro au placement en division 5.
- [X] T007 [US1] Appeler `jeu_ligue::placer` dans `crediter` (`B/src/services/jeu.rs`), après l'insertion d'un gain, dans la même transaction.
- [X] T008 [US1] Créer `B/src/handlers/jeu_ligue.rs` (`GET /jeu/moi/tableau`, `/jeu/ligues/{id}`, `/jeu/modules/{code}/titres`, `/jeu/titres/{uid}`) et déclarer les routes dans `B/src/routes.rs`.
- [X] T009 [P] [US1] Créer `F/composables/useLigue.ts` (tableau, ligue, titres) et ses types.
- [X] T010 [P] [US1] Créer `F/components/jeu/LigueResume.vue` (division, rang, zone, temps restant) et `F/components/jeu/SerieResume.vue` (jours, gels, meilleure série).
- [X] T011 [US1] Créer `F/pages/activites/ligue.vue` : la ligue complète, avec les zones et la ligne du lecteur.
- [X] T012 [US3] Afficher Champion et Légende locale dans `F/pages/activites/[module].vue`.

## Phase 4 : US4, US5 (tournois)

**Test** : quickstart §4.

- [ ] T013 [US4] Dans `B/src/models/jeu_concours.rs` : colonnes du mode, `Phase::Tableau`, et `phase()` sensible au mode et à `qualification` / `tableau_fin_at`.
- [ ] T014 [US4] Créer `B/src/services/jeu_tournoi.rs` avec :
  - `constituer` (qualification ou tirage, têtes de série, exemptions) ;
  - `resoudre_tableau`, sous `FOR UPDATE` du concours : trancher les matchs échus et ouvrir le tour suivant, ou fixer `tableau_fin_at` ;
  - `voter` (anti-auteur, voix comptée, idempotent) ;
  - `tableau_public` ;
  - `lignes_resultats`.
- [ ] T015 [US4] Dans `B/src/services/jeu_concours.rs` : `resoudre_concours` appelle `resoudre_tableau` en mode tournoi, et `etablir_resultats` produit ses lignes avec `lignes_resultats` en mode tournoi.
- [ ] T016 [US4] Ajouter `GET /jeu/concours/{id}/tableau` et `POST /jeu/concours/{id}/matchs/{mid}/voter` (avec `noter_activite`) dans `B/src/handlers/jeu_concours.rs`, et les routes. Accepter les champs du mode dans `B/src/handlers/admin/jeu_concours.rs` et ses modèles.
- [ ] T017 [US5] Ajouter les cartes `match_tournoi` (2 au plus, d'abord les matchs non votés) dans `B/src/services/jeu_fil.rs` et `B/src/models/jeu_bataille.rs`.
- [ ] T018 [P] [US4] Front, données : types et appels (tableau, voter un match) dans `F/composables/useConcours.ts` ; champs du mode dans `F/composables/useAdminConcours.ts` et le formulaire `F/pages/admin/activites/concours/…`.
- [ ] T019 [US4] Front, tableau : créer `F/components/jeu/TableauTournoi.vue` et `MatchTournoi.vue`, et les afficher dans `F/pages/activites/concours/[id].vue` en mode tournoi.
- [ ] T020 [US5] Front, fil : créer `F/components/jeu/fil/CarteMatchTournoiFil.vue`, et ajouter son type et son rendu dans `F/composables/useJeuFil.ts` et `F/pages/index.vue`.

## Phase 5 : US6 (page Activités)

**Test** : quickstart §5.

- [ ] T021 [US6] Refondre `F/pages/activites/index.vue` :
  - section « En ce moment » (tournoi au tableau, bataille la plus suivie, joute ouverte) ;
  - puis batailles et joutes, défis, modules ;
  - rail avec ligue, série, concours et griot (visiteur : invitation) ;
  - passage en une colonne sur téléphone.

## Phase 6 : US7 (Bataille des alliances)

**Test** : quickstart §6.

- [ ] T022 [US7] Créer `B/src/services/jeu_alliance.rs` avec :
  - les horaires dérivés des manches ;
  - `resoudre_joute`, sous `FOR UPDATE` : clôture des manches échues et vainqueur de la joute ;
  - `soumettre` (camp définitif, unicité, audio) ;
  - `voter` ;
  - `signaler`, avec suspension au-delà de 10 ;
  - `griot_semaine` ;
  - `verser_codimoi`.
- [ ] T023 [US7] Créer `B/src/handlers/jeu_alliance.rs` (public et membre) et `B/src/handlers/admin/jeu_alliance.rs` (alliances, joutes, file de modération, versement), puis déclarer les routes en plaçant les littéraux en premier.
- [ ] T024 [US7] Ajouter les cartes `joute` et `resultat_joute` dans `jeu_fil`, avec dédoublonnage par joute.
- [ ] T025 [P] [US7] Créer `F/composables/useAlliances.ts` et `F/composables/useAdminAlliances.ts`.
- [ ] T026 [US7] Créer `F/pages/activites/joutes/index.vue` et `[id].vue` (manches, défis, choix du camp, réplique avec audio, vote, signalement, règles du ton), ainsi que `F/components/jeu/RepliqueJoute.vue`.
- [ ] T027 [US7] Créer `F/components/jeu/fil/CarteJouteFil.vue` et ajouter la variante `resultat_joute` à `CarteResultatJeuFil.vue`, puis brancher les deux dans `F/pages/index.vue`.
- [ ] T028 [US7] Créer `F/pages/admin/activites/{alliances,joutes,repliques}` (daisyUI) et ajouter les entrées de navigation.
- [ ] T029 [US7] Brancher le griot dans le rail de `F/pages/activites/index.vue`, et les titres sur le profil (`/profil/[id]`, via `GET /jeu/titres/{uid}`).

## Phase 7 : Finitions

- [ ] T030 Dérouler `quickstart.md` en entier et corriger les écarts.
- [ ] T031 [P] Mettre à jour `CLAUDE.md` (Recent Changes, composables) et cocher les tâches faites.

## Dépendances

- T001 → T002 → T003, T004 et T005.
- Les incréments A (Phase 3), B (Phase 4) et D (Phase 6) sont indépendants entre eux une fois les fondations posées.
- C (Phase 5) lit A, B et D, mais se dégrade proprement sans eux.
- **Fichiers partagés, à sérialiser** :
  - `B/src/routes.rs` ;
  - `B/src/services/jeu_fil.rs` et `models/jeu_bataille.rs` (T017, T024) ;
  - `F/pages/index.vue` (T020, T027) ;
  - `F/pages/activites/index.vue` (T021, T029).

## Parallélisme

- Le front de chaque incrément (composables, composants) en parallèle de son backend, le contrat étant figé dans `contracts/api.md`.
- L'administration des alliances (T028) en parallèle du public (T026).

## Stratégie

- **MVP** : incrément A, ligues et séries ; il est seul livrable et améliore la fidélité sans nouveau contenu.
- **Puis** B (tournois), C (page Activités) et D (alliances), chacun commité et recetté séparément.
