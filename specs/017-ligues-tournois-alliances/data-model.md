# Modèle de données : ligues, tournois et Bataille des alliances (017)

**Migration** : `uafricas_backend/doc/bd/schemas/41_jeu_ligues_tournois_alliances.sql`. Elle est additive, suppose 37, 38 et 40, et elle est idempotente. Toutes les tables vivent dans le schéma `jeu`.

## 1. Ligues

### `jeu.division` (référentiel semé)

| code | libelle | rang |
|---|---|---|
| baobab | Baobab | 1 |
| niger | Niger | 2 |
| zambeze | Zambèze | 3 |
| sahara | Sahara | 4 |
| kilimandjaro | Kilimandjaro | 5 |

Contraintes : PK `code`, `rang` UNIQUE, CHECK `rang >= 1`.

### `jeu.ligue`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `semaine` | DATE NOT NULL | un lundi : CHECK `EXTRACT(ISODOW FROM semaine) = 1` |
| `division_rang` | SMALLINT NOT NULL → `jeu.division(rang)` | |
| `numero` | INT NOT NULL | UNIQUE `(semaine, division_rang, numero)` |
| `created_at` | TIMESTAMPTZ | |

### `jeu.membre_ligue`

| Colonne | Type | Règle |
|---|---|---|
| `ligue_id` | UUID → `jeu.ligue` ON DELETE CASCADE | |
| `utilisateur_id` | UUID → `iam.utilisateur` ON DELETE CASCADE | |
| `semaine` | DATE NOT NULL | recopiée de la ligue ; UNIQUE `(utilisateur_id, semaine)` (une place par semaine) |
| `division_rang` | SMALLINT NOT NULL | recopiée |
| `resultat` | VARCHAR(10) NULL | CHECK IN (`montee`, `maintien`, `descente`) ; figé au placement suivant (R2) |
| `place_at` | TIMESTAMPTZ NOT NULL DEFAULT NOW() | |

- PK `(ligue_id, utilisateur_id)`.
- Index `(ligue_id)`, `(utilisateur_id, semaine DESC)`.

## 2. Série d'activité : colonnes ajoutées à `jeu.joueur`

| Colonne | Type | Règle |
|---|---|---|
| `serie_activite` | SMALLINT NOT NULL DEFAULT 0 | |
| `serie_activite_max` | SMALLINT NOT NULL DEFAULT 0 | |
| `gels` | SMALLINT NOT NULL DEFAULT 0 | CHECK `gels BETWEEN 0 AND 2` |
| `dernier_jour_activite` | DATE NULL | |

Fonction SQL : `jeu.noter_activite(p_uid UUID) RETURNS VOID`, avec la logique de R4.

## 3. Tournois : colonnes ajoutées à `jeu.concours`

| Colonne | Type | Règle |
|---|---|---|
| `mode` | VARCHAR(10) NOT NULL DEFAULT `'aveugle'` | CHECK IN (`aveugle`, `tournoi`) |
| `taille_tableau` | SMALLINT NULL | CHECK `(mode = 'tournoi') = (taille_tableau IS NOT NULL)` et `taille_tableau IN (8, 16, 32)` |
| `duree_tour_heures` | SMALLINT NULL | CHECK `(mode = 'tournoi') = (duree_tour_heures IS NOT NULL)` et `BETWEEN 12 AND 72` |
| `qualification` | BOOLEAN NULL | figé à la constitution du tableau |
| `tableau_debut_at` | TIMESTAMPTZ NULL | |
| `tableau_fin_at` | TIMESTAMPTZ NULL | finale tranchée |

### `jeu.match_tournoi`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `concours_id` | UUID → `jeu.concours` ON DELETE CASCADE | |
| `tour` | SMALLINT NOT NULL | 1 = premier tour ; CHECK `tour BETWEEN 1 AND 5` |
| `position` | SMALLINT NOT NULL | UNIQUE `(concours_id, tour, position)` |
| `a_id` | UUID NULL → `jeu.participation` | NULL tant que le tour précédent n'a pas désigné son occupant |
| `b_id` | UUID NULL → `jeu.participation` | NULL = exemption (au premier tour) ou attente |
| `seed_a`, `seed_b` | SMALLINT NULL | |
| `ouvert_at` | TIMESTAMPTZ NULL | |
| `echeance_at` | TIMESTAMPTZ NULL | |
| `voix_a`, `voix_b` | INT NOT NULL DEFAULT 0 | voix comptées |
| `vainqueur_id` | UUID NULL → `jeu.participation` | |
| `close_at` | TIMESTAMPTZ NULL | |

- CHECK `a_id IS NULL OR b_id IS NULL OR a_id <> b_id`.
- Index `(concours_id, tour)`, et `(concours_id) WHERE close_at IS NULL AND ouvert_at IS NOT NULL`.

### `jeu.voix_match`

| Colonne | Type | Règle |
|---|---|---|
| `match_id` | UUID → `jeu.match_tournoi` ON DELETE CASCADE | |
| `utilisateur_id` | UUID → `iam.utilisateur` ON DELETE CASCADE | |
| `choix_id` | UUID NOT NULL → `jeu.participation` | |
| `comptee` | BOOLEAN NOT NULL | |
| `created_at` | TIMESTAMPTZ | |

