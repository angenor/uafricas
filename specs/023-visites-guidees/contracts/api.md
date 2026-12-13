# Contrats d'API : visites guidées (023)

Enveloppe habituelle `ApiResponse<T>` : `{ success, data, error }`. Codes : 401 sans compte, 403 tentative d'un autre membre ou rôle admin manquant, 404 visite, arrêt ou point inconnu (ou visite non publiée pour un membre), 409 ordre du parcours non respecté (arrêt non courant, quiz avant les points, visée au-delà de la limite), 400 entrée invalide.

Les quiz se jouent ensuite par les routes **existantes** des parties, sans changement de forme : `POST /api/jeu/parties/{id}/repondre`, `POST …/injouable`. Leur délivrance, elle, passe par la route d'arrêt ci-dessous (research R3).

## Public (visiteur compris)

### `GET /api/jeu/visites?pays=sn&region=ouest&difficulte=2`

Les visites publiées. Filtres facultatifs ; `pays` en ISO2.

```json
{
  "par_pays": { "ET": 1, "SN": 1, "ZA": 1 },
  "visites": [
    { "id": "…", "slug": "lalibela-eglises-taillees", "titre": "Lalibela, les églises taillées dans le roc",
      "accroche": "…", "vignette_url": "/uploads/jeu/visites/….jpg",
      "pays": { "iso": "ET", "nom": "Éthiopie" }, "region": "est",
      "site": { "id": "…", "nom": "Lalibela", "fiche_pays_id": "…" },
      "duree_minutes": 10, "difficulte": 2, "nombre_arrets": 4,
      "mes_etoiles": 2 }
  ]
}
```

`mes_etoiles` : meilleure note du membre connecté, `null` sinon (jamais jouée, ou visiteur).

### `GET /api/jeu/visites/{slug}`

Présentation avant de commencer. **Aucun média d'arrêt, aucun point, aucun crédit** (ils pourraient donner les réponses) : seulement ce qui se montre à l'entrée.

```json
{ "id": "…", "slug": "…", "titre": "…", "accroche": "…", "introduction": "…",
  "vignette_url": "…", "pays": { "iso": "ET", "nom": "Éthiopie" },
  "site": { "id": "…", "nom": "Lalibela", "fiche_pays_id": "…" },
  "duree_minutes": 10, "difficulte": 2, "nombre_arrets": 4, "nombre_quiz": 3,
  "ma_tentative": { "id": "…", "etat": "en_cours", "arrets_franchis": 1 },
  "terminee": false }
```

### `GET /api/jeu/sites/{site_id}/visite`

`{ "slug": "…" }` si une visite publiée est rattachée au site, `null` sinon (bouton « Visiter », FR-023).

## Membre (compte requis)

### `POST /api/jeu/visites/{id}/tentatives`

Reprend la tentative `en_cours` du membre, ou en ouvre une (et sa partie `visite` si la visite a des quiz). 200 dans les deux cas.

Réponse = **état de tentative**, format commun aux routes suivantes :

```json
{
  "tentative_id": "…", "visite_id": "…", "etat": "en_cours", "partie_id": "…",
  "arrets": [ { "id": "…", "ordre": 1, "titre": "L'entrée", "statut": "franchi" },
              { "id": "…", "ordre": 2, "titre": "…", "statut": "courant" },
              { "id": "…", "ordre": 3, "titre": "…", "statut": "a_venir" } ],
  "arret_courant": {
    "id": "…", "ordre": 2, "titre": "…", "narration": "…",
    "nature": "panorama", "media_url": "/uploads/jeu/visites/….jpg",
    "largeur": 4096, "hauteur": 2048, "texte_alternatif": "…",
    "vue_u": 0.42, "vue_v": 0.5,
    "points": [
      { "id": "…", "indice": "Trouvez la croix taillée dans le toit", "obligatoire": true,
        "statut": "a_trouver" },
      { "id": "…", "indice": "…", "obligatoire": false, "statut": "trouve",
        "libelle": "…", "explication": "…", "u": 0.61, "v": 0.38 }
    ],
    "essais_manques": 3, "indice_renforce_dispo": false, "passer_dispo": false,
    "quiz": { "present": true, "servi": false, "repondu": false },
    "resolu": false,
    "credit": null
  }
}
```

- `points[].u/v/libelle/explication` : présents **seulement** si `statut` ∈ (`trouve`, `passe`).
- `credit` : `{ "auteur", "licence_libelle", "source_url" }` **seulement** si `resolu` (research R7).
- `arret_courant` est `null` quand tous les arrêts sont franchis (il reste à terminer).
- La tolérance n'est jamais servie.

### `POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/viser`

Corps : `{ "u": 0.598, "v": 0.402 }` (∈ [0, 1]).

```json
{ "trouve": true, "point": { "id": "…", "libelle": "…", "explication": "…", "u": 0.61, "v": 0.38 },
  "etat": { …état de tentative… } }
```

Visée ratée : `{ "trouve": false, "point": null, "etat": {…} }` (essais manqués + 1). Un seul point peut être trouvé par visée (le plus proche dans sa tolérance). 409 si l'arrêt n'est pas courant ou si les 10 essais sont épuisés sans passer.

