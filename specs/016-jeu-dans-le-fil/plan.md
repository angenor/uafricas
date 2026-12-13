# Implementation Plan: Le jeu entre dans le fil d'actualité

**Branch**: `016-jeu-dans-le-fil` | **Date**: 2026-12-02 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/016-jeu-dans-le-fil/spec.md`

## Summary

Faire entrer le jeu dans le fil d'actualité, dans un nouvel ensemble du schéma `jeu` et une 14ᵉ source du fil.

**Batailles photo « Qui l'emporte ? »** :
- 4 tables neuves : `bataille`, `photo_bataille`, `manche_bataille`, `voix_bataille` ;
- cycle « roi de la colline » résolu à la lecture, sous verrou de ligne ;
- cote Elo mise à jour à chaque voix comptée ;
- photos copiées, réencodées sans EXIF, avec vignette.

**Carte « Vrai ou fake ? »** : une réponse isolée du fil devient une partie à cadre `'fil'` d'une seule épreuve. Correction, gain, idempotence et exclusion des parties futures sont repris sans contournement.

**Cartes de résultat** : calculées à la lecture.

**Côté client** : un endpoint `GET /api/jeu/fil` fournit les cartes ; la page d'accueil les intercale avec une fonction pure.

## Technical Context

**Language/Version**: Rust Edition 2024 (backend) · TypeScript 5, Vue 3 SSR, Nuxt 4 (frontend)

**Primary Dependencies**: Actix-Web 4, sqlx (PostgreSQL), uuid, chrono, serde, crate `image` (déjà présente) · Pinia, Tailwind CSS v4, FontAwesome. **Aucune dépendance nouvelle.**

**Storage**: PostgreSQL 16, schéma `jeu` (migration `40_jeu_fil.sql`) · fichiers sous `uploads/jeu/batailles/`, servis par actix-files

**Testing**: aucun outillage automatisé dans le projet (constitution, Contraintes techniques). Recette manuelle scriptée dans `quickstart.md`, avec `curl` et SQL.

**Target Platform**: serveur Linux (Docker en production), navigateurs mobiles et bureau

**Project Type**: application web (monorepo `uafricas_backend/` et `uafricas_frontend/`)

**Performance Goals**:
- résultat du vote affiché en moins d'une seconde (SC-001) ;
- `GET /api/jeu/fil` répond en moins de 150 ms hors transition de manche (5 à 8 requêtes courtes) ;
- le fil pèse au plus 30 % de plus avec ses cartes (SC-006, vignettes de 480 px).

**Constraints**:
- aucune tâche de fond ;
- aucun point d'engagement (H2) ;
- la bonne réponse ne part jamais avant la réponse ;
- vote idempotent ;
- le fil reste intact si la source jeu échoue.

**Scale/Scope**:
- quelques dizaines de batailles, de 10 à 50 photos chacune ;
- des milliers de voix par manche ;
- 6 récits, 29 exigences ;
- 18 routes (5 publiques ou membres, 13 d'administration).

## Constitution Check

*Gate : avant la recherche (Phase 0), puis de nouveau après la conception (Phase 1).*

| Principe | Statut | Justification |
|---|---|---|
| I. Français d'abord | ✅ | tables, colonnes, fonctions, routes et UI en français (`bataille`, `manche_bataille`, `voix`, `/batailles/{id}/voter`) |
| II. Monorepo cohérent | ✅ | migration, structs Rust et types TS livrés ensemble ; contrats dans `contracts/api.md` |
| III. SQL source de vérité | ✅ | conception à partir de `data-model.md` ; UUID v4, TIMESTAMPTZ, snake_case, `deleted_at` sur `bataille`. Les CHECK sur VARCHAR plutôt que des enums suivent la convention déjà établie du schéma `jeu` (`ck_partie_cadre`, `ck_reponse_issue`) |
| IV. Sécurité par défaut | ✅ | `garde_joueur` (compte actif) pour voter et répondre ; `AdminUtilisateur` + `jeu.gerer` pour l'administration ; requêtes paramétrées ; photos décodées puis réencodées (format vérifié, EXIF retirées), noms de fichiers UUID ; correction côté serveur |
| V. Simplicité | ✅ | aucune abstraction : un service `jeu_bataille.rs` sur le modèle de `jeu_concours.rs` ; la partie à cadre `'fil'` réutilise tout plutôt que d'ouvrir un second chemin de réponse ; projets servis en constante plutôt qu'en table |
| VI. Tailwind v4 / daisyUI back-office | ✅ | cartes du fil et page publique en Tailwind pur (jetons `af-*`) ; daisyUI seulement dans `/admin/activites/batailles` |
| VII. Audit | ✅ | 9 actions d'administration journalisées (data-model §7) ; les votes ont leur journal propre, comme les voix de concours |

**Re-vérification après conception** : aucune violation. Pas de section « Complexity Tracking ».

## Project Structure

### Documentation (this feature)

```text
specs/016-jeu-dans-le-fil/
├── spec.md
├── plan.md              # ce fichier
├── research.md          # R1 à R12
├── data-model.md        # 4 tables + 2 élargissements
├── quickstart.md        # recette locale
├── contracts/api.md     # 5 routes publiques ou membres, 13 d'administration
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
uafricas_backend/
├── doc/bd/schemas/40_jeu_fil.sql                      # NOUVEAU
├── doc/bd/schema.sql                                  # + \ir 40
├── src/models/jeu_bataille.rs                         # NOUVEAU : rows, DTO, requêtes
├── src/services/jeu_bataille.rs                       # NOUVEAU : resoudre_bataille, voter, elo, presentable, photos (copie + vignette)
├── src/services/jeu_fil.rs                            # NOUVEAU : composition des cartes du fil (bataille, vrai_ou_fake, résultats, podium, duel)
├── src/services/image_validation.rs                   # + photo_et_vignette (réencodage systématique)
├── src/handlers/jeu_fil.rs                            # NOUVEAU : GET /jeu/fil, vrai-ou-fake/repondre, batailles publiques + voter
├── src/handlers/admin/jeu_bataille.rs                 # NOUVEAU : CRUD, file, publication, suivi, sources
├── src/handlers/mod.rs, src/handlers/admin/mod.rs, src/models/mod.rs, src/services/mod.rs
└── src/routes.rs                                      # routes (littéraux avant {id})

