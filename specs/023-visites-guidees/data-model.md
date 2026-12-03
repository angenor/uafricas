# Data Model — Visites guidées (023)

Migration additive **`47_jeu_visites.sql`** (suppose 37, 38, 44, 46). Schéma `jeu`, UUID v4, `snake_case` français, `TIMESTAMPTZ`, CHECK plutôt qu'enum (convention du schéma `jeu`), soft delete sur le contenu éditorial. Idempotente (`IF NOT EXISTS`, `DROP CONSTRAINT IF EXISTS`).

## Entités

### `jeu.visite` — un parcours sur un site

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `site_touristique_id` | UUID NOT NULL → `country_profile.site_touristique(id)` ON DELETE RESTRICT | FR-001 |
| `slug` | VARCHAR(160) NOT NULL | unique parmi les non supprimées |
| `titre` | VARCHAR(200) NOT NULL | `btrim <> ''` |
| `accroche` | VARCHAR(300) | |
| `introduction` | TEXT NOT NULL | texte du griot à l'entrée |
| `duree_minutes` | SMALLINT NOT NULL DEFAULT 8 | 1 à 60 |
| `difficulte` | SMALLINT NOT NULL DEFAULT 1 | 1 à 3 |
| `vignette_url` | VARCHAR(500) | |
| `etat` | VARCHAR(12) NOT NULL DEFAULT `'brouillon'` | `brouillon` / `publiee` / `retiree` |
| `publie_at` | TIMESTAMPTZ | NOT NULL si `publiee` |
| `cree_par` | UUID → `iam.utilisateur` ON DELETE SET NULL | |
| `created_at`, `updated_at`, `deleted_at` | TIMESTAMPTZ | |

Index : `uq_visite_slug (slug) WHERE deleted_at IS NULL` ; `idx_visite_site (site_touristique_id) WHERE deleted_at IS NULL`.

**Transitions** : `brouillon → publiee` (gardes FR-003 / FR-029 : ≥ 1 arrêt, chaque arrêt avec crédit complet, site existant) ; `publiee → retiree` ; `retiree → publiee` (mêmes gardes) ; `publiee → brouillon` interdit (on retire). Les gardes sont dans le service, pas en SQL : elles portent sur des lignes filles.

### `jeu.arret_visite` — une étape ordonnée

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `visite_id` | UUID NOT NULL → `jeu.visite` ON DELETE CASCADE | |
| `ordre` | SMALLINT NOT NULL | ≥ 1 ; unique par visite parmi les non supprimés |
| `titre` | VARCHAR(200) NOT NULL | |
| `narration` | TEXT NOT NULL | bulle du griot |
| `nature` | VARCHAR(10) NOT NULL | `panorama` / `photo` |
| `media_url` | VARCHAR(500) NOT NULL | `/uploads/jeu/visites/<uuid>.jpg` |
| `vignette_url` | VARCHAR(500) | |
| `largeur`, `hauteur` | INT NOT NULL | dimensions servies (pour le rapport v/u des photos) |
| `texte_alternatif` | TEXT NOT NULL | FR-020 |
| `vue_u`, `vue_v` | REAL | orientation de départ (panorama) |
| `credit_auteur` | VARCHAR(250) | requis à la publication |
| `licence` | VARCHAR(16) | `domaine_public` / `cc0` / `cc_by` / `cc_by_sa` / `cession` (FR-004 : NC et ND inexprimables) |
| `licence_libelle` | VARCHAR(40) | « CC BY-SA 4.0 » |
| `credit_source_url` | VARCHAR(500) | requis sauf `cession` |
| `epreuve_id` | UUID → `jeu.epreuve` ON DELETE SET NULL | quiz facultatif |
| `created_at`, `updated_at`, `deleted_at` | | |

CHECK : `ck_arret_nature`, `ck_arret_ordre (ordre >= 1)`, `ck_arret_licence`, `ck_arret_dimensions (largeur > 0 AND hauteur > 0)`, `ck_arret_panorama (nature <> 'panorama' OR largeur = 2 * hauteur OR abs(largeur - 2*hauteur) <= largeur / 50)`, `ck_arret_vue (vue_u IS NULL OR vue_u BETWEEN 0 AND 1)` (idem `vue_v`). Index unique partiel `uq_arret_ordre (visite_id, ordre) WHERE deleted_at IS NULL`. Au plus 12 arrêts non supprimés par visite : garde de service (FR-002).

