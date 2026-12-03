# Contrats d'API : le direct (018)

Toutes les réponses suivent `ApiResponse<T>`. Chaque état renvoie `serveur_maintenant` : le client recale son chrono dessus.

## Match en direct (`/api/jeu/directs`)

| Route | Accès | Rôle |
|---|---|---|
| `GET /directs` | public | matchs publiés à venir (7 jours), en cours, terminés depuis moins de 7 jours |
| `GET /directs/{id}` | auth facultative | `{ match: { id, titre, theme, format, debut_at, fin_at, sprint_at, pays_a: { id, nom, code_iso2 }, pays_b, createur_a?, createur_b? }, etat }` |
| `GET /directs/{id}/etat` | auth facultative | ≤ 1 Ko : `{ phase, serveur_maintenant, fin_at, sprint_at, points_a, points_b, soutiens_a, soutiens_b, vainqueur, mon_camp }` |
| `POST /directs/{id}/voter` | `garde_joueur` | voir ci-dessous |
| `GET /directs/{id}/jeton` | `garde_joueur` | `{ url, jeton, peut_publier }` ; 409 hors de la fenêtre ou en format sans vidéo |

- **Phases** (`phase` de l'état) : `a_venir`, `en_cours`, `sprint`, `termine`, `annule`.
- **Voter** : corps `{ camp: 'a' | 'b' }`.
  - 200 : l'état à jour ;
  - 409 : match non en cours ;
  - idempotent : une seconde voix est ignorée et l'état est renvoyé.

## Grand Quiz (`/api/jeu/quiz`)

| Route | Accès | Rôle |
|---|---|---|
| `GET /quiz` | public | quiz publiés à venir, en cours, terminés depuis moins de 7 jours |
| `GET /quiz/{id}/etat` | auth facultative | voir ci-dessous |
| `POST /quiz/{id}/inscription` | `garde_joueur` | 409 après la fin de la première question |
| `POST /quiz/{id}/repondre` | `garde_joueur` | voir ci-dessous |

**État d'un quiz** (`GET /quiz/{id}/etat`) :

```json
{
  "phase": "attente | question | revelation | termine | annule",
  "serveur_maintenant": "…", "debut_at": "…", "titre": "…",
  "nombre_questions": 15, "numero": 3, "fin_phase_at": "…",
  "question": { "enonce": "…", "propositions": ["…", "…"] },
  "revelation": { "bonne_reponse": 2, "part_correcte": 64, "survivants": 120 },
  "survivants_par_pays": [ { "pays": "Sénégal", "survivants": 40 } ],
  "inscrits": 300,
  "moi": { "inscrit": true, "elimine_a": null, "repondu": true, "correcte": null },
  "resultat": { "vainqueurs": [ { "nom": "…", "pays": "…" } ], "pays": [ { "pays": "…", "survivants": 3, "bonnes": 120 } ] }
}
```

- `question` n'est présent qu'en phase `question` : jamais `bonne_reponse`.
- `revelation` n'est présent qu'en phase `revelation`.
- `resultat` n'est présent qu'en phase `termine`.
- `moi.correcte` reste `null` tant que la question n'est pas révélée.

**Répondre** (`POST /quiz/{id}/repondre`) :
- corps `{ numero, proposition }` (proposition à partir de 1) ;
- 200 : `{ enregistree: true }`, sans dire si la réponse est juste avant la révélation ;
- 409 : hors délai, non inscrit, éliminé ou déjà répondu.

## Administration (`/api/admin/jeu`, permission `jeu.gerer`)

| Route | Rôle |
|---|---|
| `GET` et `POST /directs` | liste et création d'un match |
| `GET` et `PUT /directs/{id}` | détail et modification, avant le début seulement |
| `POST /directs/{id}/publier` | publication |
| `POST /directs/{id}/annuler` | annulation, avant le début seulement |
| `POST /directs/{id}/createurs/{uid}/couper-micro` | coupure du micro d'un créateur |
| `POST /directs/{id}/createurs/{uid}/exclure` | exclusion d'un créateur du direct |
| `GET` et `POST /quiz` | liste et création d'un quiz |
| `GET` et `PUT /quiz/{id}` | détail et modification, avant le début seulement |
| `POST /quiz/{id}/publier` | tire les questions ; 409 s'il n'y a pas assez d'épreuves |
| `POST /quiz/{id}/annuler` | annulation, avant le début seulement |

## Fil (`GET /api/jeu/fil`)

Nouvelles cartes :
- **`direct`** : `{ id: "direct:<id>", match: { id, titre, theme, pays_a, pays_b, format, debut_at, fin_at }, etat }`, au plus 1 ;
- **`grand_quiz`** : `{ id: "quiz:<id>", quiz: { id, titre, debut_at, nombre_questions }, phase, inscrits, resultat? }`, au plus 1.
