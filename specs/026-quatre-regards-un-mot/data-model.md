# Data model — 026 Quatre regards, un mot

Migration **`51_jeu_quatre_regards.sql`**, additive, suppose 37, 38, 46. Aucune colonne supprimée : se joue avant le déploiement.

## `jeu.module` — une ligne

| code | libelle | route | icone | ordre |
|---|---|---|---|---|
| `regards` | Quatre regards | `/activites` | `eye` | 5 |

`ON CONFLICT (code) DO NOTHING`.

## `jeu.epreuve` — type `mot`

`ck_epreuve_type_reponse` élargie à `('choix', 'carte', 'ordre', 'paires', 'mot')`.

| Colonne | Type | Pour `mot` | Rôle |
|---|---|---|---|
| `propositions` | `TEXT[]` (existante) | 5 à 16 éléments, une lettre A–Z chacun | La réserve, **stockée mélangée** ; la clé d'une lettre est son rang |
| `solution` | `SMALLINT[]` (existante) | longueur du mot, clés distinctes | Une suite de clés qui épelle le mot (sert aux indices et à la correction) |
| `mot` | `TEXT` (nouvelle) | obligatoire | Le mot dans sa graphie (« Banco », « pain de singe ») ; jamais servi avant la réponse |
| `mot_langue` | `VARCHAR(60)` (nouvelle) | facultatif | Langue du mot s'il n'est pas français (« bambara ») |
| `mot_traduction` | `TEXT` (nouvelle) | obligatoire si `mot_langue` | Traduction française |
| `photos_url` | `TEXT[]` (nouvelle) | exactement 4 | URL opaques sous `/uploads/jeu/images/` |
| `photos_alt` | `TEXT[]` (nouvelle) | exactement 4, non vides | Textes alternatifs neutres (ne nomment pas le mot) |
| `photos_credit` | `TEXT[]` (nouvelle) | exactement 4, non vides | « Auteur · licence » |
| `photos_source` | `TEXT[]` (nouvelle) | exactement 4 | Page d'origine de chaque photo |
| `mot_absent_confirme` | `BOOLEAN NOT NULL DEFAULT FALSE` (nouvelle) | — | Case de revue « aucune photo ne montre le mot écrit » |

Valeurs fixées pour `mot` : `enonce = 'Qu''ont-ils en commun ?'`, `media_type`/`media_url` NULL, `bonne_reponse` NULL, `appariements` NULL, `valeurs` NULL, `reponse_pays_id` NULL, `module_code = 'regards'`.

### Contraintes

- `ck_epreuve_mot` : `type_reponse <> 'mot' OR (mot IS NOT NULL AND cardinality(photos_url) = 4 AND cardinality(photos_alt) = 4 AND cardinality(photos_credit) = 4 AND cardinality(photos_source) = 4 AND cardinality(propositions) BETWEEN 5 AND 16 AND cardinality(solution) BETWEEN 3 AND 12 AND cardinality(solution) < cardinality(propositions))`.
- `ck_epreuve_photos_si_mot` : `(photos_url IS NOT NULL) = (type_reponse = 'mot')` ; idem `mot`.
- `ck_epreuve_traduction` : `mot_langue IS NULL OR btrim(COALESCE(mot_traduction, '')) <> ''`.
- `ck_epreuve_mot_revu` : `type_reponse <> 'mot' OR etat <> 'jouable' OR mot_absent_confirme`.
- `ck_epreuve_solution_si_ordre_paires` élargie : `(solution IS NOT NULL) = (type_reponse IN ('ordre', 'paires', 'mot'))`.
- `ck_epreuve_ordre` / `ck_epreuve_paires` inchangées (gardées par leur `type_reponse <> …`).

Validation applicative (Rust, avant écriture, messages nommant le manque) : forme normalisée du mot de 3 à 12 lettres A–Z ; réserve = multiensemble des lettres du mot + intrus (2 à 6) ; `solution` épelle exactement le mot ; URL sous `/uploads/jeu/images/`.

## `jeu.indice_mot` — nouvelle

| Colonne | Type | Rôle |
|---|---|---|
| `partie_id` | `UUID NOT NULL REFERENCES jeu.partie(id) ON DELETE CASCADE` | |
| `rang` | `SMALLINT NOT NULL` | Rang de l'épreuve dans la partie |
| `nature` | `VARCHAR(8) NOT NULL` CHECK `IN ('lettre', 'intrus')` | |
| `nombre` | `SMALLINT NOT NULL DEFAULT 1` CHECK `nombre BETWEEN 1 AND 2` ; `nature = 'intrus'` ⇒ `nombre = 1` | |
| `cout_pct` | `SMALLINT NOT NULL` CHECK `BETWEEN 0 AND 100` | Coût cumulé de cette nature, figé à l'achat |
| `created_at`, `updated_at` | `TIMESTAMPTZ` | |

Clé primaire `(partie_id, rang, nature)`. Un second achat de « lettre » fait `nombre = 2, cout_pct = cout_pct + coût`, sous `FOR UPDATE` de la partie.

## `jeu.regles` — deux réglages

| Colonne | Défaut | Rôle |
|---|---|---|
| `cout_indice_lettre_pct` | 25 | Coût de « révéler une lettre », par achat |
| `cout_indice_intrus_pct` | 30 | Coût de « retirer les intrus » |

## Ce qui est dérivé, jamais stocké

- Lettres révélées : les `nombre` premières positions de `solution` → `{position, cle}`.
- Intrus : clés de `propositions` absentes de `solution`.
- Score d'une bonne réponse : `base × multiplicateur × (100 − Σ cout_pct) / 100`, plancher 0.

## États

Inchangés (`candidate` → `jouable` → `a_revoir` / `retiree` / `rejetee`). Pour `mot`, modifier `mot`, `propositions`, `solution` ou une photo remet `mot_absent_confirme = FALSE` et, si l'épreuve était `jouable`, la passe `a_revoir`.
