# Contrats d'API : le jeu entre dans le fil (016)

Toutes les réponses suivent `ApiResponse<T>` (`{ success, data, error }`). Erreurs : 400 validation, 401 non connecté, 403 compte non actif, 404 introuvable, 409 conflit d'état.

## Public et membre (`/api/jeu`)

### `GET /api/jeu/fil` (authentification facultative)

Renvoie les cartes de jeu disponibles pour le lecteur. Le client les intercale (R2).

Réponse `data` :

```json
{
  "cartes": [
    {
      "type": "bataille",
      "id": "manche:<manche_id>",
      "bataille": { "id": "…", "titre": "Plats d'Afrique", "question": "Quel plat te donne le plus envie ?", "projet_servi": 8 },
      "manche": {
        "id": "…", "numero": 5, "echeance_at": "2026-12-04T10:00:00Z",
        "voix_total": 3812,
        "tenant":     { "photo_id": "…", "libelle": "Attiéké poisson braisé, Abidjan", "vignette_url": "/uploads/…", "serie": 4, "lien_source": "/opportunite-afrique/<fiche>/recettes/<id>" },
        "challenger": { "photo_id": "…", "libelle": "Thiéboudienne, Saint-Louis",       "vignette_url": "/uploads/…", "serie": 0, "lien_source": null }
      },
      "mon_vote": null,
      "resultat": null
    },
    {
      "type": "vrai_ou_fake",
      "id": "epreuve:<epreuve_id>",
      "epreuve_id": "…",
      "enonce": "La ZLECAf a été signée par 54 pays africains.",
      "propositions": ["Vrai", "Faux"]
    },
    {
      "type": "resultat_manche",
      "id": "resultat:<manche_id>",
      "bataille": { "id": "…", "titre": "…" },
      "issue": "tenant",
      "gagnant": { "libelle": "…", "vignette_url": "…", "serie": 5 },
      "perdant": { "libelle": "…", "vignette_url": "…" },
      "pourcentage_gagnant": 62,
      "voix_total": 3912,
      "close_at": "…"
    },
    { "type": "fin_bataille", "id": "fin:<bataille_id>", "bataille": { "id": "…", "titre": "…" }, "champion": { "libelle": "…", "vignette_url": "…", "manches_gagnees": 9 }, "terminee_at": "…" },
    { "type": "podium_concours", "id": "podium:<concours_id>", "concours": { "id": "…", "titre": "…" }, "podium": [ { "rang": 1, "auteur": "Aminata K.", "vignette_url": "…" } ], "resultats_at": "…" },
    { "type": "duel", "id": "duel:<duel_id>", "joueurs": [ { "id": "…", "nom": "Kofi A.", "score": 820 }, { "id": "…", "nom": "Fatou D.", "score": 760 } ], "issue": "victoire", "vainqueur_id": "…", "termine_at": "…" }
  ]
}
```

**Règles** :
- `mon_vote` : `photo_id` choisie, ou `null`. Pour un visiteur, toujours `null`.
- `resultat` vaut `null` tant que le lecteur n'a pas voté (FR-025). Une fois le vote fait :
  `{ "tenant": { "pourcentage": 62, "pays": "Côte d'Ivoire" }, "challenger": { "pourcentage": 38, "pays": "Sénégal" } }`.
  Le pays vaut `null` si aucun votant de la photo n'a de pays connu.
- `vrai_ou_fake` n'est jamais renvoyé avec la bonne réponse (FR-017).
- Bornes par appel :
  - 3 cartes `bataille` (batailles publiées, manche ouverte, résolues à la lecture) ;
  - 1 carte `vrai_ou_fake` ;
  - 2 cartes `resultat_manche` ou `fin_bataille` ;
  - 1 carte `podium_concours` ;
  - 2 cartes `duel`, seulement pour un lecteur connecté et ses amis (R10).
- Un membre ne reçoit pas de carte `bataille` pour une manche où il a déjà voté si une autre bataille lui reste à voter. Sinon, la carte revient avec son vote et le résultat.

