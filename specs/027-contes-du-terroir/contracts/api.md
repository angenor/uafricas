# Contrats d'API : Contes du terroir (027)

Toutes les réponses utilisent l'enveloppe habituelle `ApiResponse<T>` : `{ success, data, error }`.

| Code | Cas |
|---|---|
| 401 | sans compte |
| 403 | lecture d'un autre membre, ou permission manquante (`jeu.gerer`, `conte.relire`) |
| 404 | conte, scène, détail ou pari inconnu, ou conte non servable pour un membre |
| 409 | ordre non respecté : scène non courante, pari déjà fait, visée au-delà de la limite, quiz non terminé |
| 400 | entrée invalide ; le corps liste les champs fautifs |

Le quiz final se joue par les **routes existantes** des parties, sans changement : `POST /api/jeu/parties/{id}/suivante`, `…/repondre`, `…/injouable` (research R2).

---

## Public (visiteur compris)

### `GET /api/jeu/contes?region=ouest&pays=gh&langue=twi`

Liste des contes servables. Tous les filtres sont facultatifs ; `pays` est un code ISO2.

```json
{
  "par_pays": { "GH": 1, "KE": 1, "TZ": 1, "MW": 1, "ZM": 1 },
  "langues": ["chewa", "swahili", "twi"],
  "contes": [
    { "id": "…", "slug": "anansi-boite-aux-histoires", "titre": "Anansi et la boîte aux histoires",
      "accroche": "…", "vignette_url": "/uploads/jeu/contes/….jpg",
      "peuple": "Akan", "langue": "twi", "region": "ouest",
      "pays": [{ "iso": "GH", "nom": "Ghana", "principal": true }],
      "duree_minutes": 10, "nombre_scenes": 6,
      "mes_etoiles": null }
  ]
}
```

`mes_etoiles` vaut la meilleure note du membre connecté, ou `null`.

### `GET /api/jeu/contes/{slug}`

Présentation avant de commencer, accessible à tous. Elle contient la provenance complète, les crédits du texte et la relecture. Elle ne contient **ni scène, ni suite, ni détail**.

```json
{ "id": "…", "slug": "…", "titre": "…", "accroche": "…", "couverture_url": "…",
  "duree_minutes": 10, "nombre_scenes": 6, "nombre_quiz": 3,
  "provenance": {
    "peuple": "Akan", "langue": "twi", "region": "ouest",
    "pays": [{ "iso": "GH", "nom": "Ghana", "principal": true }],
    "type_source": "reecriture", "references_sources": "…", "auteur_reecriture": "…",
    "conteur": null, "collecteur": null, "date_collecte": null,
    "licence_texte": "cc_by_sa", "contexte_recit": "…",
    "formule_ouverture": "…", "formule_ouverture_langue": "…",
    "formule_cloture": "…", "formule_cloture_langue": "…" },
  "relecture": { "relecteur": "…", "qualite": "…", "date": "2026-12-10" },
  "ma_lecture": { "id": "…", "etat": "en_cours", "scenes_franchies": 2 },
  "terminee": false }
```

### `GET /api/jeu/contes/{slug}/veillee?scene=3`

Le mode veillée (FR-024). Il sert une scène **entière** à la fois : couches, personnages placés avec leur fiche, tous les fragments (y compris `apres_pari`), audio, « Le saviez-vous ? », pari avec sa vraie suite. Il ne sert **aucun détail caché**.
- Accessible à tous si le conte est servable.
- Accessible au membre qui l'a terminé, même modifié depuis, tant qu'il n'est pas retiré.
- Après la dernière scène (`scene = n + 1`), il renvoie la morale, le proverbe, les variantes et les crédits.

