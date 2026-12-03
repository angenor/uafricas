# Tasks: Les Découvertes

## Phase 1 — Socle
- [x] T001 Migration additive : module, `jeu.decouverte`, `jeu.etape_decouverte`, `jeu.epreuve.decouverte_id`, cadre `decouverte` ajouté par bloc `DO` — `uafricas_backend/doc/bd/schemas/53_jeu_decouvertes.sql` (+ `\ir`)
- [x] T002 Cadre `decouverte` : score à la découverte seulement — `src/services/jeu.rs`

## Phase 2 — US1/US2 (MVP)
- [x] T003 Modèles et requêtes (liste, détail, comprise) — `src/models/jeu_decouverte.rs`
- [x] T004 Routes `GET /decouvertes`, `GET /decouvertes/{slug}`, `POST /decouvertes/{slug}/epreuve` — `src/handlers/jeu_decouverte.rs`, `routes.rs`
- [x] T005 [P] `useAtelierDecouvertes` — `app/composables/useAtelierDecouvertes.ts`
- [x] T006 [P] Schéma à états — `app/components/jeu/decouverte/SchemaEtapes.vue`
- [x] T007 Atelier (frise, filtre domaine, états) — `app/pages/activites/decouvertes/index.vue`
- [x] T008 Écran d'une découverte (étapes, clavier, révélation, sources, épreuve) — `app/pages/activites/decouvertes/[slug].vue`
- [x] T009 Retour à l'atelier depuis le bilan d'une partie `decouverte` — `app/pages/activites/partie/[id].vue`

## Phase 3 — US4 Contenu
- [x] T010 Dix découvertes rédigées et sourcées (research R5), étapes, épreuves — `seeds/outils/decouvertes.json`
- [x] T011 Générateur idempotent → `seeds/019_jeu_decouvertes.sql`
- [x] T012 Dix schémas SVG à états — `public/images/jeu/decouvertes/*.svg`

## Phase 4 — Finitions
- [x] T013 Hub Activités : tuile « Les Découvertes » — `app/pages/activites/index.vue`
- [x] T014 `CLAUDE.md` (index, seeds), recette `quickstart.md`, audit des clichés, captures 375/1440