PK `(match_id, utilisateur_id)`.

## 4. Bataille des alliances

### `jeu.alliance`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `peuple_a`, `peuple_b` | VARCHAR(80) NOT NULL | CHECK non vides et différents |
| `description` | TEXT NOT NULL | |
| `pays` | VARCHAR(200) NULL | texte libre, ex. « Sénégal, Gambie » |
| `cree_par` | UUID | |
| `created_at`, `updated_at` | TIMESTAMPTZ | |
| `deleted_at` | TIMESTAMPTZ | |

### `jeu.joute`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `alliance_id` | UUID → `jeu.alliance` | |
| `titre` | VARCHAR(120) NOT NULL | |
| `ouverture_at` | TIMESTAMPTZ NOT NULL | |
| `duree_manche_heures` | SMALLINT NOT NULL DEFAULT 24 | CHECK `BETWEEN 12 AND 72` |
| `etat` | VARCHAR(10) NOT NULL DEFAULT `'brouillon'` | CHECK IN (`brouillon`, `publiee`, `annulee`) |
| `vainqueur` | CHAR(1) NULL | CHECK IN (`a`, `b`) |
| `close_at` | TIMESTAMPTZ NULL | NULL tant qu'elle n'est pas close ; avec `vainqueur` NULL, joute nulle |
| `cree_par`, `created_at`, `updated_at`, `deleted_at` | | |

### `jeu.manche_joute`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `joute_id` | UUID → `jeu.joute` ON DELETE CASCADE | |
| `numero` | SMALLINT NOT NULL | CHECK `BETWEEN 1 AND 3`, UNIQUE `(joute_id, numero)` |
| `defi` | TEXT NOT NULL | CHECK non vide |
| `close_at` | TIMESTAMPTZ NULL | |
| `issue` | VARCHAR(8) NULL | CHECK IN (`a`, `b`, `egalite`, `nulle`) |
| `replique_gagnante_id` | UUID NULL | |

Les horaires d'ouverture et d'échéance sont DÉRIVÉS de la joute (R10), donc pas stockés.

### `jeu.camp_joute`

| Colonne | Type | Règle |
|---|---|---|
| `joute_id`, `utilisateur_id` | | PK |
| `camp` | CHAR(1) NOT NULL | CHECK IN (`a`, `b`) |
| `created_at` | TIMESTAMPTZ | |

### `jeu.replique`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `manche_id` | UUID → `jeu.manche_joute` ON DELETE CASCADE | |
| `auteur_id` | UUID → `iam.utilisateur` ON DELETE CASCADE | |
| `camp` | CHAR(1) NOT NULL | recopié du camp |
| `texte` | VARCHAR(280) NOT NULL | CHECK non vide |
| `audio_url` | VARCHAR(500) NULL | |
| `etat` | VARCHAR(10) NOT NULL DEFAULT `'en_attente'` | CHECK IN (`en_attente`, `publiee`, `rejetee`, `suspendue`) |
| `motif_rejet` | TEXT | CHECK : obligatoire si `rejetee` |
| `modere_par`, `modere_at` | | |
| `voix` | INT NOT NULL DEFAULT 0 | voix comptées |
| `nombre_signalements` | INT NOT NULL DEFAULT 0 | |
| `codimoi_id` | UUID NULL | |
| `created_at` | TIMESTAMPTZ | |

- UNIQUE partiel `(manche_id, auteur_id) WHERE etat IN ('en_attente', 'publiee')`.
- Index `(manche_id, etat)`, et `(etat) WHERE etat = 'en_attente'` pour la file de modération.

### `jeu.voix_replique`

| Colonne | Type | Règle |
|---|---|---|
| `manche_id`, `utilisateur_id` | | PK |
| `replique_id` | UUID → `jeu.replique` ON DELETE CASCADE | |
| `comptee` | BOOLEAN NOT NULL | |
| `created_at` | TIMESTAMPTZ | |

### `jeu.signalement_replique`

| Colonne | Type | Règle |
|---|---|---|
| `replique_id`, `utilisateur_id` | | PK |
| `motif` | VARCHAR(30) | |
| `created_at` | TIMESTAMPTZ | |

## 5. Distinctions

Badges ajoutés sur le modèle de 37 et 38, chacun avec une règle à 0 point, sans réputation, de catégorie `jeux` :

| Badge | Condition | Règle |
|---|---|---|
| `jeu_kilimandjaro` | « Avoir atteint la division Kilimandjaro » | `actions_comptees` sur `jeu_division_kilimandjaro` |
| `jeu_griot` | « Griot de la semaine » | `actions_comptees` sur `jeu_griot_semaine` |

Les règles d'engagement correspondantes sont ACTIVES à 0 point : elles journalisent sans créditer, conformément à H2.

## 6. Audit

Actions journalisées :
- `ALLIANCE_CREEE`, `ALLIANCE_MODIFIEE` ;
- `JOUTE_CREEE`, `JOUTE_MODIFIEE`, `JOUTE_PUBLIEE`, `JOUTE_ANNULEE` ;
- `REPLIQUE_ACCEPTEE`, `REPLIQUE_REJETEE`, `REPLIQUE_RETABLIE`, `REPLIQUE_VERSEE_CODIMOI` ;
- `CONCOURS_*` existantes, étendues aux champs du mode tournoi.
