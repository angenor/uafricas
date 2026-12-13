# Implementation Plan: Le direct — Match en direct et Grand Quiz

**Branch**: `018-direct-match-quiz` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

Deux rendez-vous en direct, sans nouvelle infrastructure temps réel.

**Le déroulé est calculé depuis l'heure du serveur.** Chaque page interroge toutes les 2 à 3 secondes un endpoint d'état très léger :
- pour un **match** : `a_venir`, `en_cours`, `sprint`, puis `termine` ;
- pour un **quiz** : `attente`, `question k`, `revelation k`, puis `termine`.

**Les transitions** (clôture du match, éliminations, fin du quiz) se résolvent à la lecture, sous verrou, comme dans les lots précédents.

**Le format vidéo** réutilise LiveKit avec des jetons scopés : publication pour les deux créateurs, lecture seule pour les autres.

## Technical Context

**Language/Version** : Rust Edition 2024 · TypeScript 5, Nuxt 4

**Primary Dependencies** : Actix-Web 4, sqlx, chrono, `livekit-api` (déjà présent) · `livekit-client` (déjà présent). **Aucune dépendance nouvelle.**

**Storage** : PostgreSQL 16, schéma `jeu`, migration `42_jeu_direct.sql`

**Testing** : recette scriptée dans `quickstart.md` (curl, SQL, horloge décalée par mise à jour des heures de début)

**Performance Goals** :
- état d'un match ou d'un quiz servi en moins de 30 ms (une ou deux requêtes indexées) ;
- moins de 1 Ko par réponse (SC-004) ;
- interrogation toutes les 3 s (match) ou 1 s (quiz, pour la précision du chrono, avec un état encore plus léger).

**Constraints** : bonne réponse jamais exposée avant la fin de la question ; idempotence des voix et des réponses ; aucune tâche de fond.

## Décisions de conception

### R1. Temps réel par interrogation

`GET …/etat` est public, sans N+1, et ne renvoie que des compteurs et des horaires. Le client calcule localement le chrono restant à partir d'un `serveur_maintenant` renvoyé à chaque réponse, ce qui gomme les dérives d'horloge.

**Écartée** : une connexion SSE par spectateur. Le registre SSE de la messagerie est indexé par membre ; il ne sert pas des milliers de visiteurs anonymes et ne résiste pas aux coupures mobiles.

### R2. Points du match

`jeu.voix_direct` : une voix par membre et par match (clé primaire), `points` égal à 1 ou 2 (sprint), `comptee`. Les totaux sont dénormalisés sur le match (`points_a`, `points_b`, `soutiens_a`, `soutiens_b`) et mis à jour dans la transaction de la voix.

Les cadeaux s'ajouteront plus tard dans une table `soutien_direct`, qui alimentera les mêmes totaux (FR-007).

### R3. Clôture du match

La clôture se fait à la première lecture après `debut + duree`, sous `FOR UPDATE` de la ligne du match. Elle fixe `vainqueur` (`a`, `b` ou NULL pour un nul) et `close_at`.

### R4. Calendrier du quiz

Avec `D` = durée d'une question, `P` = pause et `T0` = début :
- la question k occupe `[T0 + (k−1)(D+P), T0 + (k−1)(D+P) + D)` ;
- la révélation k occupe les P secondes suivantes ;
- la fin du quiz tombe à `T0 + N(D+P)`.

### R5. Éliminations paresseuses

À toute lecture (état, réponse), sous `FOR UPDATE` de la ligne du quiz, pour chaque question k close et non encore traitée (`quiz.derniere_traitee < k`) :
- tout participant en jeu sans réponse correcte à k est éliminé à k (`elimine_a = k`) ;
- puis `derniere_traitee` passe à k.

**Épreuve neutralisée** (retirée entre le tirage et son passage) : personne n'est éliminé à cette question.

À la fin, les vainqueurs sont les participants non éliminés ; à défaut, ceux dont `elimine_a` est le plus élevé.

### R6. Réponse au quiz

`POST …/repondre {numero, proposition}` :
- refusé si la question k n'est pas ouverte : `maintenant ∉ [debut_k, fin_k + 2 s]` ;
- refusé si le joueur n'est pas inscrit ou est déjà éliminé ;
- idempotent : clé primaire `(quiz_id, uid, numero)`.

Une mauvaise réponse élimine immédiatement (`elimine_a = k`).

Une bonne réponse donne du score de jeu par `crediter` (origine `quiz` ajoutée au CHECK, clé `quiz:{quiz_id}:{uid}:{k}`).

La correction compare `proposition` à `epreuve.bonne_reponse`. Les propositions sont servies dans l'ordre stocké, identique pour tous, qui ne trahit rien : une épreuve à choix a ses propositions mélangées à la création.

### R7. Tirage des questions

À la publication, `epreuve_ids` reçoit N épreuves tirées au hasard parmi `SERVABLE_SQL` avec `type_reponse = 'choix'`, dans les modules choisis, avec au plus `ceil(N / nombre de modules) + 2` épreuves par module pour garder la variété. Le tirage est refusé s'il en manque.

### R8. Vidéo

Salle LiveKit `jeu-direct-{id}`.

`GET …/jeton` (membre) :
- **créateur désigné**, entre 15 minutes avant le début et la fin : `can_publish`, `can_subscribe` ;
- **autre membre connecté**, pendant le match : `can_subscribe` seul ;
- **visiteur** : pas de vidéo, score seul.

**Modération** : coupure du micro et exclusion par l'administration, via `livekit_moderation`.

## Constitution Check

| Principe | Statut |
|---|---|
| I. Français d'abord | ✅ |
| II. Monorepo cohérent | ✅ |
| III. SQL source de vérité | ✅ (migration 42) |
| IV. Sécurité | ✅ (`garde_joueur` ; correction côté serveur ; jetons LiveKit scopés ; `jeu.gerer` pour l'administration) |
| V. Simplicité | ✅ (interrogation périodique plutôt qu'un bus temps réel) |
| VI. Tailwind / daisyUI | ✅ |
| VII. Audit | ✅ |

## Structure

```text
uafricas_backend/
├── doc/bd/schemas/42_jeu_direct.sql
├── src/models/jeu_direct.rs
├── src/services/jeu_direct.rs              # match : état, voix, clôture ; quiz : tirage, calendrier, éliminations, réponse, état
├── src/handlers/jeu_direct.rs              # public, membre et jeton LiveKit
├── src/handlers/admin/jeu_direct.rs        # programmation, publication, annulation, modération vidéo
├── src/services/jeu_fil.rs                 # cartes match_direct, grand_quiz
└── src/routes.rs
uafricas_frontend/app/
├── composables/useDirect.ts, useAdminDirect.ts
├── components/jeu/{BarreScoreDirect,VideoDirect,QuestionQuiz}.vue
├── components/jeu/fil/CarteDirectFil.vue   # match ou quiz : annonce, en cours, résultat
├── pages/activites/directs/[id].vue        # match en direct
├── pages/activites/quiz/[id].vue           # Grand Quiz
├── pages/activites/index.vue               # « En ce moment » en tête
└── pages/admin/activites/{directs,quiz}/…
```

## Ordre de livraison

1. Migration 42 et modèles.
2. Match sans vidéo : service, routes, page et carte (US1, US4).
3. Grand Quiz (US2, US4).
4. Administration (US5).
5. Vidéo (US3).
6. Recette et CLAUDE.md.
