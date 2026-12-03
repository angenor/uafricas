# Implementation Plan: Quatre regards, un mot

**Branch**: `026-quatre-regards-un-mot` (travail poursuivi sur la branche courante) | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/026-quatre-regards-un-mot/spec.md`

## Summary

Un cinquième type de réponse, `mot`, entre dans le moteur d'épreuves existant : quatre photos, une réserve de lettres stockée mélangée (`propositions`), une suite de clés qui épelle le mot (`solution`), et le mot lui-même, jamais servi avant la réponse. La réponse est une suite de clés de la réserve ; `evaluer` recompose le mot et compare sa forme normalisée. Des indices payants (révéler une lettre, retirer les intrus) sont tenus dans `jeu.indice_mot` et retirés en pourcentage du score crédité. Un module `regards` donne l'entrée dédiée sans nouvelle API de partie. Au front, `JeuReponseMot` rejoint `ReponseCarte/Ordre/Paires` dans `CarteEpreuve`, habillé « Carnet de route ». Contenu de départ : ~20 épreuves générées depuis la médiathèque libre (seed 018).

## Technical Context

**Language/Version**: Rust Edition 2024 (backend) · TypeScript 5 / Vue 3 SSR / Nuxt 4 (frontend)

**Primary Dependencies**: Actix-Web 4, sqlx, serde, rand (déjà là) ; `unicode-normalization` 0.1 en dépendance directe (déjà dans `Cargo.lock`) · Pinia, Tailwind v4, FontAwesome

**Storage**: PostgreSQL 16, schéma `jeu` (migration additive `51_jeu_quatre_regards.sql`) ; images sous `uploads/jeu/images/`

**Testing**: `cargo test` (tests unitaires dans `services/jeu.rs` : normalisation, réserve, `evaluer` mot, coût des indices) ; recette manuelle `quickstart.md` ; `pnpm build` pour le typage front

**Target Platform**: Linux (Docker) côté serveur ; navigateurs mobiles et bureau

**Project Type**: application web (monorepo backend + frontend)

**Performance Goals**: aucune requête de plus par épreuve servie (photos dans la ligne d'épreuve) ; 4 images ≤ 200 Ko chacune après ré-encodage

**Constraints**: anti-fuite (mot jamais servi avant la réponse), 375 px sans défilement horizontal, 0 point d'engagement, `prefers-reduced-motion`

**Scale/Scope**: ~20 épreuves au départ, 1 table, 1 route membre, 1 composant de réponse, 1 formulaire admin

## Constitution Check

| Principe | Vérification | État |
|---|---|---|
| I. Français d'abord | Code, messages, UI en français accentué ; fichiers `[a-z0-9_-]` (`ReponseMot.vue`, `51_jeu_quatre_regards.sql`) | ✅ |
| II. Monorepo cohérent | Backend `services/jeu.rs` + `handlers/jeu.rs` + admin ; front `components/jeu/`, `useJeu`, `useAdminJeu` | ✅ |
| III. SQL source de vérité | Colonnes et CHECK dans la migration ; interfaces TS alignées sur le SQL | ✅ |
| IV. Sécurité par défaut | Mot jamais servi avant la réponse ; réponse par clés (anti-forgeage) ; indices vérifiés côté serveur ; images ré-encodées sans métadonnées | ✅ |
| V. Simplicité | Aucun chemin parallèle : un `type_reponse` de plus dans le moteur ; module existant pour l'entrée dédiée ; une seule table nouvelle | ✅ |
| VI. Tailwind v4 / daisyUI admin | Écran de jeu en Tailwind pur (`DESIGN.md`) ; formulaire admin en daisyUI comme les autres types | ✅ |
| VII. Audit | Création, modification, publication auditées par les handlers existants ; dépôt des photos par `deposer_media` (audité) | ✅ |

Aucune violation : section Complexity Tracking vide.

## Project Structure

### Documentation (this feature)

```text
specs/026-quatre-regards-un-mot/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/api.md
├── checklists/requirements.md
└── tasks.md            # /speckit-tasks
```

### Source Code (repository root)

```text
uafricas_backend/
├── doc/bd/schemas/51_jeu_quatre_regards.sql         # nouveau
├── doc/bd/seeds/018_jeu_quatre_regards.{sh,sql}     # générés
├── doc/bd/seeds/outils/quatre_regards.json          # contenu rédigé
├── doc/bd/seeds/outils/generer_018_quatre_regards.py
├── Cargo.toml                                       # unicode-normalization
└── src/
    ├── models/jeu.rs              # EpreuveRow, EPREUVE_COLONNES, EpreuveServie, ReponseJoueur, Solution, Correction, ReglesJeu
    ├── models/admin/jeu.rs        # EpreuveRequest (mot, photos, intrus), validation
    ├── services/jeu.rs            # normaliser_mot, construire_reserve, servir, evaluer, delai_ms, indices, coût au crédit
    ├── handlers/jeu.rs            # POST /parties/{id}/indices, indices dans l'épreuve présentée
    ├── handlers/admin/jeu.rs      # création/modification/publication du type mot
    └── routes.rs

uafricas_frontend/app/
├── composables/useJeu.ts          # types mot, acheterIndice
├── composables/useAdminJeu.ts     # champs mot
├── components/jeu/ReponseMot.vue  # nouveau : cases, réserve, clavier, indices
├── components/jeu/CarteEpreuve.vue  # branche type mot (grille 2×2 de photos)
├── components/jeu/BarreAction.vue   # correction : mot, langue, traduction, 4 crédits
├── pages/activites/[module].vue   # fond et texte du module regards
└── pages/admin/activites/…        # formulaire 4 photos + aperçu + case de revue
```

**Structure Decision**: extension du module jeu existant ; aucun nouveau dossier hors `components/jeu/` et des seeds.

## Phases d'implémentation

1. **Socle** — migration 51 (module, colonnes, CHECK, table d'indices, réglages) ; `models/jeu.rs` ; `normaliser_mot` et `construire_reserve` avec tests.
2. **US1 Jouer (MVP)** — `servir` (sans remélange, `photos`, `nb_lettres`), `evaluer` (`lettres`), `delai_ms`, `solution_de`/`jouee_depuis`/correction (crédits) ; front `ReponseMot` + `CarteEpreuve` + correction.
3. **US4 Contenu** — JSON rédigé, générateur, seed 018 ; c'est ce qui rend l'US1 vérifiable de bout en bout.
4. **US2 Indices** — table, route, état servi avec l'épreuve, coût appliqué au crédit, refus en duel ; front boutons et état verrouillé.
5. **US3 Back-office** — `EpreuveRequest` mot, réserve calculée serveur, publication avec confirmation, remise en revue ; formulaire et aperçu.
6. **Finitions** — CLAUDE.md, recette `quickstart.md`, captures 375/1440.

## Complexity Tracking

Aucune.
