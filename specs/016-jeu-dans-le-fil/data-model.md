# Modèle de données : le jeu entre dans le fil (016)

**Migration** : `uafricas_backend/doc/bd/schemas/40_jeu_fil.sql`, additive. Elle suppose `37_jeu.sql` et `38_jeu_concours.sql` ; `39` n'est pas requise. Elle est idempotente (`IF NOT EXISTS`, `DO $$ … duplicate_object`).

Tout vit dans le schéma `jeu`, comme le reste des activités.

## 1. `jeu.bataille`

Un thème de vote « Qui l'emporte ? ».

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | `uuid_generate_v4()` |
| `titre` | VARCHAR(120) NOT NULL | CHECK `btrim(titre) <> ''` |
| `question` | VARCHAR(160) NOT NULL | CHECK `btrim(question) <> ''` (ex. « Quel plat te donne le plus envie ? ») |
| `duree_manche_heures` | SMALLINT NOT NULL DEFAULT 24 | CHECK `BETWEEN 6 AND 72` (FR-001) |
| `projet_servi` | SMALLINT NULL | CHECK `BETWEEN 1 AND 10` (R12) |
| `etat` | VARCHAR(10) NOT NULL DEFAULT `'brouillon'` | CHECK IN (`brouillon`, `publiee`, `suspendue`, `terminee`) |
| `champion_id` | UUID NULL → `jeu.photo_bataille(id)` ON DELETE SET NULL | posé à la terminaison (FR-008) |
| `terminee_at` | TIMESTAMPTZ NULL | CHECK `(etat = 'terminee') = (terminee_at IS NOT NULL)` |
| `cree_par` | UUID NOT NULL → `iam.utilisateur(id)` | |
| `created_at`, `updated_at` | TIMESTAMPTZ NOT NULL DEFAULT NOW() | |
| `deleted_at` | TIMESTAMPTZ NULL | suppression douce |

**Transitions** :
- `brouillon` → `publiee` : au moins 2 photos présentables (FR-004) ; l'API vérifie, puis la première manche s'ouvre à la lecture suivante.
- `publiee` ↔ `suspendue` : une manche ouverte reste ouverte, mais aucune lecture publique ne la sert ni ne la résout (FR-004, US3-4).
- `publiee` → `terminee` : file épuisée (R4) ; `champion_id` = tenant.
- `terminee` → `publiee` : ajout de photo (relance, US2-5).

Index : `(etat) WHERE deleted_at IS NULL`.

## 2. `jeu.photo_bataille`

Une image en lice. Elle POSSÈDE ses fichiers (R8).

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `bataille_id` | UUID NOT NULL → `jeu.bataille(id)` ON DELETE CASCADE | |
| `libelle` | VARCHAR(80) NOT NULL | CHECK `btrim(libelle) <> ''` (FR-002) |
| `type_source` | VARCHAR(30) NULL | CHECK IN (`recette_culinaire`, `site_touristique`, `personnalite_connue`) : mêmes valeurs que `jeu.v_source` |
| `source_id` | UUID NULL | CHECK `(type_source IS NULL) = (source_id IS NULL)` |
| `image_url` | VARCHAR(500) NOT NULL | copie grand format sous `/uploads/jeu/batailles/` |
| `vignette_url` | VARCHAR(500) NOT NULL | vignette de 480 px (FR-027) |
| `rang` | INT NOT NULL | ordre dans la file ; UNIQUE `(bataille_id, rang)` DEFERRABLE INITIALLY DEFERRED (réordonnancement en une transaction) |
| `a_concouru` | BOOLEAN NOT NULL DEFAULT FALSE | R4 |
| `elo` | DOUBLE PRECISION NOT NULL DEFAULT 1000 | R5 |
| `manches_jouees` | INT NOT NULL DEFAULT 0 | |
| `manches_gagnees` | INT NOT NULL DEFAULT 0 | |
| `serie` | INT NOT NULL DEFAULT 0 | victoires d'affilée comme tenant (FR-007) |
| `retiree_at` | TIMESTAMPTZ NULL | retrait par l'administration |
| `created_at` | TIMESTAMPTZ NOT NULL DEFAULT NOW() | |

**Présentable** = `retiree_at IS NULL AND (type_source IS NULL OR COALESCE(v_source.visible, FALSE))`, en jointure externe sur `jeu.v_source (type_source, source_id)`. C'est la même règle que `SERVABLE_SQL`, sans l'empreinte : une recette dont on corrige le texte reste présentable.

## 3. `jeu.manche_bataille`

