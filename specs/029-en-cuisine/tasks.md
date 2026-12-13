# Tasks: En cuisine

## Phase 1 — Socle
- [x] T001 Migration additive : module, `jeu.ingredient`, `jeu.plat`, `jeu.plat_ingredient`, cadre `cuisine` (bloc `DO`) — `schemas/54_jeu_cuisine.sql` (+ `\ir`)
- [x] T002 Cadre `cuisine` : score à la découverte — `src/services/jeu.rs`

## Phase 2 — US1/US2 (MVP)
- [x] T003 Modèles — `src/models/jeu_cuisine.rs`
- [x] T004 Routes liste, détail (étal mélangé), épreuve — `src/handlers/jeu_cuisine.rs`, `routes.rs`
- [x] T005 [P] `useCuisine` — `app/composables/useCuisine.ts`
- [x] T006 Page des plats (états, compteur) — `app/pages/activites/cuisine/index.vue`
- [x] T007 Un plat : marché, fourneaux, à table, épreuve — `app/pages/activites/cuisine/[slug].vue`, `app/components/jeu/cuisine/Etal.vue`

## Phase 3 — Contenu
- [x] T008 Ingrédients (origines vérifiées, research R4) et 6 plats — `seeds/outils/cuisine.json`
- [x] T009 Générateur idempotent → `seeds/021_jeu_cuisine.sql` (épreuves ordre, choix, carte depuis les recettes du seed 016)

## Phase 4 — Finitions
- [x] T010 Tuile du hub — `app/pages/activites/index.vue`
- [x] T011 `CLAUDE.md`, recette du plan, audit, captures 375/1440