```json
{ "rang": 3, "total": 6,
  "scene": { "id": "…", "titre": "…", "texte_alternatif": "…",
    "couches": { "fond": "…", "milieu": "…", "avant": null }, "largeur": 2400, "hauteur": 800,
    "personnages": [{ "id": "…", "nom": "Anansi", "nom_langue": "Ananse", "trait": "la ruse",
                      "symbolique": "…", "silhouette_url": "…", "u": 0.42, "v": 0.7,
                      "echelle": 1, "miroir": false }],
    "fragments": [{ "ordre": 1, "moment": "avant_pari", "texte": "…", "texte_langue": null,
                    "audio_url": null, "audio_langue_url": null }],
    "savez_vous": { "texte": "…", "mot": "Nyame", "traduction": "le dieu du ciel" },
    "pari": { "question": "…", "suites": ["…", "…", "…"], "vraie": 2 },
    "credits": [{ "objet": "decor", "auteur": "…", "licence": "cc_by_sa", "source": "…" }] } }
```

---

## Membre

### `POST /api/jeu/contes/{id}/lectures`

Ouvre une lecture, ou reprend celle qui est en cours. Fige la série du quiz et crée la partie de cadre `conte` (research R2). Renvoie l'**état de lecture** :

```json
{ "lecture_id": "…", "etat": "en_cours", "scene_courante": 1, "total": 6,
  "partie_id": "…", "quiz": { "total": 3, "termine": false } }
```

### `GET /api/jeu/contes/lectures/{lid}/scenes/{rang}`

N'est servi que pour une scène **franchie ou courante**, sinon 409. Même forme que la scène de veillée, avec ces différences :
- les fragments `apres_pari` sont absents tant que le pari de la scène n'est pas fait ;
- `pari` vaut `{ question, suites, mon_choix: null }`, **sans** `vraie` ;
- `details` vaut `[{ id, indice, indice_renforce?, trouve: bool, passe: bool, position?, libelle?, explication? }]`. La position, le libellé et l'explication ne sont présents qu'une fois le détail trouvé ou passé ; `indice_renforce` n'apparaît qu'à partir de 5 essais manqués ;
- `essais_manques` et `peut_passer` (au-delà de 10) sont ajoutés.

### `POST /api/jeu/contes/lectures/{lid}/scenes/{scene}/pari`

