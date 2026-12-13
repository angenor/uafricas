# Contrats d'API : ligues, tournois et Bataille des alliances (017)

Toutes les réponses suivent `ApiResponse<T>`. Erreurs :
- 400 : validation ;
- 401 : non connecté ;
- 403 : compte non actif, ou action interdite (voter pour soi) ;
- 404 : ressource introuvable ;
- 409 : conflit d'état (tour ou manche close, camp déjà choisi).

## Ligues et séries (membre)

### `GET /api/jeu/moi/tableau` (`garde_joueur`)

```json
{
  "ligue": {
    "id": "…", "division": { "code": "niger", "libelle": "Niger", "rang": 2 },
    "rang": 4, "effectif": 27, "score_semaine": 340,
    "zone": "montee",
    "fin_semaine": "2026-12-07T23:59:59Z"
  },
  "semaine_precedente": { "division": "Baobab", "rang": 2, "resultat": "montee" },
  "serie": { "jours": 12, "meilleure": 19, "gels": 1, "joue_aujourdhui": true },
  "griot": { "auteur": "Aminata K.", "replique": "…", "joute": "Sérères et Peuls" }
}
```

- `zone` vaut `montee`, `maintien` ou `descente`.
- `ligue` vaut `null` tant que le membre n'a rien gagné cette semaine.
- `griot` vaut `null` sans titre attribué.

### `GET /api/jeu/ligues/{id}` (authentification facultative)

`{ ligue, membres: [{ rang, utilisateur_id, nom, pays, score, zone, moi }] }`, avec `moi` à vrai pour la ligne du lecteur.

## Titres

- `GET /api/jeu/modules/{code}/titres` (public) :
  `{ champion: { utilisateur_id, nom, score } | null, legende: { utilisateur_id, nom, jours } | null }`.
- `GET /api/jeu/titres/{utilisateur_id}` (public) :
  `[{ titre: 'champion' | 'legende' | 'griot', module?, libelle }]`.

## Tournois

Les routes publiques des concours de la feature 014 restent valables. Ce qui change :

- **`GET /api/jeu/concours/{id}`** : la réponse gagne `mode`, `taille_tableau`, `duree_tour_heures`, `qualification`, et `phase` peut valoir `tableau`.
- **`GET /api/jeu/concours/{id}/tableau`** (authentification facultative) :
  - `{ tours: [{ tour, libelle: 'Quarts de finale', ouvert_at, echeance_at, matchs: [MatchPublic] }] }` ;
  - `MatchPublic` = `{ id, position, a: PhotoMatch | null, b: PhotoMatch | null, voix_a?, voix_b?, vainqueur?, mon_vote? }` ;
  - `PhotoMatch` = `{ participation_id, media_url, legende, seed }`, sans auteur avant les résultats ;
  - les voix d'un match ouvert ne sont montrées qu'à celui qui y a voté.
- **`POST /api/jeu/concours/{id}/matchs/{match_id}/voter`** (`garde_joueur`) :
  - corps `{ "choix_id": "…" }` ;
  - 200 : le `MatchPublic` à jour ;
  - 409 : tour clos ;
  - 403 : match qui contient sa propre photo ;
  - idempotent.

### Administration (`/api/admin/jeu/concours`, permission `jeu.gerer`)

`POST` et `PUT` acceptent `mode`, `taille_tableau` et `duree_tour_heures`. Changer de mode est refusé (409) une fois `vote_debut` passé.

## Bataille des alliances

### Public et membre (`/api/jeu`)

| Route | Accès | Rôle |
|---|---|---|
| `GET /joutes` | public | joutes publiées : en cours, puis closes depuis moins de 30 jours |
| `GET /joutes/{id}` | auth facultative | voir le détail ci-dessous |
| `POST /joutes/{id}/repliques` | `garde_joueur` | soumet une réplique |
| `POST /joutes/{id}/manches/{n}/voter` | `garde_joueur` | `{ replique_id }`, idempotent |
| `POST /repliques/{id}/signaler` | `garde_joueur` | `{ motif }` |

**Détail d'une joute** (`GET /joutes/{id}`) :
- `{ joute, alliance, mon_camp, manches: [{ numero, defi, ouverte_at, echeance_at, etat: 'a_venir' | 'ouverte' | 'close', issue, repliques: [RepliquePublique], ma_replique, mon_vote }], score: { a, b }, vainqueur }` ;
- `RepliquePublique` = `{ id, camp, auteur, texte, audio_url, voix? }`.

**Soumettre une réplique** (`POST /joutes/{id}/repliques`) :
- en multipart : `numero`, `camp` (exigé à la première réplique, ignoré ensuite), `texte`, `audio` en option ;
- 201 : la réplique `en_attente` ;
- 409 : manche close, réplique déjà en attente ou publiée, ou camp différent du camp déjà choisi.

### Administration (`/api/admin/jeu`, permission `jeu.gerer`)

| Route | Rôle |
|---|---|
| `GET` et `POST /alliances` | liste et création d'une alliance |
| `PUT /alliances/{id}` | modification |
| `DELETE /alliances/{id}` | suppression douce, refusée si une joute publiée existe |
| `GET` et `POST /joutes` | liste et création `{ alliance_id, titre, ouverture_at, duree_manche_heures, defis: [3 textes] }` |
| `GET` et `PUT /joutes/{id}` | détail et modification, possible tant que la joute n'est pas ouverte |
| `POST /joutes/{id}/publier` | publication |
| `POST /joutes/{id}/annuler` | annulation |
| `GET /repliques?etat=en_attente` | file de modération, toutes joutes confondues |
| `POST /repliques/{id}/accepter` | acceptation |
| `POST /repliques/{id}/rejeter` | `{ motif }` |
| `POST /repliques/{id}/retablir` | rétablissement |
| `POST /repliques/{id}/verser-codimoi` | réservé à une réplique gagnante de manche ; 409 si déjà versée |

**Ordre de déclaration des routes** : les littéraux (`/joutes/…`, `/repliques/…`) sont déclarés avant tout `{id}` de même profondeur.

## Fil (`GET /api/jeu/fil`)

`cartes` gagne trois types :

- **`match_tournoi`** :
  `{ id: "match:<id>", concours: { id, titre }, tour_libelle, match: MatchPublic, echeance_at }`.
- **`joute`** :
  `{ id: "joute:<id>", joute: { id, titre, peuples: [a, b] }, manche: { numero, defi, echeance_at }, repliques: [RepliquePublique, 4 au plus], mon_camp, mon_vote, score }`.
- **`resultat_joute`** :
  `{ id: "fin-joute:<id>", joute, vainqueur: 'a' | 'b' | null, score, griot?: { auteur, texte } }`.
