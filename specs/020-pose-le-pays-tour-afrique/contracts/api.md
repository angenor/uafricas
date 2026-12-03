# Contrats d'API : « Pose le pays » et « Le Tour d'Afrique »

Enveloppe habituelle `ApiResponse<T>` : `{ success, data, error }`. Toutes les routes membre exigent un compte (`garde_joueur`). Codes : 401 sans compte, 404 pays ou zone inconnus, 409 combinaison indisponible ou étape voilée.

Une partie créée ici se joue ensuite par les routes **existantes**, sans changement de forme :
`GET /api/jeu/parties/{id}`, `POST …/suivante`, `POST …/repondre`, `POST …/injouable`.

## Pose le pays

### `GET /api/jeu/pose/combinaisons`

Ce qui est jouable, et les records du membre.

```json
{
  "zones": [
    { "code": "ouest", "libelle": "Afrique de l'Ouest", "pays": ["bj","bf","cv"] }
  ],
  "combinaisons": [
    { "zone": "ouest", "indice": "drapeau", "disponibles": 16,
      "record": { "bonnes": 9, "total": 10, "temps_ms": 48210, "atteint_at": "…" } }
  ]
}
```

`record` est `null` si la combinaison n'a jamais été terminée. Une combinaison avec `disponibles < 3` est servie, et le client la grise.

### `POST /api/jeu/pose/parties`

Corps : `{ "zone": "ouest", "indice": "drapeau" }`

- 201 : la partie, au format de `POST /api/jeu/parties` (cadre `pose`, `zone`, `indice`, `taille` = `min(10, disponibles)`).
- 409 : moins de 3 épreuves disponibles.
- Effet : clôt une éventuelle partie `pose` en cours du membre (l'épreuve affichée compte sans réponse).

### Bilan de fin : extension de `GET /api/jeu/parties/{id}`

Pour une partie `pose` terminée, le bilan existant gagne :

```json
"pose": { "zone": "ouest", "indice": "drapeau", "nouveau_record": true,
          "record": { "bonnes": 10, "total": 10, "temps_ms": 41020 } }
```

La correction de chaque réponse donne déjà le pays attendu et le pays joué (014). Le client s'en sert pour colorer la carte de récapitulatif.

## Le Tour d'Afrique

### `GET /api/jeu/tour`

Écrit le départ à la première lecture (R5), puis renvoie le plateau calculé (R4).

```json
{
  "depart": "sn",
  "pays": [
    { "iso": "sn", "pays_id": "…", "nom": "Sénégal", "etat": "reussi", "etoiles": 2,
      "epreuves_disponibles": 14 },
    { "iso": "gm", "pays_id": "…", "nom": "Gambie", "etat": "ouvert", "etoiles": 0,
      "epreuves_disponibles": 6 },
    { "iso": "cv", "pays_id": "…", "nom": "Cap-Vert", "etat": "bientot", "etoiles": 0,
      "epreuves_disponibles": 2 },
    { "iso": "ml", "pays_id": "…", "nom": "Mali", "etat": "voile", "etoiles": 0,
      "epreuves_disponibles": 9 }
  ],
  "compteurs": { "reussis": 12, "etoiles": 27, "total": 55 }
}
```

`etat` ∈ `voile | ouvert | bientot | reussi`.

### `POST /api/jeu/tour/etapes`

Corps : `{ "pays_id": "…" }`

- 201 : la partie, cadre `etape`, 5 épreuves rattachées au pays, de types variés, les neuves en tête.
- 409 : pays `voile` ou `bientot` (le serveur recalcule le plateau).
- Effet : clôt une éventuelle partie `etape` en cours du membre.

### Bilan de fin : extension de `GET /api/jeu/parties/{id}`

Pour une partie `etape` terminée :

```json
"etape": {
  "pays_id": "…", "iso": "sn",
  "etoiles": 2,                 // de CETTE partie
  "meilleures_etoiles": 3,      // gardées sur l'étape
  "prime": 5,                   // score versé pour des étoiles nouvelles
  "pays_ouverts": ["gm", "ml"]  // ouverts par cette réussite, pour l'animation
}
```

## Administration

### `GET /api/admin/jeu/tour/couverture`

Permission `jeu.gerer`.

```json
{
  "seuil": 5,
  "pays": [
    { "iso": "sn", "nom": "Sénégal", "total": 14,
      "par_type": { "choix": 8, "carte": 4, "ordre": 1, "paires": 1 },
      "statut": "pret" }
  ],
  "resume": { "prets": 41, "bientot": 14 }
}
```

### Règles : extension de `GET/PUT /api/admin/jeu/regles`

Champs `prime_etoile_tour` (0–100) et `pays_depart_tour_id` (un pays de la carte). Ces champs sont audités comme les autres règles.

### Dérivation : sans route nouvelle

Les formes `carte_nom` et `carte_drapeau` apparaissent dans le catalogue servi par la dérivation existante et se lancent comme les autres.
