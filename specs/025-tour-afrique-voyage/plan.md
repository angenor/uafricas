# Implementation Plan: Le Tour d'Afrique en voyage

**Branch**: `025-tour-afrique-voyage` | **Date**: 2026-12-03 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `/specs/025-tour-afrique-voyage/spec.md`

## Summary

Habiller le Tour d'Afrique (feature 020) en voyage sans toucher à ses règles : une carte plein écran où l'on déplace le pion du griot, une arrivée en grand dans chaque pays (photo, ambiance, salut), des rencontres où un habitant pose chaque épreuve de l'étape, un passeport tamponné et un sac de souvenirs.

Approche :

- **Une seule table de contenu nouvelle par notion** (`jeu.decor_pays`, `jeu.habitant`, `jeu.decor_habitant`, `jeu.decor_souvenir`) dans la migration additive `50_jeu_tour_decors.sql`. Aucune colonne de jeu ajoutée : passeport et sac se **calculent** depuis `jeu.etape_tour` (`etoiles`, `premiere_reussite_at`), comme le plateau.
- **Le moteur ne change pas.** Une étape reste une partie de cadre `etape` jouée par `/activites/partie/[id]`. Seuls changent : le tirage de `composer_etape` (exclusion des épreuves du site photographié par le décor), le bilan d'étape (souvenirs déballés, langue du salut) et l'habillage de l'écran de partie quand `cadre = 'etape'`.
- **Anti-fuite par le serveur** : le décor servi à l'arrivée n'a ni souvenirs ni nom de langue ; ils ne partent qu'avec le bilan de fin d'étape. La photo du décor est rattachable à un site touristique, dont les épreuves sont alors écartées du tirage.
- **Front** : la page du Tour passe sur le gabarit `africans-jeu` et devient la carte du voyage (pion, trajet SVG animé, passeport, sac) ; l'arrivée est un écran de la même page ; les rencontres habillent l'écran de partie existant.
- **Back-office** daisyUI : état des 55 décors, édition, photo téléversée (réencodée, ≤ 1600 px, sans métadonnées), aperçu, publication.
- **Contenu de départ** : seed `017_jeu_tour_decors` généré par un script Python (19 pays), comme les seeds 014 et 015 ; habitants dessinés en SVG dans le style du griot.

## Technical Context

**Language/Version**: Rust Edition 2024 (backend) · TypeScript 5 / Vue 3 SSR / Nuxt 4 (frontend)

**Primary Dependencies**: Actix-Web 4, sqlx (PostgreSQL), `image` (réencodage existant via `services/image_validation.rs`), serde, uuid, chrono · Pinia, Tailwind CSS v4, FontAwesome, daisyUI v5 (back-office seulement). **Aucune dépendance nouvelle.**

**Storage**: PostgreSQL 16, schéma `jeu` (migration `50_jeu_tour_decors.sql`) ; fichiers sous `uploads/jeu/decors/` (photos téléversées) ; médias libres existants sous `public/medias-jeu/` ; illustrations d'habitants sous `public/images/jeu/habitants/`.

**Testing**: tests unitaires Rust (`cargo test`) pour les fonctions pures (souvenirs gagnés selon les étoiles, ordre des habitants, pion) ; vérification manuelle en navigateur selon `quickstart.md`. Pas de suite front (constitution : pas de CI).

**Target Platform**: navigateur desktop et mobile (Chrome, Safari iOS, Firefox), serveur Linux (Docker).

**Project Type**: application web (monorepo `uafricas_frontend/` + `uafricas_backend/`).

**Performance Goals**: carte utilisable < 3 s en 3G (SC-006) ; drapeau d'arrivée < 1 s ; trajet ≤ 2,5 s à 60 i/s sur mobile milieu de gamme.

**Constraints**: règles de score inchangées (SC-003) ; 0 point d'engagement ; photos ≤ 1600 px ; sons chargés après le premier geste ; `prefers-reduced-motion` respecté ; aucune fuite de réponse (SC-004).

**Scale/Scope**: 55 pays, 19 décors complets au départ, ~8 habitants illustrés, ≤ 165 souvenirs ; 1 migration, ~6 routes membre/admin, 1 page membre refaite, 1 écran de partie habillé, 2 pages admin.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principe | Verdict | Commentaire |
|---|---|---|
| I. Français d'abord | ✅ | Tables, colonnes, routes, composants et textes en français (`decor_pays`, `habitant`, `souvenir`, `JeuVoyageCarte`). |
| II. Monorepo cohérent | ✅ | Migration, structs Rust, types TS et pages livrés ensemble. |
| III. SQL source de vérité | ✅ | Le modèle part de `50_jeu_tour_decors.sql` ; UUID v4, `deleted_at`, `TIMESTAMPTZ`, CHECK plutôt qu'enum pour l'état (même choix que les tables `jeu` récentes). |
| IV. Sécurité par défaut | ✅ | Routes admin sous `AdminUtilisateur` ; téléversement d'images réencodées par `image_validation` (aucun SVG téléversé : les illustrations SVG viennent du dépôt) ; requêtes paramétrées ; URL de source en `https://` seulement. |
| V. Simplicité | ✅ | Passeport et sac calculés, pas stockés ; pas de nouvel état de partie ; l'écran de partie existant est habillé, pas dupliqué. |
| VI. Tailwind v4 / daisyUI admin | ✅ | Pages membres en Tailwind pur ; daisyUI seulement sous `/admin/activites/decors-tour`. |
| VII. Audit | ✅ | `audit::log_action` sur création, modification, photo, publication, dépublication de décor et sur la gestion des habitants. |

