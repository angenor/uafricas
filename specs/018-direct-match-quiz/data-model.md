# Modèle de données : le direct (018)

**Migration** : `42_jeu_direct.sql`, additive. Elle suppose 37 et 41, et elle est idempotente.

## `jeu.match_direct`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `titre` | VARCHAR(120) NOT NULL | non vide |
| `theme` | VARCHAR(200) NOT NULL | non vide |
| `pays_a_id`, `pays_b_id` | UUID NOT NULL → `shared.pays` | CHECK distincts |
| `format` | VARCHAR(10) NOT NULL DEFAULT `'pays'` | CHECK IN (`pays`, `createurs`) |
| `createur_a_id`, `createur_b_id` | UUID NULL → `iam.utilisateur` | CHECK `(format = 'createurs') = (createur_a_id IS NOT NULL AND createur_b_id IS NOT NULL)`, distincts |
| `debut_at` | TIMESTAMPTZ NOT NULL | |
| `duree_minutes` | SMALLINT NOT NULL DEFAULT 5 | CHECK `BETWEEN 3 AND 30` |
| `sprint_secondes` | SMALLINT NOT NULL DEFAULT 60 | CHECK `BETWEEN 30 AND 120` |
| `etat` | VARCHAR(10) NOT NULL DEFAULT `'brouillon'` | CHECK IN (`brouillon`, `publie`, `annule`) |
| `points_a`, `points_b` | INT NOT NULL DEFAULT 0 | |
| `soutiens_a`, `soutiens_b` | INT NOT NULL DEFAULT 0 | |
| `vainqueur` | CHAR(1) NULL | CHECK IN (`a`, `b`) |
| `close_at` | TIMESTAMPTZ NULL | |
| `cree_par`, `created_at`, `updated_at`, `deleted_at` | | |

Index : `(etat, debut_at) WHERE deleted_at IS NULL`.

## `jeu.voix_direct`

| Colonne | Type | Règle |
|---|---|---|
| `match_id` | UUID → `jeu.match_direct` ON DELETE CASCADE | |
| `utilisateur_id` | UUID | |
| `camp` | CHAR(1) NOT NULL | CHECK IN (`a`, `b`) |
| `points` | SMALLINT NOT NULL | CHECK IN (1, 2) |
| `comptee` | BOOLEAN NOT NULL | |
| `pays_id` | UUID NULL | figé |
| `created_at` | TIMESTAMPTZ | |

PK `(match_id, utilisateur_id)`.

## `jeu.grand_quiz`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `titre` | VARCHAR(120) NOT NULL | |
| `debut_at` | TIMESTAMPTZ NOT NULL | |
| `nombre_questions` | SMALLINT NOT NULL DEFAULT 15 | CHECK `BETWEEN 5 AND 30` |
| `duree_question_s` | SMALLINT NOT NULL DEFAULT 10 | CHECK `BETWEEN 8 AND 20` |
| `pause_s` | SMALLINT NOT NULL DEFAULT 5 | CHECK `BETWEEN 3 AND 10` |
| `modules` | VARCHAR(30)[] NOT NULL | non vide |
| `epreuve_ids` | UUID[] NULL | tirées à la publication ; CHECK `cardinality = nombre_questions` quand non NULL |
| `etat` | VARCHAR(10) NOT NULL DEFAULT `'brouillon'` | CHECK IN (`brouillon`, `publie`, `annule`) |
| `derniere_traitee` | SMALLINT NOT NULL DEFAULT 0 | dernière question dont les éliminations sont faites |
| `close_at` | TIMESTAMPTZ NULL | |
| `cree_par`, `created_at`, `updated_at`, `deleted_at` | | |

## `jeu.participant_quiz`

| Colonne | Type | Règle |
|---|---|---|
| `quiz_id`, `utilisateur_id` | | PK |
| `pays_id` | UUID NULL | figé à l'inscription |
| `elimine_a` | SMALLINT NULL | numéro de la question d'élimination |
| `bonnes` | SMALLINT NOT NULL DEFAULT 0 | |
| `inscrit_at` | TIMESTAMPTZ | |

## `jeu.reponse_quiz`

| Colonne | Type | Règle |
|---|---|---|
| `quiz_id`, `utilisateur_id`, `numero` | | PK |
| `proposition` | SMALLINT NOT NULL | |
| `correcte` | BOOLEAN NOT NULL | |
| `created_at` | TIMESTAMPTZ | |

## Élargissements de l'existant

- `jeu.gain.ck_gain_origine` : ajout de `'quiz'`.
- **Distinction** « Champion du Grand Quiz » : règle `jeu_quiz_vainqueur` à 0 point (réputation +3) et badge `jeu_champion_quiz`.