### `jeu.point_interet` — un détail à trouver

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `arret_id` | UUID NOT NULL → `jeu.arret_visite` ON DELETE CASCADE | |
| `ordre` | SMALLINT NOT NULL DEFAULT 1 | |
| `libelle` | VARCHAR(160) NOT NULL | révélé après trouvaille |
| `indice` | TEXT NOT NULL | la mission affichée |
| `indice_renforce` | TEXT | servi après 5 visées manquées |
| `explication` | TEXT NOT NULL | révélée après trouvaille |
| `u`, `v` | REAL NOT NULL | ∈ [0, 1] — **secret** jusqu'à trouvaille (FR-007) |
| `tolerance` | REAL NOT NULL | 1 à 45 ; degrés (panorama) ou % de largeur (photo), research R2 |
| `obligatoire` | BOOLEAN NOT NULL DEFAULT TRUE | |
| `created_at`, `updated_at`, `deleted_at` | | |

Au plus 5 points non supprimés par arrêt : garde de service (FR-006).

### `jeu.tentative_visite` — un essai d'un membre

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `utilisateur_id` | UUID NOT NULL → `iam.utilisateur` ON DELETE CASCADE | |
| `visite_id` | UUID NOT NULL → `jeu.visite` ON DELETE CASCADE | |
| `partie_id` | UUID → `jeu.partie` ON DELETE SET NULL | partie `cadre = 'visite'` des quiz (R3), NULL si aucun quiz |
| `etat` | VARCHAR(10) NOT NULL DEFAULT `'en_cours'` | `en_cours` / `terminee` |
| `etoiles` | SMALLINT | 0 à 3, écrites à la clôture |
| `bonnes`, `comptees` | SMALLINT | écrites à la clôture (bilan relisible) |
| `commencee_at`, `terminee_at` | TIMESTAMPTZ | `terminee_at` NOT NULL ⇔ `terminee` |

Index : `uq_tentative_en_cours (utilisateur_id, visite_id) WHERE etat = 'en_cours'` (au plus une en cours) ; `idx_tentative_carnet (utilisateur_id) WHERE etat = 'terminee'`.

### `jeu.arret_tentative` — l'avancement dans un arrêt

`(tentative_id → tentative_visite ON DELETE CASCADE, arret_id → arret_visite ON DELETE CASCADE)` PK ; `essais_manques SMALLINT NOT NULL DEFAULT 0` ; `quiz_servi BOOLEAN NOT NULL DEFAULT FALSE` ; `franchi_at TIMESTAMPTZ`.

### `jeu.point_tentative` — un point traité

`(tentative_id, point_id → point_interet ON DELETE CASCADE)` PK ; `issue VARCHAR(8) NOT NULL` ∈ (`trouve`, `passe`) ; `at TIMESTAMPTZ NOT NULL DEFAULT NOW()`.

### Déduits, jamais stockés

- **Arrêt courant** d'une tentative : le premier arrêt (par `ordre`, non supprimé) sans `franchi_at`.
- **Arrêt résolu** : tous ses points obligatoires non supprimés ont une ligne `point_tentative`, et son quiz (s'il en a un, et s'il n'est pas injouable) a une réponse dans la partie.
- **Tampon / carnet** (FR-022) : par visite, `MAX(etoiles)` et `MIN(terminee_at)` des tentatives terminées du membre.
- **Étoiles** : `jeu_tour::etoiles(bonnes, comptees)` (research R5).

## Branchements au socle

```text
jeu.partie.ck_partie_cadre   += 'visite'
jeu.gain.ck_gain_origine     += 'visite'
jeu.regles                   += prime_visite SMALLINT NOT NULL DEFAULT 50  (≥ 0)
                             += prime_etoile_visite SMALLINT NOT NULL DEFAULT 20 (≥ 0)
engagement.regle_points      += 'jeu_visite_terminee' à 0 point (modèle de jeu_tour_pays_reussi, migration 44)
engagement.badge             += visiteur_1, visiteur_10, visiteur_25 (actions_comptees sur jeu_visite_terminee)
```

Aucune colonne ajoutée à `country_profile.site_touristique` : « une visite existe pour ce site » se lit par jointure (`visite.etat = 'publiee' AND deleted_at IS NULL`).

## Règles de validation (service)

| Règle | Où |
|---|---|
| ≤ 12 arrêts, ≤ 5 points par arrêt | création d'arrêt / de point |
| publication : ≥ 1 arrêt, crédit complet partout, site existant | `publier` |
| visée : tentative à soi, `en_cours`, arrêt courant, essais manqués < 10 | `viser` |
| quiz servi : arrêt courant, points obligatoires résolus, épreuve liée | `quiz` |
| franchir : arrêt résolu | `franchir` |
| terminer : tous les arrêts franchis, partie terminée s'il y en a une | `terminer` |
| explorateur : au moins une tentative terminée | `explorer` |