### `POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/points/{pid}/passer`

Possible à partir de 10 essais manqués (`passer_dispo`). Le point devient `passe`, sa position et son explication sont servies. Renvoie l'état de tentative.

### `POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/quiz`

Délivre l'épreuve de l'arrêt dans la partie de la tentative (démarre son horloge). 409 si des points obligatoires restent à traiter.

Réponse : `{ "presentation": PresentationAPI, "etat": … }` (`rang`, `sur`, `expire_a`, `maintenant`, `epreuve`). Rappeler la route une fois l'épreuve servie et laissée sans réponse (rechargement) l'enregistre **sans réponse**, comme partout dans le jeu, et répond 409 : recharger ne permet pas de revoir une question. Une épreuve qui n'était plus servable à l'ouverture de la tentative est écartée : l'arrêt est sans quiz pour cette tentative (`quiz.present = false`).

### `POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/franchir`

Exige l'arrêt résolu. Renvoie l'état de tentative, arrêt suivant compris.

### `POST /api/jeu/visites/tentatives/{tid}/terminer`

Exige tous les arrêts franchis. Idempotent : la seconde requête renvoie le même bilan sans recréditer.

```json
{ "etoiles": 2, "bonnes": 5, "comptees": 6,
  "gain": { "prime_completion": 50, "prime_etoiles": 40, "total": 90 },
  "premiere_completion": true, "meilleures_etoiles": 2,
  "credits": [ { "arret": "L'entrée", "auteur": "…", "licence_libelle": "CC BY-SA 3.0", "source_url": "…" } ],
  "site": { "id": "…", "nom": "Lalibela", "fiche_pays_id": "…" } }
```

### `GET /api/jeu/visites/{id}/explorer`

Mode explorateur (FR-021). 403 sans tentative terminée. Tous les arrêts avec média, narration, crédit et **tous** les points (position, libellé, explication). Aucun quiz, aucune écriture.

### `GET /api/jeu/carnet`

```json
{ "tampons": [ { "visite_id": "…", "slug": "…", "titre": "…", "site": "Lalibela",
                 "pays": { "iso": "ET", "nom": "Éthiopie" },
                 "premiere_completion_at": "…", "meilleures_etoiles": 3 } ],
  "total": 1 }
```

## Administration (`AdminUtilisateur`, permission `jeu`)

| Méthode | Route | Effet |
|---|---|---|
| GET | `/api/admin/jeu/visites` | toutes les visites (tous états), avec nombre d'arrêts et alertes de publication |
| POST | `/api/admin/jeu/visites` | crée (brouillon) : `site_touristique_id`, `titre`, `slug?`, `accroche?`, `introduction`, `duree_minutes`, `difficulte` |
| GET | `/api/admin/jeu/visites/{id}` | détail complet : arrêts, points avec positions et tolérances, crédits, épreuve liée |
| PUT | `/api/admin/jeu/visites/{id}` | modifie les champs de la visite |
| DELETE | `/api/admin/jeu/visites/{id}` | suppression douce (brouillon seulement ; une visite publiée se retire) |
| POST | `/api/admin/jeu/visites/{id}/publier` | 400 avec la liste des arrêts fautifs si une garde échoue |
| POST | `/api/admin/jeu/visites/{id}/retirer` | |
| POST | `/api/admin/jeu/visites/medias` | multipart `fichier` + `nature` (`panorama`/`photo`) → `{ media_url, vignette_url, largeur, hauteur }` ; ou JSON `{ "depuis_fiche": "<url d'une image de la fiche>", "nature": "photo" }` (copie réencodée) |
| POST | `/api/admin/jeu/visites/{id}/arrets` | crée un arrêt (média déjà téléversé) |
| PUT | `/api/admin/jeu/visites/{id}/arrets/{arret}` | modifie |
| DELETE | `/api/admin/jeu/visites/{id}/arrets/{arret}` | suppression douce |
| PUT | `/api/admin/jeu/visites/{id}/arrets/ordre` | `{ "ordre": ["arret_id", …] }` |
| POST | `/api/admin/jeu/visites/{id}/arrets/{arret}/points` | `{ libelle, indice, indice_renforce?, explication, u, v, tolerance, obligatoire }` |
| PUT / DELETE | `/api/admin/jeu/visites/{id}/arrets/{arret}/points/{pid}` | |

Toutes les mutations sont journalisées par `audit::log_action` (`VISITE_CREEE`, `VISITE_MODIFIEE`, `VISITE_PUBLIEE`, `VISITE_RETIREE`, `VISITE_SUPPRIMEE`, `ARRET_*`, `POINT_*`, `MEDIA_VISITE_TELEVERSE`) — FR-028.

Erreurs de téléversement (400, message français) : format non autorisé, image illisible, plus de 30 Mo, « un panorama doit être deux fois plus large que haut (reçu 3000 × 2000) ».

## Règles du jeu

`GET/PUT /api/admin/jeu/regles` (existantes) gagnent `prime_visite` et `prime_etoile_visite` (FR-015).
