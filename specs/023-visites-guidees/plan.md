# Implementation Plan: Visites guidées de sites africains

**Branch**: `023-visites-guidees` (travail mené sur `020-pose-le-pays-tour-afrique` à ce jour) | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/023-visites-guidees/spec.md`

## Summary

Ajouter aux Activités un mode « visite guidée » : un parcours d'arrêts (panorama 360° ou photo) rattaché à une fiche de site touristique, avec des points d'intérêt à retrouver jugés par le serveur, un quiz d'arrêt joué par le moteur d'épreuves existant, des étoiles et des primes idempotentes à la fin, un carnet de tampons et un back-office de création. Approche : une migration additive (`47_jeu_visites.sql`), un service `jeu_visite.rs` qui réutilise `crediter`, `jeu_tour::etoiles`, `jeu::suivante` et la chaîne de réencodage des images ; côté front, le gabarit plein écran du Lot 1, Photo Sphere Viewer v5 chargé à la demande pour les seuls panoramas, une image native pour les arrêts photo. Détail des décisions : [research.md](research.md).

## Technical Context

**Language/Version**: Rust Edition 2024 (backend) · TypeScript 5 / Vue 3 SSR / Nuxt 4 (frontend)

**Primary Dependencies**: Actix-Web 4, sqlx, `image` (réencodage), `services::jeu` / `jeu_tour` / `image_validation` / `audit` existants · Pinia, Tailwind v4, **Photo Sphere Viewer v5** (`@photo-sphere-viewer/core`, `markers-plugin`, `gyroscope-plugin`, `three`) — seules dépendances nouvelles, côté front, chargées dynamiquement

**Storage**: PostgreSQL 16, schéma `jeu` (6 tables nouvelles, 3 contraintes élargies, 2 colonnes de règles) ; fichiers sous `uploads/jeu/visites/`

**Testing**: aucun banc de tests automatisés dans le projet ; recette par [quickstart.md](quickstart.md) (22 scénarios), `cargo check`, navigateur intégré en local

**Target Platform**: navigateurs mobiles et de bureau (Safari iOS compris : gyroscope sur permission) ; serveur Linux (Docker)

**Project Type**: application web (monorepo `uafricas_frontend/` + `uafricas_backend/`)

**Performance Goals**: premier arrêt visible < 8 s en 3G, arrêts suivants < 6 s (SC-002) ; panoramas ≤ 4096 px, photos ≤ 1 600 px ; visionneuse 3D chargée seulement sur un arrêt panorama

**Constraints**: position des points jamais servie avant trouvaille (FR-007) ; aucun point d'engagement (H2) ; aucune tâche de fond ; licences limitées à domaine public, CC0, CC BY, CC BY-SA, cession (FR-004) ; métadonnées retirées de tout média servi

**Scale/Scope**: 6 visites au lancement, ≤ 12 arrêts et ≤ 5 points par arrêt ; ~12 routes membre/publiques, ~14 routes admin ; 4 pages front, ~8 composants

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principe | Vérification | État |
|---|---|---|
| I. Français d'abord | Code, commentaires, UI, messages d'erreur en français accentué ; fichiers `[a-z0-9_-]` (`jeu_visite.rs`, `47_jeu_visites.sql`, `015_jeu_visites_depart.*`) | ✅ |
| II. Monorepo cohérent | Contrats front/back dans `contracts/api.md`, composables `useVisites` / `useAdminVisites` alignés | ✅ |
| III. SQL source de vérité | Migration additive d'abord ; interfaces TS dérivées des DTO ; CHECK pour les licences et les états | ✅ |
| IV. Sécurité par défaut | Positions secrètes, visées limitées, tentatives vérifiées par propriétaire, téléversement validé par signature et réencodé, noms opaques, requêtes paramétrées | ✅ |
| V. Simplicité (YAGNI) | Réutilise partie, correction, crédit, étoiles, gabarit ; pas de table « tampon » (déduit) ; pas de tuiles multirésolution ; une seule dépendance front, chargée à la demande | ✅ |
| VI. Tailwind v4 / daisyUI admin | Pages publiques et de jeu en Tailwind pur ; back-office `/admin/activites/visites/**` en daisyUI | ✅ |
| VII. Audit & traçabilité | `log_action` sur chaque mutation admin et chaque téléversement | ✅ |

**Re-check après Phase 1** : la conception (data-model, contrats) n'introduit aucune violation. Pas d'entrée en Complexity Tracking.

## Project Structure

### Documentation (this feature)

```text
specs/023-visites-guidees/
├── plan.md              # ce fichier
├── research.md          # R1–R10 : visionneuse, positions, quiz, tentatives, crédits, téléversement, licences, anti-triche, contenu, écrans
├── data-model.md        # 6 tables, branchements au socle, règles de validation
├── quickstart.md        # 22 scénarios de recette + ordre de mise en production
├── contracts/api.md     # routes publiques, membre, admin
└── tasks.md             # /speckit-tasks (à venir)
```

### Source Code (repository root)

```text
uafricas_backend/
├── doc/bd/schemas/47_jeu_visites.sql                 # migration additive
├── doc/bd/schema.sql                                 # + \ir 47
├── doc/bd/seeds/015_jeu_visites_depart.{sh,sql,tsv}  # 6 visites de départ (copie ffmpeg + SQL idempotent)
├── src/models/jeu_visite.rs                          # lignes, DTO publics / membre / admin
├── src/services/jeu_visite.rs                        # état de tentative, viser, quiz, franchir, terminer, carnet
├── src/services/image_validation.rs                  # + panorama_et_vignette
├── src/services/jeu.rs                               # 'visite' dans les cadres à découverte ; clôture neutre
├── src/handlers/jeu_visite.rs                        # routes publiques + membre
├── src/handlers/admin/jeu_visite.rs                  # back-office + téléversement
├── src/handlers/admin/jeu.rs                         # règles : prime_visite, prime_etoile_visite
└── src/routes.rs                                     # déclaration (segments littéraux AVANT les {id})

uafricas_frontend/app/
├── composables/useVisites.ts, useAdminVisites.ts
├── components/jeu/visite/
│   ├── VueArret.vue              # aiguille panorama ↔ photo, émet les visées (u, v)
│   ├── VisionneusePanorama.vue   # PSV v5, import dynamique, <ClientOnly>, marqueurs, gyroscope sur demande
│   ├── PhotoExplorable.vue       # <img> agrandissable, clic/clavier → (u, v)
│   ├── MissionsArret.vue         # indices, états, passer
│   ├── BilanVisite.vue           # étoiles, gains, crédits, tampon, lien fiche
│   └── CarnetTampons.vue
├── components/admin/visites/     # EditeurArret.vue, PlacementPoints.vue (daisyUI)
├── pages/activites/visites/index.vue        # carte + liste (public)
├── pages/activites/visites/[slug].vue       # présentation + partie (gabarit africans-jeu)
├── pages/activites/visites/[slug]/explorer.vue
├── pages/admin/activites/visites/index.vue, [id].vue
├── pages/mon-compte/activites.vue           # + section carnet
└── pages/opportunite-afrique/[id]/sites/[itemId].vue  # + bouton « Visiter »
```

**Structure Decision** : monorepo existant ; un handler et un modèle par domaine, admin sous `handlers/admin/` (convention CLAUDE.md). Le service porte toutes les règles ; les handlers ne font que l'authentification, la désérialisation et l'audit.

## Ordre de livraison (pour /speckit-tasks)

1. **Socle** : migration 47, modèles, `panorama_et_vignette`, élargissements (`cadre`, `origine`, découverte).
2. **US1 + US2 (P1)** en tranche verticale, d'abord avec une visite semée à la main : service + routes membre/publiques, pages liste et visite, arrêts photo, puis panorama.
3. **Contenu de départ** : collecte des 10 photos manquantes (licences vérifiées), seed 015, 6 visites jouables (SC-008).
4. **US3 (P2)** : back-office, téléversement, placement des points, publication gardée, audit.
5. **US4 (P3)** : mode explorateur, carnet, badges « Visiteur ».
6. **Recette** : quickstart complet, dont les vérifications réseau (SC-003) et clavier (SC-007).

## Complexity Tracking

Aucune violation de la constitution à justifier.
