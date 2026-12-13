# API Contracts: Le Tour d'Afrique en voyage

Toutes les réponses suivent l'enveloppe `ApiResponse<T>` : `{ success, data, error }`. Préfixe `/api`.

## Routes membre (`/api/jeu`)

### `GET /jeu/tour` — plateau (existant, enrichi)

Visiteur accepté (plateau sans progression, comme aujourd'hui). Ajouts :

```jsonc
{
  "depart": "sn",
  "pion": "ml",                 // NOUVEAU : dernier pays réussi (R3), sinon départ
  "pays": [
    {
      "iso": "ml", "pays_id": "…", "nom": "Mali",
      "etat": "reussi",           // reussi | ouvert | bientot | voile (inchangé)
      "etoiles": 2,
      "epreuves_disponibles": 23,
      "tampon_at": "2026-12-01T10:12:00Z", // NOUVEAU : premiere_reussite_at si réussi, sinon null
      "a_decor": true             // NOUVEAU : décor publié (sert à précharger la photo)
    }
  ],
  "compteurs": { "reussis": 12, "etoiles": 31, "total": 55 }
}
```

### `GET /jeu/tour/decors/{iso}` — décor d'arrivée (nouveau)

Visiteur accepté. Décor **publié** du pays, replis appliqués. **Jamais** de souvenirs ni de langue du salut (R1).

```jsonc
{
  "iso": "ml",
  "nom": "Mali",
  "photo": { "url": "/medias-jeu/sites/ml-mosquee-djenne.jpg", "alternative": "…", "credit": "Auteur · CC BY-SA 4.0", "source_url": "https://…" },
  // ou, en repli : "photo": null, "drapeau_url": "/medias-jeu/drapeaux/ml.svg"
  "drapeau_url": "/medias-jeu/drapeaux/ml.svg",
  "son": { "url": "/medias-jeu/sons/ambiance-marche-diafarabe.m4a", "credit": "…", "source_url": "…" }, // ou null
  "salut": { "texte": "I ni ce !", "traduction": "Bonjour !" },  // repli : { "texte": "Bienvenue !", "traduction": null }
  "habitants": [
    { "rang": 1, "nom": "Awa, marchande", "illustration_url": "/images/jeu/habitants/marchande.svg", "alternative": "…", "credit": "Équipe UAfricas" },
    { "rang": 2, "…": "…" },
    { "rang": 3, "…": "…" }
  ],
  "souvenirs_a_gagner": 3        // nombre seulement, pour dessiner les paquets
}
```

Erreurs : `404` si l'ISO n'est pas un pays de la carte.

### `GET /jeu/tour/carnet` — passeport et sac (nouveau)

Membre connecté (`401` sinon).

```jsonc
{
  "passeport": [
    { "iso": "sn", "nom": "Sénégal", "tampon_at": "2026-11-28T…", "etoiles": 3 }
  ],
  "sac": [
    {
      "iso": "sn", "nom": "Sénégal",
      "souvenirs": [
        { "rang": 1, "nom": "Thiéboudienne", "image_url": "/medias-jeu/culture/thieboudienne.jpg", "alternative": "…", "credit": "…", "source_url": "…" }
      ],
      "a_gagner": 0             // rangs du décor non encore gagnés
    }
  ]
}
```

### `POST /jeu/tour/etapes` — lancer une étape (existant, inchangé à l'appel)

Changement interne : le tirage écarte les épreuves du site rattaché à la photo du décor publié (R1).

### Bilan d'étape (existant, enrichi)

Le bilan est renvoyé par les routes de partie existantes une fois la partie terminée (`partie.etape`). Ajouts :

```jsonc
"etape": {
  "pays_id": "…", "iso": "ml", "nom": "Mali",
  "etoiles": 2, "meilleures_etoiles": 2, "prime": 40, "pays_ouverts": ["ne", "bf"],
  "tampon_at": "2026-12-03T…",           // NOUVEAU : null si aucune étoile
  "premier_tampon": true,                // NOUVEAU : cette partie a posé le tampon
  "souvenirs_gagnes": [ { "rang": 1, "nom": "…", "image_url": "…", "alternative": "…", "credit": "…" } ], // NOUVEAU
  "salut_langue": "bambara"             // NOUVEAU : révélée ici seulement
}
```

## Routes admin (`/api/admin/jeu`, `AdminUtilisateur`)

| Méthode | Route | Rôle | Audit |
|---|---|---|---|
| GET | `/tour/decors` | 55 pays avec état (`absent`/`partiel`/`complet`, `brouillon`/`publie`) et éléments manquants | — |
| GET | `/tour/decors/{pays_id}` | décor complet (souvenirs et langue compris) pour édition | — |
| PUT | `/tour/decors/{pays_id}` | crée ou remplace le décor (champs texte, URL de médias choisis, habitants par rang, souvenirs par rang) ; reste en `brouillon` si déjà brouillon | `decor_tour_modifie` |
| POST | `/tour/decors/{pays_id}/photo` | multipart : image réencodée JPEG ≤ 1600 px sans métadonnées → `/uploads/jeu/decors/<uuid>.jpg` ; renvoie l'URL | `decor_tour_photo` |
| POST | `/tour/decors/{pays_id}/publier` | `400` si un crédit manque | `decor_tour_publie` |
| POST | `/tour/decors/{pays_id}/depublier` | repasse en `brouillon` | `decor_tour_depublie` |
| DELETE | `/tour/decors/{pays_id}` | suppression douce | `decor_tour_supprime` |
| GET | `/habitants` | liste des habitants actifs | — |
| POST | `/habitants` | multipart (PNG/JPEG/WebP réencodé) + nom, alternative, crédit | `habitant_cree` |
| PUT | `/habitants/{id}` | nom, alternative, crédit | `habitant_modifie` |
| DELETE | `/habitants/{id}` | suppression douce ; `409` si c'est le générique ou s'il sert un décor publié | `habitant_supprime` |

Validations communes : URL de source en `https://` ; chemins de médias limités à `/medias-jeu/`, `/images/jeu/` et `/uploads/jeu/` ; textes bornés aux longueurs du modèle ; au plus 3 habitants et 3 souvenirs, rangs uniques.
