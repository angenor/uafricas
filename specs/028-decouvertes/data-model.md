# Data model — 028 Les Découvertes

Migration **`53_jeu_decouvertes.sql`**, additive, suppose 37, 47. Indépendante de la 52 (027).

## `jeu.module` — une ligne
`('decouvertes', 'Les Découvertes', '/activites/decouvertes', 'flask', 6)`, `ON CONFLICT DO NOTHING`.

## `jeu.decouverte`
| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `slug` | VARCHAR(80) UNIQUE | `^[a-z0-9-]+$` (nom du SVG) |
| `titre` | VARCHAR(160) | l'objet (« L'os qui compte ») ; jamais l'auteur |
| `objet` | VARCHAR(200) | ce que c'est (« Un os gravé de 168 encoches ») |
| `accroche` | TEXT | question d'entrée |
| `domaine` | VARCHAR(20) | `mathematiques`, `metallurgie`, `architecture`, `savoir`, `medecine`, `chimie`, `energie`, `datation` |
| `epoque` | VARCHAR(80) | libellé (« Il y a environ 20 000 ans ») |
| `annee_tri` | INT | négative avant notre ère, sert la frise |
| `pays_id` | UUID FK `shared.pays` | |
| `auteur` | VARCHAR(160) | personne, peuple ou « Auteur inconnu » |
| `personnalite_id` | UUID FK `country_profile.personnalite_connue` NULL, `ON DELETE SET NULL` | lien vers la fiche |
| `revelation` | TEXT | texte de la dernière étape : qui, où, quand |
| `schema_url` | VARCHAR(200) | `/images/jeu/decouvertes/<slug>.svg` |
| `schema_alt` | TEXT | description d'ensemble |
| `sources_titres`, `sources_urls` | TEXT[] | alignées, ≥ 1 |
| `etat` | VARCHAR(10) | `brouillon`, `publiee`, `retiree` |
| `created_at`, `updated_at` | TIMESTAMPTZ | |

CHECK : `cardinality(sources_urls) >= 1 AND cardinality(sources_titres) = cardinality(sources_urls)`, slug, domaine, état, `schema_url LIKE '/images/jeu/decouvertes/%'`.

## `jeu.etape_decouverte`
| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `decouverte_id` | UUID FK cascade | |
| `ordre` | SMALLINT | 1..6, unique par découverte |
| `titre` | VARCHAR(120) | |
| `texte` | TEXT | 2–3 phrases |
| `description_schema` | TEXT | ce que montre le schéma à cette étape (lecteur d'écran) |

## `jeu.epreuve.decouverte_id`
UUID FK `jeu.decouverte` `ON DELETE SET NULL`, index partiel. Les épreuves de découverte sont `module_code = 'decouvertes'`, `origine = 'saisie'`.

## `jeu.partie` — cadre `decouverte`
Ajouté à `ck_partie_cadre` par un bloc `DO` qui relit la contrainte en place (aucune valeur d'une autre migration n'est perdue).

## Dérivé, jamais stocké
- Épreuves jouables d'une découverte : `SERVABLE_SQL AND e.decouverte_id = $1`.
- Comprise : `COUNT(jouables) > 0 AND COUNT(jouables réussies au moins une fois par le membre) = COUNT(jouables)`.
