# Data Model: Le Tour d'Afrique en voyage

Migration additive `uafricas_backend/doc/bd/schemas/50_jeu_tour_decors.sql` (suppose 44 et 46). Schéma `jeu`. Aucune table de jeu existante n'est modifiée.

## Tables nouvelles

### `jeu.habitant`

Un personnage qui pose les questions. Réutilisable d'un pays à l'autre.

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | `gen_random_uuid()` |
| `nom` | VARCHAR(80) | non vide (`btrim(nom) <> ''`) |
| `illustration_url` | TEXT | chemin public (`/images/jeu/habitants/…svg`) ou `/uploads/jeu/decors/…` |
| `alternative` | VARCHAR(200) | non vide : alternative texte |
| `credit` | VARCHAR(300) | non vide |
| `source_url` | TEXT NULL | `https://` seulement |
| `generique` | BOOLEAN | défaut `false` ; index unique partiel : **au plus un** générique actif |
| `created_at`, `updated_at` | TIMESTAMPTZ | |
| `deleted_at` | TIMESTAMPTZ NULL | suppression douce |

### `jeu.decor_pays`

L'habillage d'un pays. Au plus un décor actif par pays.

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `pays_id` | UUID FK `shared.pays(id)` | index unique partiel `WHERE deleted_at IS NULL` |
| `photo_url` | TEXT NULL | chemin public ou `/uploads/jeu/decors/<uuid>.jpg` |
| `photo_alternative` | VARCHAR(200) NULL | |
| `photo_credit` | VARCHAR(300) NULL | |
| `photo_source_url` | TEXT NULL | `https://` |
| `site_touristique_id` | UUID NULL FK `country_profile.site_touristique(id)` | site montré par la photo (R1) |
| `son_url` | TEXT NULL | |
| `son_credit` | VARCHAR(300) NULL | |
| `son_source_url` | TEXT NULL | |
| `salut` | VARCHAR(120) NULL | |
| `salut_traduction` | VARCHAR(160) NULL | |
| `salut_langue` | VARCHAR(80) NULL | révélée en fin d'étape seulement |
| `etat` | VARCHAR(12) | CHECK `IN ('brouillon','publie')`, défaut `brouillon` |
| `publie_at` | TIMESTAMPTZ NULL | |
| `cree_par` | UUID NULL FK `iam.utilisateur(id)` | |
| `created_at`, `updated_at` | TIMESTAMPTZ | |
| `deleted_at` | TIMESTAMPTZ NULL | |

Contraintes :

- `ck_decor_photo_credit` : `photo_url IS NULL OR (photo_credit IS NOT NULL AND btrim(photo_credit) <> '' AND photo_alternative IS NOT NULL)`
- `ck_decor_son_credit` : `son_url IS NULL OR (son_credit IS NOT NULL AND btrim(son_credit) <> '')`
- `ck_decor_salut` : `salut IS NULL OR salut_traduction IS NOT NULL` (un salut sans traduction ne s'affiche pas)
- `ck_decor_publie` : `etat <> 'publie' OR publie_at IS NOT NULL`

### `jeu.decor_habitant`

Les trois habitants d'un décor, dans l'ordre où ils se relaient.

| Colonne | Type | Règle |
|---|---|---|
| `decor_id` | UUID FK `jeu.decor_pays(id)` ON DELETE CASCADE | |
| `rang` | SMALLINT | CHECK `rang BETWEEN 1 AND 3` |
| `habitant_id` | UUID FK `jeu.habitant(id)` | |
| PK | (`decor_id`, `rang`) | |

### `jeu.decor_souvenir`

Les souvenirs d'un décor, ordonnés : le rang k est gagné avec k étoiles.

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `decor_id` | UUID FK `jeu.decor_pays(id)` ON DELETE CASCADE | |
| `rang` | SMALLINT | CHECK `rang BETWEEN 1 AND 3` ; unique (`decor_id`, `rang`) |
| `nom` | VARCHAR(80) | non vide |
| `image_url` | TEXT | non vide |
| `alternative` | VARCHAR(200) | non vide |
| `credit` | VARCHAR(300) | non vide |
| `source_url` | TEXT NULL | `https://` |

## Données existantes lues (non modifiées)

- `jeu.etape_tour` (`utilisateur_id`, `pays_id`, `etoiles`, `premiere_reussite_at`, `updated_at`) : source du passeport, du sac et de la position du pion.
- `jeu.partie` (`cadre = 'etape'`, `pays_id`) et le bilan d'étape existant.
- `jeu.epreuve` (`type_source`, `source_id`) : exclusion du site du décor au tirage.

## Dérivations (jamais stockées)

| Valeur | Calcul |
|---|---|
| **Pion** | `pays_id` de la ligne `etape_tour` du joueur avec `etoiles ≥ 1` et le plus grand `updated_at` ; sinon le pays de départ (`assurer_depart`). |
| **Tampon d'un pays** | `premiere_reussite_at` et `etoiles` de `etape_tour` quand `etoiles ≥ 1`. |
| **Passeport** | tous les tampons du joueur, triés par `premiere_reussite_at`. |
| **Sac** | pour chaque tampon, les `decor_souvenir` du décor **publié** du pays avec `rang ≤ etoiles` ; « à gagner » = rangs restants du décor. |
| **Souvenirs gagnés par une partie** | rangs `> étoiles avant la partie` et `≤ étoiles après`, servis dans le bilan d'étape. |
| **Habitant d'une épreuve** | rang de l'épreuve `r` (1 à 5) → habitant de rang `((r − 1) mod 3) + 1`. |
| **État du décor (back-office)** | `absent` (pas de ligne), `partiel` (photo, salut traduit, 3 habitants ou ≥ 1 souvenir manquant), `complet` ; plus `brouillon`/`publie`. |

## Replis (décor absent, brouillon ou incomplet)

| Élément manquant | Repli servi |
|---|---|
| Photo | drapeau du pays (`/medias-jeu/drapeaux/<iso>.svg`), sans crédit de photo |
| Son | aucun son |
| Salut | « Bienvenue ! », sans traduction ni langue |
| Habitants (moins de 3) | l'habitant générique complète les rangs vides |
| Souvenirs | aucun ; le sac n'affiche pas le pays |

Un décor en `brouillon` est servi comme **absent** aux joueurs ; l'aperçu du back-office le montre tel quel.

## Transitions d'état du décor

```text
(aucun) ──créer──▶ brouillon ──publier (crédits complets)──▶ publie
                     ▲                                          │
                     └───────────────dépublier──────────────────┘
brouillon/publie ──supprimer──▶ deleted_at renseigné (repli)
```

Publier est refusé (400) si un média présent n'a pas de crédit complet (garanti aussi par les CHECK).
