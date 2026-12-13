# Implementation Plan: Ligues, tournois et Bataille des alliances

**Branch**: `017-ligues-tournois-alliances` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/017-ligues-tournois-alliances/spec.md`

## Summary

Quatre sous-systèmes, livrés par incréments indépendants, dans l'ordre fixé par le porteur du projet.

**1. Ligues et séries**
- Placement paresseux en ligue, greffé sur `crediter`, l'unique chemin des gains de score.
- Classement et zones calculés à la lecture ; résultat figé au placement suivant.
- Série d'activité tenue par une fonction SQL `jeu.noter_activite`, appelée après chaque activité, avec des gels gagnés tous les 7 jours.

**2. Tournois**
- Un MODE du concours de la feature 014 : dépôt, modération, jury, primes et résultats réutilisés.
- Une nouvelle phase `Tableau`, avec des matchs par tour résolus à la lecture sous verrou du concours.
- Une branche « tournoi » dans `etablir_resultats`.

**3. Page Activités**
- Refonte de `/activites`, alimentée par un endpoint `GET /api/jeu/moi/tableau` pour le rail.

**4. Bataille des alliances**
- Alliances, joutes à 3 manches d'horaires dérivés, camp définitif, répliques modérées, voix, versement dans Codimoi, titre « Griot de la semaine ».

**Commun** : trois nouvelles familles de cartes dans le fil du Lot 1.

## Technical Context

**Language/Version** : Rust Edition 2024 · TypeScript 5, Vue 3 SSR, Nuxt 4

**Primary Dependencies** : Actix-Web 4, sqlx, chrono, uuid, serde · Pinia, Tailwind v4, daisyUI (administration seulement). **Aucune dépendance nouvelle.**

**Storage** : PostgreSQL 16, schéma `jeu`, migration `41_jeu_ligues_tournois_alliances.sql` · audio des répliques sous `uploads/jeu/alliances/`

**Testing** : pas d'outillage automatisé ; recette scriptée dans `quickstart.md` (curl et SQL, comptes jetables)

**Target Platform** : serveur Linux en Docker ; navigateurs mobiles et bureau

**Project Type** : application web, monorepo

**Performance Goals** : rail de la page Activités en un seul appel ; tableau d'un tournoi de 32 photos (31 matchs) servi en une requête ; série et placement ajoutent au plus 3 requêtes courtes à un gain

**Constraints** : aucune tâche de fond ; aucun point d'engagement (H2) ; modération avant publication (H3) ; voix des comptes récents écartées ; transitions uniques sous verrou

**Scale/Scope** :
- 7 récits, 44 exigences ;
- environ 12 tables ou colonnes ;
- environ 35 routes (12 publiques ou membres, 23 d'administration) ;
- 3 nouvelles cartes de fil.

## Constitution Check

| Principe | Statut | Justification |
|---|---|---|
| I. Français d'abord | ✅ | `ligue`, `division`, `match_tournoi`, `joute`, `replique`, `noter_activite`, routes et UI en français |
| II. Monorepo cohérent | ✅ | migration, structs et types TS livrés par incrément, dans le même commit |
| III. SQL source de vérité | ✅ | `data-model.md` d'abord ; UUID, TIMESTAMPTZ, `deleted_at` (alliance, joute) ; CHECK VARCHAR selon la convention du schéma `jeu` |
| IV. Sécurité par défaut | ✅ | `garde_joueur` pour toute écriture membre ; `jeu.gerer` pour l'administration ; anonymat des auteurs de tournoi jusqu'aux résultats ; audio contrôlé par signature ; votes idempotents |
| V. Simplicité | ✅ | tournoi = mode du concours, pas un objet parallèle ; série = une fonction SQL, pas un journal ; titres calculés à la lecture ; horaires de manche dérivés, pas stockés |
| VI. Tailwind v4 / daisyUI | ✅ | pages publiques en Tailwind pur ; daisyUI pour l'administration des joutes et la modération des répliques |
| VII. Audit | ✅ | toutes les mutations d'administration journalisées (data-model §6) ; les votes ont leur journal propre |

Re-vérification après conception : aucune violation.

## Project Structure

### Documentation

```text
specs/017-ligues-tournois-alliances/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/api.md
├── checklists/requirements.md
└── tasks.md
```

### Source Code

```text
uafricas_backend/
├── doc/bd/schemas/41_jeu_ligues_tournois_alliances.sql   # NOUVEAU (+ \ir dans schema.sql)
├── src/services/jeu.rs                                   # crediter → placer en ligue ; fin de partie → noter_activite
├── src/services/jeu_ligue.rs                             # NOUVEAU : placer, division, classement, zones, tableau du joueur, titres
├── src/services/jeu_tournoi.rs                           # NOUVEAU : constituer, résoudre les tours, voter, tableau public, résultats
├── src/services/jeu_concours.rs                          # phase Tableau, branche tournoi de etablir_resultats, appel à jeu_tournoi
├── src/models/jeu_concours.rs                            # Phase::Tableau, colonnes du mode
├── src/services/jeu_alliance.rs                          # NOUVEAU : résolution des manches, réplique, voix, griot
├── src/models/jeu_ligue.rs, jeu_alliance.rs              # NOUVEAUX
├── src/handlers/jeu_ligue.rs                             # NOUVEAU : /moi/tableau, /ligues/{id}, titres
├── src/handlers/jeu_alliance.rs                          # NOUVEAU : joutes, répliques, votes, signalements
├── src/handlers/jeu_concours.rs                          # /tableau, /matchs/{id}/voter
├── src/handlers/admin/jeu_alliance.rs                    # NOUVEAU
├── src/handlers/admin/jeu_concours.rs                    # champs du mode tournoi
├── src/services/jeu_fil.rs, models/jeu_bataille.rs       # cartes match_tournoi, joute, resultat_joute
└── src/handlers/{jeu_fil,jeu_concours,jeu_bataille…}.rs  # appels à noter_activite après les votes

