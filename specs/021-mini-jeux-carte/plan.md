# Implementation Plan: Mini-jeux de carte

**Branch**: `021-mini-jeux-carte` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

Trois mini-jeux, dans l'ordre décidé : **A** Silhouette, **B** Pays mystère, **C** Puzzle. Une migration additive, `45_jeu_mini_jeux.sql`. Les deux premiers passent par le moteur de partie (correction serveur, découverte, multiplicateur de la Journée) ; le puzzle a son propre petit cycle, sans score par pièce.

## Technical Context

Rust Edition 2024 (Actix, sqlx) · Nuxt 4. Aucune dépendance nouvelle : la crate `image` (déjà là) rastérise les silhouettes.

## Décisions de conception

### R1. Silhouette : une image rastérisée par le serveur

Les contours des 55 pays sont recopiés de `@svg-maps/world` (CC BY 4.0) dans `B/src/constants/contours_afrique.json`. Ils n'emploient que `m`, des coordonnées relatives implicites et `z` : un analyseur de 40 lignes suffit. `services/silhouette.rs` remplit les polygones (règle pair-impair, suréchantillonnage ×4), les centre dans une image 256 × 256 et l'écrit en PNG sous `uploads/jeu/images/<uuid>.png`.

Une image PNG ne contient ni le nom ni les coordonnées : contrairement à un tracé SVG, elle ne se compare pas à la carte par simple recherche de texte (SC-003). Les îles minuscules restent lisibles, puisque chaque silhouette est cadrée sur son propre pays.

Forme `silhouette` : module `afripulse`, type `choix`, source `fiche_pays`, média `image`, mauvaises réponses tirées parmi les pays d'Afrique. Dans « Pose le pays », l'indice `silhouette` tire ces épreuves ; le filtre de zone passe par `COALESCE(e.reponse_pays_id, e.pays_id)`.

### R2. Pays mystère : des essais avant la réponse

- Forme `mystere` : type `carte`, énoncé neutre (« Trouvez le pays mystère »), `reponse_pays_id` = le pays, et dans `valeurs` les indices progressifs : la région, la langue officielle, la monnaie, l'initiale de la capitale. `valeurs` n'est jamais servie avant la réponse.
- Cadre `mystere` sur `jeu.partie` (avec `zone`). Une série compte 5 pays.
- `POST /api/jeu/parties/{id}/essai { rang, pays }` : sous le verrou de la partie, un essai faux est journalisé dans `jeu.essai_mystere` et renvoie la distance, la direction, le sens et l'indice suivant. Un essai juste, ou le 6e faux, passe par `inscrire_reponse` (la réponse ordinaire) et renvoie la correction.
- `/repondre` est refusé en 409 pour ce cadre : sinon, on contournerait les essais.
- Le délai d'une épreuve `mystere` est de 120 s. Il est fixé dans `delai_ms`, puisque l'épreuve porte sa forme.
- Score dans `inscrire_reponse` : 4, 2 ou 1 selon le nombre d'essais journalisés, multiplié par la Journée, avec la clé de découverte.
- Distances : grand cercle entre capitales. `shared.pays.latitude` et `longitude` existent mais sont vides ; la migration les remplit pour les 55 pays, seulement là où elles sont NULL.

### R3. Puzzle : un cycle à part, borné

- `POST /api/jeu/puzzle/parties { zone }` crée `jeu.puzzle_partie` (`debut_at` = NOW()).
- `POST /api/jeu/puzzle/parties/{id}/terminer { erreurs }` : `temps_ms` = NOW() − `debut_at`, mesuré par le serveur.
  - Moins d'une seconde par pièce : partie enregistrée, mais `suspecte`, sans record ni prime.
  - Sinon : record (meilleur temps, puis moins d'erreurs) et prime unique de 10 (`puzzle:{uid}:{zone}`, origine `puzzle`).
  - Puis `noter_activite`.
- Les pièces sont dessinées par le client depuis la carte qu'il a déjà : c'est le jeu, et c'est pourquoi rien ne s'y gagne par pièce.

### R4. Front

- `pose-le-pays.vue` : l'indice `silhouette` affiche l'image et quatre boutons. La carte de la zone reste visible et s'allume à la correction.
- `pays-mystere.vue` : carte de la zone, essais marqués (couleur du chaud au froid), panneau des indices, griot.
- `puzzle.vue` : carte vide de la zone, plateau de pièces (une miniature SVG par pays, cadrée sur sa propre forme), choix d'une pièce puis clic sur la carte, ou liste. Pas de glisser-déposer.
- Trois tuiles de plus dans « Jeux de carte » sur la page Activités.

## Project Structure

```text
uafricas_backend/
├── doc/bd/schemas/45_jeu_mini_jeux.sql
└── src/
    ├── constants/contours_afrique.json      # + mod.rs (include_str!)
    ├── services/silhouette.rs
    ├── services/jeu_mystere.rs              # distance, direction, indices
    ├── services/jeu_derivation.rs           # formes silhouette, mystere
    ├── services/jeu.rs                      # délai, score dégressif, découverte
    ├── services/jeu_pose.rs                 # indice silhouette
    ├── handlers/jeu_mini_jeux.rs            # mystère, puzzle
    └── models/jeu_mini_jeux.rs
uafricas_frontend/app/
├── composables/{usePaysMystere,usePuzzle}.ts
├── pages/activites/{pays-mystere,puzzle}.vue
└── pages/activites/pose-le-pays.vue          # indice silhouette
```