L'affrontement d'un tenant et d'un challenger.

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `bataille_id` | UUID NOT NULL → `jeu.bataille(id)` ON DELETE CASCADE | |
| `numero` | INT NOT NULL | 1, 2, 3… ; UNIQUE `(bataille_id, numero)` |
| `tenant_id` | UUID NOT NULL → `jeu.photo_bataille(id)` ON DELETE CASCADE | |
| `challenger_id` | UUID NOT NULL → `jeu.photo_bataille(id)` ON DELETE CASCADE | CHECK `tenant_id <> challenger_id` |
| `ouverte_at` | TIMESTAMPTZ NOT NULL DEFAULT NOW() | |
| `echeance_at` | TIMESTAMPTZ NOT NULL | `ouverte_at + duree_manche_heures`, figé à l'ouverture |
| `close_at` | TIMESTAMPTZ NULL | |
| `issue` | VARCHAR(12) NULL | CHECK IN (`tenant`, `challenger`, `egalite`, `sans_voix`, `annulee`) ; CHECK `(close_at IS NULL) = (issue IS NULL)` |
| `gagnant_id` | UUID NULL → `jeu.photo_bataille(id)` | NULL si `egalite`, `sans_voix` ou `annulee` |
| `voix_tenant`, `voix_challenger` | INT NOT NULL DEFAULT 0 | voix COMPTÉES, tenues dans la transaction du vote |

- **Index unique partiel** : `(bataille_id) WHERE close_at IS NULL`. C'est la ceinture de « une manche ouverte par bataille » (FR-005).
- **Index** : `(close_at DESC) WHERE close_at IS NOT NULL`, pour les cartes de résultat.
- **`annulee`** : une photo est devenue non présentable en cours de manche (FR-014, R4).

## 4. `jeu.voix_bataille`

Le choix d'un membre dans une manche.

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `manche_id` | UUID NOT NULL → `jeu.manche_bataille(id)` ON DELETE CASCADE | |
| `utilisateur_id` | UUID NOT NULL → `iam.utilisateur(id)` ON DELETE CASCADE | |
| `photo_id` | UUID NOT NULL → `jeu.photo_bataille(id)` ON DELETE CASCADE | doit être le tenant ou le challenger de la manche (vérifié par l'API) |
| `comptee` | BOOLEAN NOT NULL | R6 |
| `pays_id` | UUID NULL → `shared.pays(id)` ON DELETE SET NULL | figé à l'écriture (R7) |
| `created_at` | TIMESTAMPTZ NOT NULL DEFAULT NOW() | |

- **UNIQUE `(manche_id, utilisateur_id)`** : un seul vote, verrou d'idempotence (FR-009, FR-029, SC-004).
- **Index** : `(manche_id, photo_id) WHERE comptee`.

## 5. Élargissements de l'existant

- `jeu.partie.ck_partie_cadre` : ajout de `'fil'` (R9), par `DROP CONSTRAINT IF EXISTS` puis `ADD`.
- `jeu.reponse` : nouvel index unique partiel `uq_reponse_fil (utilisateur_id, epreuve_id) WHERE cadre = 'fil'`.
- `jeu.gain` : inchangé (origine `'partie'`).

## 6. Vues calculées, non stockées

- **Carte de jeu du fil** : construite par `GET /api/jeu/fil` (voir `contracts/api.md`).
- **Classement d'une bataille** : photos présentables ou non retirées, triées par `elo DESC`, avec `manches_jouees` et `manches_gagnees`.
- **Pays majoritaire** d'une photo dans une manche (R7) :

  ```sql
  SELECT pays_id FROM jeu.voix_bataille
   WHERE manche_id = $1 AND photo_id = $2 AND comptee AND pays_id IS NOT NULL
   GROUP BY pays_id ORDER BY COUNT(*) DESC, MIN(created_at) LIMIT 1
  ```

## 7. Audit (Principe VII)

`audit::log_action` sur chaque mutation d'administration :
- `BATAILLE_CREEE`, `BATAILLE_MODIFIEE`, `BATAILLE_PUBLIEE`, `BATAILLE_SUSPENDUE`, `BATAILLE_REPRISE`, `BATAILLE_SUPPRIMEE` ;
- `PHOTO_BATAILLE_AJOUTEE`, `PHOTO_BATAILLE_RETIREE`, `FILE_BATAILLE_REORDONNEE`.

Les votes ne sont pas audités : ils ont leur journal propre, `voix_bataille`, comme les voix de concours.

## 8. Permissions

Les routes d'administration exigent `jeu.gerer` (existante depuis 37). Aucune permission nouvelle.
