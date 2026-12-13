# Implementation Plan: Les Découvertes

**Branch**: `028-decouvertes` (travail poursuivi sur la branche courante) | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

Un atelier de dix découvertes africaines sourcées. Deux tables (`jeu.decouverte`, `jeu.etape_decouverte`), un rattachement `jeu.epreuve.decouverte_id`, un module `decouvertes` et un cadre de partie `decouverte` ajouté sans écraser la liste en place. Trois routes publiques/membre (`handlers/jeu_decouverte.rs`). Front : l'atelier `/activites/decouvertes` (gabarit `africans`), l'écran d'une découverte `/activites/decouvertes/[slug]` (gabarit `africans-jeu`) avec un schéma SVG à états que l'on fait avancer, puis l'épreuve sur l'écran de partie existant. Contenu : seed 019 généré depuis un JSON vérifié (voir [research.md](research.md) R5), dix SVG dessinés pour la plateforme.

## Technical Context

**Language/Version**: Rust 2024 · TypeScript 5 / Nuxt 4
**Primary Dependencies**: aucune nouvelle
**Storage**: PostgreSQL 16, schéma `jeu` (migration 53) ; SVG statiques sous `public/images/jeu/decouvertes/`
**Testing**: `cargo test` (aucune règle pure nouvelle hors SQL), recette [quickstart.md](quickstart.md), rendu 375/1440 px, audit `africans-interface`
**Constraints**: aucune affirmation non sourcée ; auteur révélé à la dernière étape ; `prefers-reduced-motion` ; 375 px sans défilement horizontal
**Scale/Scope**: 10 découvertes, 47 étapes, 30 épreuves

## Constitution Check

| Principe | État |
|---|---|
| I. Français d'abord — code et UI en français, fichiers `[a-z0-9_-]` | ✅ |
| II. Monorepo — handler/modèle par domaine, composable `useAtelierDecouvertes` | ✅ |
| III. SQL source de vérité — tables et CHECK dans la migration | ✅ |
| IV. Sécurité — SVG statiques du dépôt seulement, épreuves par le moteur (anti-fuite) | ✅ |
| V. Simplicité — aucun écran de partie neuf, aucune table de progression | ✅ |
| VI. Tailwind pur sur les pages publiques | ✅ |
| VII. Audit — contenu semé ; pas de mutation admin nouvelle | ✅ |

## Project Structure

```text
uafricas_backend/
├── doc/bd/schemas/53_jeu_decouvertes.sql
├── doc/bd/seeds/019_jeu_decouvertes.sql                 # généré
├── doc/bd/seeds/outils/{decouvertes.json,generer_019_decouvertes.py}
└── src/{models/jeu_decouverte.rs, handlers/jeu_decouverte.rs, services/jeu.rs (cadre), routes.rs}

uafricas_frontend/
├── public/images/jeu/decouvertes/*.svg                  # 10 schémas
└── app/{composables/useAtelierDecouvertes.ts, components/jeu/decouverte/SchemaEtapes.vue,
        pages/activites/decouvertes/{index,[slug]}.vue, pages/activites/partie/[id].vue (retour)}
```

## Complexity Tracking

Aucune.
