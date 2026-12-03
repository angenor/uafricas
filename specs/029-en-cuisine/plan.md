# Implementation Plan: En cuisine

**Branch**: `029-en-cuisine` (branche courante) | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary
Un plat = une recette publiée des fiches pays mise en jeu. Migration `54_jeu_cuisine.sql` : `jeu.ingredient` (région d'origine + phrase), `jeu.plat` (recette, accroche, état), `jeu.plat_ingredient` (rôle `cle` ou `intrus`), module `cuisine`, cadre `cuisine` ajouté sans écraser la liste. Routes `GET /api/jeu/cuisine`, `GET /api/jeu/cuisine/{slug}`, `POST /api/jeu/cuisine/{slug}/epreuve` (`handlers/jeu_cuisine.rs`). Front : `/activites/cuisine` (gabarit `africans`), `/activites/cuisine/[slug]` (gabarit `africans-jeu`, trois temps : marché → fourneaux → à table, puis épreuve). Seed 020 généré depuis `seeds/outils/cuisine.json` et les recettes du seed 016.

## Technical Context
Rust 2024 / Actix · Nuxt 4 · PostgreSQL 16 · aucune dépendance nouvelle. Tests : recette [quickstart](#quickstart), audit `africans-interface`, rendu 375/1440 px.

## Constitution Check
I à VII : ✅ (français, un handler/modèle par domaine, SQL source de vérité, épreuves par le moteur, aucune table de progression, Tailwind pur, contenu semé). Aucune violation.

## Data model
| Table | Colonnes clés | Règles |
|---|---|---|
| `jeu.ingredient` | `slug` UNIQUE, `nom`, `region` (`afrique`, `ameriques`, `asie`, `proche_orient`, `europe`, `local`), `origine` (phrase) | slug `^[a-z0-9-]+$` |
| `jeu.plat` | `slug` UNIQUE, `recette_id` UNIQUE FK `country_profile.recette_culinaire`, `accroche`, `etat` (`brouillon`, `publie`, `retire`) | |
| `jeu.plat_ingredient` | (`plat_id`, `ingredient_id`) PK, `role` (`cle`, `intrus`) | 4–6 clés, 4 intrus (vérifié par le générateur) |
| `jeu.partie.cadre` | + `cuisine` | bloc `DO` |

Dérivé : épreuves jouables (`SERVABLE_SQL AND module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = recette`), « maîtrisé » (toutes réussies au moins une fois).

## Contrat
- `GET /api/jeu/cuisine` (public, jeton facultatif) → `[{ slug, titre, pays: {iso, nom}, photo, accroche, epreuves_jouables, maitrise }]`.
- `GET /api/jeu/cuisine/{slug}` (public) → `{ slug, titre, pays, accroche, photo, credit_photo, source_photo, histoire, etapes[], lien_recette, etal: [{ slug, nom, region, origine, dans_le_plat }], epreuves_jouables }`. `etal` mélangé à chaque lecture.
- `POST /api/jeu/cuisine/{slug}/epreuve` (membre) → `PartieResponse` ; `401` sans compte, `404` inconnu, `409` moins de 2 épreuves.

## Quickstart
```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/54_jeu_cuisine.sql
```
```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/seeds/020_jeu_cuisine.sql
```
1. Rejouer migration et seed : 6 plats, 23 ingrédients, 18 épreuves `jouable`, rien de plus ; `ck_partie_cadre` contient `cuisine` et les valeurs d'avant.
2. `/activites/cuisine` : 6 plats, sans compte.
3. Un plat : marché (panier faux puis juste, origines, récapitulatif), étapes, histoire avec photo créditée et lien vers la recette.
4. Épreuve : partie de 3 épreuves ; rejouée : aucun score.
5. « Maîtrisé » et compteur après 3 bonnes réponses ; « Marché fait » après un marché juste.
6. 375 et 1 440 px sans défilement horizontal.