### `POST /api/jeu/batailles/{bataille_id}/voter` (`garde_joueur`)

Corps : `{ "manche_id": "…", "photo_id": "…" }`

- **200** : la carte `bataille` à jour (avec `mon_vote` et `resultat`).
- **409 « Cette manche vient de se terminer »** : la manche n'est plus ouverte après résolution. La réponse renvoie la carte `resultat_manche` dans `data`, pour affichage.
- **409** : la bataille n'est pas publiée.
- **400** : la photo n'est ni le tenant ni le challenger de cette manche.
- **Vote répété** : 200 idempotent, avec le vote déjà enregistré (FR-029). Le second choix est ignoré.

### `GET /api/jeu/batailles` (public)

Batailles publiées et terminées : `[{ id, titre, question, etat, projet_servi, manche_numero, photos }]`.

### `GET /api/jeu/batailles/{id}` (authentification facultative)

Page publique (FR-013) :
- `bataille` ;
- `manche` en cours, même forme que la carte, avec `image_url` grand format en plus ;
- `classement` : `[{ photo_id, libelle, vignette_url, elo (arrondi), manches_jouees, manches_gagnees, serie }]` ;
- `historique` : `[{ numero, tenant, challenger, issue, voix_tenant, voix_challenger, close_at }]`, les 50 dernières manches.

### `POST /api/jeu/fil/vrai-ou-fake/{epreuve_id}/repondre` (`garde_joueur`)

Corps : `{ "proposition": 1 }` (rang de la proposition, à partir de 1).

- **200** :
  `{ "issue": "bonne", "bonne_reponse": 1, "explication": "…", "part_communaute": 71, "score_gagne": 10, "lien_source": "/universite/gouvernance/factcheck/<id>" }`.
- **409** : déjà répondu. Renvoie la même charge, sans nouveau gain (idempotent).
- **404** : épreuve non servable, ou d'une autre forme que `vrai_ou_faux`.

## Administration (`/api/admin/jeu`, permission `jeu.gerer`)

| Méthode et route | Rôle |
|---|---|
| `GET /batailles` | liste paginée (`etat`, `q`) avec le nombre de photos et la manche en cours |
| `POST /batailles` | crée un brouillon `{ titre, question, duree_manche_heures?, projet_servi? }` |
| `GET /batailles/{id}` | détail : file des photos (présentable ou non), manche en cours |
| `PUT /batailles/{id}` | modifie titre, question, durée (prend effet à la manche suivante) et projet |
| `DELETE /batailles/{id}` | suppression douce |
| `POST /batailles/{id}/publier` | 409 si moins de 2 photos présentables |
| `POST /batailles/{id}/suspendre` | |
| `POST /batailles/{id}/reprendre` | |
| `POST /batailles/{id}/photos` | **JSON** `{ type_source, source_id, libelle }` (photo d'une fiche, copiée) **ou multipart** `fichier` + `libelle` (dépôt) ; ajout en fin de file, relance d'une bataille terminée |
| `PUT /batailles/{id}/photos/ordre` | `{ ids: [...] }` : seules les photos qui n'ont pas encore concouru sont réordonnables |
| `DELETE /batailles/{id}/photos/{photo_id}` | retrait (`retiree_at`) ; si la photo est dans la manche ouverte, la manche est annulée (R4) |
| `GET /batailles/{id}/suivi` | manche en cours (voix comptées et écartées), classement Elo, historique complet |
| `GET /batailles/sources?type=recette_culinaire&q=` | sélecteur de photos de fiches : `[{ type_source, source_id, libelle, pays, image_url }]`, sources visibles avec une image, 30 au plus |

**Ordre de déclaration des routes** : les littéraux `/batailles/sources` sont déclarés AVANT `/batailles/{id}`. Actix prend la première route qui correspond, et un segment littéral capté par `{id}` donne une 404 « UUID parsing failed » (défaut déjà rencontré dans la feature 009).