Corps : `{ "choix": 2 }`, de 1 à N.
- Le premier appel enregistre le choix et renvoie `{ juste, vraie, suite, mon_choix, deja_fait: false, fragments_apres: [...] }`.
- Un second appel renvoie 200 avec la MÊME révélation, `deja_fait: true` et le premier choix dans `mon_choix` : le choix envoyé est ignoré. (Décision d'implémentation : `ApiErreur::Conflit` ne porte pas de données, et un pari rejoué n'est pas une erreur pour l'écran.)
- Ne change rien au récit (FR-015).

### `POST /api/jeu/contes/lectures/{lid}/scenes/{scene}/viser`

Corps : `{ "u": 0.31, "v": 0.62 }`, coordonnées sur le plan médian.
- Si un détail non traité est dans sa tolérance, renvoie `{ trouve: true, detail: { id, libelle, explication, position } }`.
- Sinon renvoie `{ trouve: false, essais_manques, indice_renforce?, peut_passer }`.

### `POST /api/jeu/contes/lectures/{lid}/details/{did}/passer`

N'est possible qu'à partir de 10 essais manqués sur la scène ; sinon 409. Le détail compte comme manqué.

### `POST /api/jeu/contes/lectures/{lid}/scenes/{scene}/franchir`

Exige que la scène soit la scène courante, que son pari soit fait s'il y en a un, et que tous ses détails soient trouvés ou passés. Renvoie l'état de lecture.

### `POST /api/jeu/contes/lectures/{lid}/terminer`

Exige toutes les scènes franchies et la partie du quiz close. Calcule les étoiles (research R11) et crédite les primes de façon idempotente. Rejouable : un second appel renvoie le même bilan et ne crédite rien.

```json
{ "conte_id": "…", "slug": "…", "titre": "…",
  "etoiles": 2, "bonnes": 4, "comptees": 5, "paris_justes": 1, "paris_faits": 2,
  "gain": { "prime_completion": 30, "prime_etoiles": 30, "total": 60 },
  "premiere_completion": true, "meilleures_etoiles": 2,
  "morale": "…", "proverbe": { "id": "…", "contenu": "…", "peuple": "Akan" },
  "formule_cloture": "…",
  "variantes": [{ "peuple": "Wolof", "pays": [{ "iso": "SN", "nom": "Sénégal" }], "resume": "…", "source": "…" }],
  "credits": [ … ] }
```

### `GET /api/jeu/contes/carnet`

```json
{ "entrees": [{ "conte_id": "…", "slug": "…", "titre": "…", "vignette_url": "…",
                "peuple": "Akan", "morale": "…", "premiere_completion": "2026-12-12T…",
                "meilleures_etoiles": 3, "retire": false, "retire_source": false }] }
```

### `POST /api/jeu/contes/{id}/signaler`

Corps : `{ "motif": "sacre" | "inexact" | "irrespectueux" | "droits" | "autre", "texte": "…" }`. Un seul signalement par membre et par conte ; un doublon renvoie 409.

---

## Administration (permission `jeu.gerer`, sauf mention)

Toutes les routes sont sous `/api/admin/jeu/contes`. Les routes à segment littéral (`medias`, `personnages`, `relecture`) sont déclarées **avant** les routes à `{id}`.

| Méthode et route | Effet |
|---|---|
| `GET /` | Liste avec état, servabilité, `a_relire` (empreinte ≠ dernière approbation), nombre d'épreuves servables, signalements ouverts |
| `POST /` | Crée un brouillon (titre, slug facultatif dérivé du titre) |
| `GET /{id}` | Le conte complet pour l'éditeur, avec l'historique des relectures |
| `PUT /{id}` | Champs du conte et provenance |
| `PUT /{id}/pays` | Remplacement intégral `[{ pays_id, principal }]` |
| `POST /{id}/scenes` · `PUT …/scenes/{sid}` · `DELETE …/scenes/{sid}` | Scènes (suppression douce) |
| `PUT /{id}/scenes/ordre` | `[sid, …]` |
| `PUT …/scenes/{sid}/fragments` | Remplacement intégral des fragments ordonnés |
| `PUT …/scenes/{sid}/personnages` | Remplacement intégral des placements |
| `PUT …/scenes/{sid}/pari` · `DELETE …/scenes/{sid}/pari` | Pari : `{ question, suites, vraie }`. Le serveur **mélange** et stocke `bonne_suite` |
| `PUT …/scenes/{sid}/details` | Remplacement intégral, au plus 3 |
| `PUT /{id}/variantes` | Remplacement intégral `[{ peuple, resume, source, pays_ids }]` |
| `PUT /{id}/epreuves` | Épreuves saisies liées `[epreuve_id, …]` |
| `POST /{id}/soumettre` | 400 avec `{ manques: [{ objet, champ }] }` si une garde échoue |
| `POST /{id}/publier` | 409 si l'approbation est périmée, ou s'il y a moins de 3 épreuves servables |
| `POST /{id}/retirer` | `{ motif: "source" \| "contenu" \| "autre", texte }` |
| `DELETE /{id}` | Brouillon seulement (suppression douce) |
| `POST /medias` | Multipart `fichier` + `nature` (`fond`, `couche`, `silhouette`, `couverture`, `audio`). Renvoie `{ url, vignette_url?, largeur?, hauteur?, octets }`. Formats, tailles et réencodage selon research R5 et R6 |
| `GET /personnages` · `POST` · `PUT /personnages/{pid}` | Répertoire des personnages |
| `GET /relecture` | **Permission `conte.relire`**. La file des contes `en_relecture`, avec un aperçu complet (veillée sans médias manquants) |
| `POST /{id}/approuver` | **`conte.relire`**. `{ qualite, atteste_non_sacre: true }`. 403 si le relecteur est l'auteur (hors `CONTE_AUTO_RELECTURE`) |
| `POST /{id}/renvoyer` | **`conte.relire`**. `{ qualite, motif }` |
| `GET /signalements` · `POST /signalements/{id}/traiter` | Signalements, intégrés à l'écran `/admin/activites/signalements` |

Les primes `prime_conte` et `prime_etoile_conte` se lisent et s'écrivent par la route existante des règles du jeu (`GET/PUT /api/admin/jeu/regles`).