uafricas_frontend/app/
├── composables/useJeuFil.ts                           # NOUVEAU : cartes, voter, répondre, bataille publique
├── composables/useAdminBatailles.ts                   # NOUVEAU
├── utils/intercalerCartesJeu.ts                       # NOUVEAU : fonction pure (R2)
├── utils/projetsAfricans.ts                           # NOUVEAU : libellés des 10 projets (R12)
├── components/jeu/fil/CarteBatailleFil.vue            # NOUVEAU
├── components/jeu/fil/CarteVraiOuFakeFil.vue          # NOUVEAU
├── components/jeu/fil/CarteResultatJeuFil.vue         # NOUVEAU : manche, fin, podium, duel
├── pages/index.vue                                    # + source « jeu », filtre « Activités », intercalation, ancre de retour
├── pages/activites/batailles/index.vue                # NOUVEAU : liste publique
├── pages/activites/batailles/[id].vue                 # NOUVEAU : manche, classement Elo, historique
├── pages/admin/activites/batailles/index.vue          # NOUVEAU (daisyUI)
├── pages/admin/activites/batailles/[id].vue           # NOUVEAU : file, sélecteur de sources, dépôt, suivi
└── (navigation admin)                                 # + entrée « Batailles »
```

**Structure Decision** : application web existante, deux paquets. Le domaine reste dans le schéma `jeu` et suit les conventions des features 013 et 014 :
- un service de cycle par famille, résolu à la lecture ;
- handlers publics dans `handlers/`, administration dans `handlers/admin/` ;
- composants sous `components/jeu/`.

## Ordre de livraison (pour `/speckit-tasks`)

1. **Socle** : migration 40, modèles, `photo_et_vignette`.
2. **US3, administration des batailles** : sans elle, pas de données (prérequis de l'US1).
3. **US1, vote dans le fil**, avec **US6, intercalation et filtre** : c'est le MVP visible.
4. **US2, roi de la colline** : la résolution est en fait posée dès l'étape 3 (le vote l'appelle). Restent la terminaison, la relance, la page publique et le classement.
5. **US4, Vrai ou fake ?**
6. **US5, cartes de résultat**
7. Recette `quickstart.md` complète, puis mise à jour de CLAUDE.md.

## Complexity Tracking

Aucune violation de la constitution à justifier.