uafricas_frontend/app/
├── composables/useLigue.ts, useAlliances.ts, useAdminAlliances.ts   # NOUVEAUX
├── composables/useConcours.ts, useAdminConcours.ts, useJeuFil.ts     # mode tournoi, nouveaux types de cartes
├── components/jeu/{LigueResume,SerieResume,TableauTournoi,MatchTournoi,RepliqueJoute}.vue
├── components/jeu/fil/{CarteMatchTournoiFil,CarteJouteFil}.vue       # + variante resultat_joute dans CarteResultatJeuFil
├── pages/activites/index.vue                                          # REFONTE (US6)
├── pages/activites/ligue.vue                                          # NOUVEAU : ma ligue
├── pages/activites/joutes/{index,[id]}.vue                            # NOUVEAUX
├── pages/activites/concours/[id].vue                                  # vue tableau pour le mode tournoi
├── pages/activites/[module].vue                                       # titres Champion / Légende locale
├── pages/admin/activites/{alliances,joutes,repliques}/…               # NOUVEAUX (daisyUI)
└── pages/admin/activites/concours/…                                   # champs du mode tournoi
```

**Structure Decision** : on prolonge le schéma `jeu` et les conventions des features 013, 014 et 016 : un service par famille, résolu à la lecture, et les cartes du fil centralisées dans `jeu_fil`.

## Ordre de livraison

1. **Socle** : migration 41, `noter_activite`, modèles.
2. **Incrément A** : ligues, séries, titres (US1, US2, US3), puis le rail minimal.
3. **Incrément B** : tournois (US4, US5).
4. **Incrément C** : page Activités (US6).
5. **Incrément D** : Bataille des alliances (US7).
6. Recette complète, puis CLAUDE.md.

Chaque incrément est commité séparément et peut être déployé seul. La migration 41 est déployée en entier dès l'incrément A : elle est additive.

## Complexity Tracking

Aucune violation de la constitution à justifier.
