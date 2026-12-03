# Implementation Plan: Contes du terroir — la veillée du griot

**Branch**: `027-contes-du-terroir` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/027-contes-du-terroir/spec.md`

## Summary

Nouvelle activité du jeu : un conte africain mis en scène en 5 à 8 scènes. Chaque scène :
- est un décor en trois couches que le joueur parcourt ;
- porte des personnages tirés d'un répertoire partagé ;
- porte une narration en fragments, avec la voix facultative du conteur ;
- peut porter un pari sur la suite, qui ne modifie jamais le récit, et jusqu'à 3 détails cachés.

Le conte se termine par un quiz d'épreuves ordinaires dérivées du conte. Il porte une provenance complète et n'est servi qu'après une **relecture culturelle** dont l'approbation est liée à une **empreinte** du contenu.

**Approche** : reprendre la mécanique éprouvée des visites guidées (023) dans des tables propres, sans modifier les visites :
- jugement des visées par le serveur et seuils d'essais ;
- tentative unique en cours ;
- partie de cadre dédiée pour le quiz ;
- étoiles du Tour et `crediter` idempotent.

Les nouveautés sont :
- les paris (la suite reste un secret de scène) ;
- les fragments audio (le sous-titre est le fragment) ;
- le décor en couches ;
- la relecture par empreinte ;
- 4 formes de dérivation.

**Aucune dépendance nouvelle.** Détail des choix dans [research.md](research.md).

## Technical Context

**Language/Version**: Rust Edition 2024 (backend) ; TypeScript 5, Vue 3 SSR, Nuxt 4 (frontend)

**Primary Dependencies**: Actix-Web 4, sqlx (PostgreSQL), `image` 0.25 (`jpeg`, `png`, `webp` déjà activés), ffmpeg déjà présent dans l'image du backend (audio), Pinia, Tailwind v4 (pages publiques), daisyUI v5 (back-office). Aucune nouvelle.

**Storage**: PostgreSQL 16, schéma `jeu` (migration `52_jeu_contes.sql`) ; fichiers sous `uploads/jeu/contes/` (noms opaques)

**Testing**: aucun outil de test automatisé dans le dépôt (CLAUDE.md) ; recette par le [quickstart](quickstart.md) (36 scénarios), `cargo build`, vérifications `curl`, navigateur intégré ou Playwright local

**Target Platform**: navigateur mobile et bureau ; serveur Linux (Docker)

**Project Type**: application web (monorepo `uafricas_backend/` + `uafricas_frontend/`)

**Performance Goals**: scène 1 visible en moins de 8 s en 3G, scènes suivantes en moins de 5 s (SC-002) ; 450 Ko par scène hors audio, 1,5 Mo par fragment audio

**Constraints**:
- rien qui trahisse une réponse avant le geste (suite de pari, position de détail) ;
- 0 point d'engagement (H2) ;
- aucune tâche de fond ;
- clavier et lecteur d'écran ;
- `prefers-reduced-motion` ;
- direction « Carnet de route » (`DESIGN.md`) sur toutes les pages de jeu.

**Scale/Scope**: 3 contes au lancement, quelques dizaines à terme ; une dizaine de personnages ; même volume de joueurs que les autres activités

## Constitution Check

*GATE : passé avant la Phase 0, revérifié après la Phase 1.*

| Principe | Statut | Comment |
|---|---|---|
| I. Français d'abord | ✅ | Tables, colonnes, routes, code et interface en français ; fichiers sans accent (`jeu_conte.rs`, `52_jeu_contes.sql`, `medias-contes/`) |
| II. Monorepo cohérent | ✅ | Contrat unique ([contracts/api.md](contracts/api.md)) ; DTO Rust et types TS alignés sur lui |
| III. SQL source de vérité | ✅ | Migration d'abord ; invariants en CHECK (provenance hors brouillon, une vraie suite, un pari par scène, licences fermées, consentement) ; servabilité calculée par fonction SQL |
| IV. Sécurité par défaut | ✅ | Secrets (suite, position) jamais servis avant le geste ; réencodage de tout média, métadonnées retirées, noms opaques, SVG refusé ; permissions `jeu.gerer` et `conte.relire` ; auteur ≠ relecteur en production |
| V. Simplicité (YAGNI) | ✅ | Pas de moteur 2D, pas de versionnement, pas de minutage audio, pas de parcours abstrait commun aux visites ; tout gain par `crediter`, tout quiz par le moteur existant |
| VI. Tailwind v4 / daisyUI admin | ✅ | Pages `/activites/contes/**` et `components/jeu/conte/*` en Tailwind pur avec `af-carnet` ; éditeur et relecture en daisyUI sous `/admin/` |
| VII. Audit & traçabilité | ✅ | `audit::log_action` sur les 9 codes du [data-model](data-model.md) ; journal de relecture non modifiable |

**Revérification après la Phase 1** : le modèle n'ajoute aucune table hors du schéma `jeu`, aucune dépendance, aucune tâche de fond. ✅ Aucune violation, donc pas de tableau de complexité.

## Project Structure

### Documentation (this feature)

```text
specs/027-contes-du-terroir/
├── spec.md
├── plan.md              # ce fichier
├── research.md          # R1–R12
├── data-model.md        # migration 52, états, gardes, codes d'audit
├── quickstart.md        # 36 scénarios de recette
├── contracts/api.md     # routes publiques, membre, admin, relecture
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks (pas encore créé)
```

### Source Code (repository root)

```text
uafricas_backend/
├── doc/bd/schemas/52_jeu_contes.sql                 # nouveau
├── doc/bd/seeds/018_jeu_contes.{sh,sql}             # nouveaux (le .sql est généré)
├── doc/bd/seeds/outils/generer_018_contes.py        # nouveau
├── doc/bd/seeds/outils/contes_contenu.json          # nouveau : textes réécrits, provenance, sources
└── src/
    ├── models/jeu_conte.rs                          # nouveau : lignes et DTO publics/membre
    ├── models/admin/jeu_conte.rs                    # nouveau : DTO d'édition et de relecture
    ├── services/jeu_conte.rs                        # nouveau : lecture, pari, visée, franchir, terminer, carnet, veillée
    ├── services/jeu_conte_relecture.rs              # nouveau : gardes de soumission, empreinte, approbation, publication, retrait
    ├── services/jeu_derivation.rs                   # + 4 formes `conte_*` (R3)
    ├── services/image_validation.rs                 # + couche avec transparence (WebP sans perte), silhouette
    ├── handlers/jeu_conte.rs                        # nouveau : routes publiques et membre
    ├── handlers/admin/jeu_conte.rs                  # nouveau : éditeur, médias, répertoire, relecture, signalements
    ├── handlers/admin/jeu.rs                        # règles : prime_conte, prime_etoile_conte (après la 024)
    └── routes.rs                                    # déclaration (littéraux avant `{id}`)

uafricas_frontend/
├── public/medias-contes/                            # nouveau : catalogue.json, LICENCES.md, médias du seed
└── app/
    ├── composables/useContes.ts                     # nouveau
    ├── composables/useAdminContes.ts                # nouveau
    ├── components/jeu/conte/                        # nouveau
    │   ├── SceneConte.vue                           #   décor en couches, défilement, personnages, visée
    │   ├── NarrationConte.vue                       #   fragments, voix, sous-titres, langue d'origine
    │   ├── FichePersonnage.vue
    │   ├── PariSuite.vue
    │   ├── SavezVous.vue
    │   ├── ProvenanceConte.vue
    │   ├── VariantesConte.vue                       #   liste + CarteAfriqueValeurs
    │   ├── BilanConte.vue
    │   └── CarnetContes.vue
    ├── components/admin/contes/                     # nouveau (daisyUI)
    │   ├── FormulaireProvenance.vue
    │   ├── EditeurScene.vue                         #   couches, fragments, pari, savez-vous
    │   ├── PlacementScene.vue                       #   clic → personnage ou détail, tolérance
    │   └── RepertoirePersonnages.vue
    ├── pages/activites/contes/index.vue             # carte + liste + filtres
    ├── pages/activites/contes/[slug].vue            # présentation, lecture (africans-jeu), veillée
    ├── pages/admin/activites/contes/index.vue
    ├── pages/admin/activites/contes/[id].vue
    ├── pages/admin/activites/contes/relecture.vue
    ├── pages/admin/activites/signalements.vue       # + section contes
    └── pages/mon-compte/activites.vue               # + CarnetContes
```

**Structure Decision**: application web du monorepo, un fichier par domaine côté backend (`jeu_conte` public et membre, `admin/jeu_conte`), composants groupés par fonctionnalité sous `components/jeu/conte/` et `components/admin/contes/`. La relecture a son propre service, parce que ses gardes (empreinte, auteur ≠ relecteur, servabilité) sont partagées par l'éditeur, la relecture et la lecture membre.

## Ordre de réalisation proposé

1. **Socle** : migration 52, modèles, `empreinte_conte` / `conte_servable`, branche `v_source`, module `contes`.
2. **US1 + US2 (P1)** :
   - service et routes membre et publiques ;
   - pages liste, présentation, lecture et veillée ;
   - composants de scène ;
   - un conte semé à la main pour démontrer, avant l'éditeur.
3. **Dérivation** : les 4 formes ; écran de revue inchangé.
4. **US3 (P2)** :
   - éditeur, médias, répertoire ;
   - soumission, relecture, publication, retrait ;
   - signalements.
5. **US4 (P3)** : carnet, variantes sur la carte, veillée d'un conte terminé.
6. **Contenu** : JSON des 3 contes réécrits et sourcés, générateur, seed 018, médias provisoires ou commandés.
7. **Finitions** :
   - accessibilité, mesure 3G ;
   - `CLAUDE.md` (index, composables, seed) ;
   - recette du quickstart dans `recette.md`.

## Risques et dépendances

| Risque | Effet | Parade |
|---|---|---|
| Illustrations et voix non commandées à temps | Contes semés sans décor définitif | Décors et silhouettes provisoires générés pour UAfricas (research R12), remplaçables sans toucher à l'empreinte de relecture |
| Relecteurs non désignés par le client | Aucun conte publiable en production | Décision à obtenir avant la mise en ligne ; en local, `CONTE_AUTO_RELECTURE` |
| `handlers/admin/jeu.rs` en cours de modification par la 024 (comme la tâche T008 reportée de la 023) | Conflit sur l'écran des règles | Exposer les deux primes après la fusion de la 024 ; le service lit déjà `jeu.regles` |
| Numéro de migration 51 réservé par la 026 non livrée | Trou dans la numérotation si la 026 est abandonnée | Sans effet : chaque migration est autonome et idempotente |
| Sessions parallèles dans le même dossier | Commit sur la mauvaise branche (déjà arrivé le 2026-12-03) | Travailler la 027 dans un worktree `.claude/worktrees/027-contes-du-terroir` |
