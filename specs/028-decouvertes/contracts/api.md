# Contrats d'API — 028 Les Découvertes

Enveloppe `ApiResponse<T>`.

## `GET /api/jeu/decouvertes` (public ; jeton facultatif)

```json
[{
  "slug": "os-ishango", "titre": "L'os qui compte", "objet": "Un os gravé de 168 encoches",
  "domaine": "mathematiques", "epoque": "Il y a environ 20 000 ans", "annee_tri": -18000,
  "schema_url": "/images/jeu/decouvertes/os-ishango.svg", "schema_alt": "…",
  "nb_etapes": 5, "epreuves_jouables": 3,
  "comprise": false
}]
```
Triée par `annee_tri`. `comprise` vaut `null` sans jeton. Ni auteur ni pays dans la liste.

## `GET /api/jeu/decouvertes/{slug}` (public)

```json
{
  "slug": "…", "titre": "…", "objet": "…", "accroche": "…", "domaine": "…", "epoque": "…",
  "schema_url": "…", "schema_alt": "…",
  "etapes": [{ "ordre": 1, "titre": "…", "texte": "…", "description_schema": "…" }],
  "revelation": { "auteur": "…", "pays": { "iso": "cd", "nom": "…" }, "texte": "…",
                  "lien_personnalite": "/opportunite-afrique/<fiche>/personnalites/<id>" },
  "sources": [{ "titre": "…", "url": "https://…" }],
  "epreuves_jouables": 3
}
```
`404` si non publiée.

## `POST /api/jeu/decouvertes/{slug}/epreuve` (membre)

Crée une partie de cadre `decouverte` avec toutes les épreuves jouables de la découverte, dans un ordre aléatoire. Réponse : la même `PartieResponse` que `POST /api/jeu/parties`. Le client enchaîne sur `/activites/partie/{id}`.

| Code | Cas |
|---|---|
| `401` | Sans compte |
| `404` | Découverte inconnue ou non publiée |
| `409` | Moins de 2 épreuves jouables |

Une partie de découverte en cours du même membre est close avant d'ouvrir la nouvelle (même règle que la partie libre).