Aucune violation : la section *Complexity Tracking* reste vide.

*Re-check après Phase 1* : le modèle (data-model.md) et les contrats (contracts/api.md) ne dérogent à aucun principe. ✅

## Project Structure

### Documentation (this feature)

```text
specs/025-tour-afrique-voyage/
├── plan.md              # Ce fichier
├── research.md          # Phase 0 : décisions (anti-fuite, trajet, habitants, saluts, médias)
├── data-model.md        # Phase 1 : tables, règles, dérivations
├── quickstart.md        # Phase 1 : scénarios de vérification
├── contracts/
│   └── api.md           # Phase 1 : routes membre et admin
└── tasks.md             # Phase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
uafricas_backend/
├── doc/bd/schemas/50_jeu_tour_decors.sql          # tables décor, habitant, liaisons, souvenirs
├── doc/bd/schema.sql                              # \ir de la migration 50
├── doc/bd/seeds/017_jeu_tour_decors.{sh,sql}      # contenu de départ (19 pays), généré
├── doc/bd/seeds/outils/generer_017_tour_decors.py # générateur idempotent
├── doc/bd/seeds/outils/tour_decors.json           # données éditoriales (saluts, choix de médias)
└── src/
    ├── models/jeu_tour_decor.rs                   # FromRow + DTO
    ├── services/jeu_tour.rs                       # + pion, passeport/sac dérivés, exclusion du site du décor
    ├── services/jeu_tour_decor.rs                 # lecture du décor publié + replis, souvenirs gagnés
    ├── handlers/jeu_tour.rs                       # + GET décor, GET carnet, bilan d'étape enrichi
    ├── handlers/admin/jeu_tour_decor.rs           # CRUD décor, photo, publication, habitants
    └── routes.rs

uafricas_frontend/
├── public/images/jeu/habitants/*.svg              # habitants illustrés + générique (+ LICENCES.md)
├── public/sons/jeu/trajet.mp3                     # bruit de route synthétisé (+ LICENCES.md)
└── app/
    ├── composables/useTourAfrique.ts              # + decor(), carnet()
    ├── composables/useAdminTourDecors.ts          # back-office
    ├── components/jeu/voyage/
    │   ├── CarteVoyage.vue                        # carte plein écran, pion, trajet, états des pays
    │   ├── ArriveeVoyage.vue                      # photo, salut, habitants, « Partir à la rencontre »
    │   ├── RencontreHabillage.vue                 # fond flouté + habitant + bulle autour de CarteEpreuve
    │   ├── PasseportVoyage.vue                    # tampons
    │   ├── SacVoyage.vue                          # souvenirs gagnés / à gagner
    │   └── TamponPays.vue                         # tampon réutilisé (carte, passeport, bilan)
    ├── pages/activites/tour-afrique/index.vue     # réécrite : gabarit africans-jeu, voyage
    ├── pages/activites/partie/[id].vue            # habillage « rencontre » si cadre = etape, bilan tamponné
    └── pages/admin/activites/decors-tour/{index,[paysId]}.vue
```

**Structure Decision**: application web existante (monorepo). Les fichiers suivent les conventions du domaine `jeu` : un service et un handler par sous-domaine, composants regroupés sous `components/jeu/voyage/`, back-office sous `pages/admin/activites/`.

## Phases de livraison (pour /speckit-tasks)

1. **Fondations** : migration 50, modèles, service de lecture du décor avec replis, exclusion du site dans `composer_etape`.
2. **US1 Carte du voyage** (MVP) : `GET /tour` enrichi (pion, dates de tampon), page plein écran, trajet, passeport/étoiles en en-tête, liste alternative.
3. **US2 Arrivée et rencontres** : `GET /tour/decors/{iso}`, écran d'arrivée, habillage de partie, souvenirs emballés, bilan tamponné avec souvenirs déballés et langue.
4. **US3 Passeport et sac** : `GET /tour/carnet`, deux panneaux.
5. **US4 Back-office** : routes admin, pages daisyUI, téléversement photo, audit.
6. **US5 Contenu** : habitants SVG, son de trajet, générateur et seed 017, crédits.
7. **Finitions** : accessibilité, 3G, CLAUDE.md, vérification quickstart.

## Complexity Tracking

> Aucune violation de la constitution.
