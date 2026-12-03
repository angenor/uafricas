# Contrats d'API — 026 Quatre regards, un mot

Enveloppe habituelle `ApiResponse<T>` (`success`, `data`, `error`). Seules les différences avec l'existant sont décrites.

## Membre

### Épreuve servie (`GET /api/jeu/parties/{id}`, `POST …/suivante`, défis, duels, étapes du Tour)

`EpreuveServie` pour `type_reponse = "mot"` :

```json
{
  "id": "…",
  "type_reponse": "mot",
  "enonce": "Qu'ont-ils en commun ?",
  "media_type": null,
  "media_url": null,
  "difficulte": 2,
  "propositions": [{ "cle": 1, "texte": "O" }, { "cle": 2, "texte": "B" }, "…"],
  "appariements": null,
  "photos": [{ "url": "/uploads/jeu/images/3f0c….jpg", "alternative": "Une grande mosquée aux murs ocre hérissés de poutres" }, "… ×4"],
  "nb_lettres": 5,
  "indices": { "lettres": [], "intrus": [], "cout_pct": 0, "disponibles": true }
}
```

- `propositions` = la réserve, **dans l'ordre stocké** (jamais remélangée).
- `indices` : état des indices déjà achetés pour ce rang (présent seulement pour `mot`). `disponibles = false` en duel.
- Jamais présents avant la réponse : `mot`, `solution`, crédits, langue, traduction.

### `POST /api/jeu/parties/{id}/repondre`

Corps : `{ "rang": 3, "lettres": [2, 9, 4, 11, 1] }` — clés de la réserve dans l'ordre des cases. `{ "rang": 3 }` seul : temps écoulé.

Refus `400` (rien n'est enregistré) : clé inconnue, clé répétée, nombre de clés ≠ `nb_lettres`, forme d'une autre réponse (`cle`, `ordre`…).

### `POST /api/jeu/parties/{id}/indices` (nouvelle)

Corps : `{ "rang": 3, "nature": "lettre" | "intrus" }`.

Réponse `200` : l'état des indices du rang, et le score encore possible.

```json
{
  "lettres": [{ "position": 1, "cle": 2 }],
  "intrus": [3, 7, 12, 15],
  "cout_pct": 55,
  "score_possible": 9
}
```

| Code | Cas |
|---|---|
| `404` | Partie inconnue ou d'un autre membre |
| `409` | Partie terminée ; rang qui n'est pas l'épreuve affichée ; temps écoulé ; cadre `duel` ; plafond atteint (2 lettres, 1 retrait d'intrus) |
| `400` | Épreuve d'un autre type ; `nature` inconnue |

Idempotence : la clé `(partie, rang, nature)` et le plafond font qu'un rejeu renvoie l'état sans facturer deux fois ; un deuxième achat de « lettre » est un achat distinct, volontaire.

### Correction (réponse de `…/repondre`, relecture de la partie)

Pour `mot`, en plus de l'existant :

```json
{
  "type_reponse": "mot",
  "mot": "Banco",
  "mot_langue": null,
  "mot_traduction": null,
  "solution": [2, 9, 4, 11, 1],
  "jouee": { "lettres": [2, 9, 4, 11, 1] },
  "credits_photos": [{ "credit": "BluesyPete · CC BY-SA 3.0", "source": "https://commons.wikimedia.org/…" }, "… ×4"],
  "explication": "Les quatre bâtiments sont en banco, la terre crue…",
  "lien": "/opportunite-afrique/…",
  "score_gagne": 9
}
```

## Administration

### `POST /api/admin/jeu/epreuves` et `PUT /api/admin/jeu/epreuves/{id}`

`EpreuveRequest` pour `type_reponse = "mot"` :

```json
{
  "type_reponse": "mot",
  "module": "regards",
  "mot": "Banco",
  "mot_langue": null,
  "mot_traduction": null,
  "intrus": 4,
  "photos": [
    { "url": "/uploads/jeu/images/….jpg", "alternative": "…", "credit": "Auteur · licence", "source": "https://…" }
  ],
  "explication": "…",
  "difficulte": 2,
  "theme": "architecture",
  "pays_iso": "ml",
  "type_source": "fiche_pays",
  "source_id": "…"
}
```

- Le serveur calcule la réserve (lettres + `intrus` lettres tirées, mélangées) et `solution`. Le client ne les envoie pas.
- `PUT` : si `mot`, `intrus` ou une photo change, la réserve est recalculée, `mot_absent_confirme` repasse à `false` et une épreuve `jouable` passe `a_revoir`.
- Photos déposées par `POST /api/admin/jeu/medias` (existant : `type = image`, ré-encodée sans métadonnées, nom opaque).

### `POST /api/admin/jeu/epreuves/{id}/publier`

Pour `mot`, corps `{ "mot_absent_confirme": true }` obligatoire ; sans lui, `400` « Confirmez qu'aucune photo ne montre le mot écrit ».

### `GET /api/admin/jeu/epreuves/{id}`

Renvoie aussi `mot`, `mot_langue`, `mot_traduction`, `photos` (avec crédits), `propositions`, `solution`, `mot_absent_confirme` : l'aperçu joueur se construit côté admin à partir de ces champs.
