# Data Model: « Pose le pays » et « Le Tour d'Afrique »

Migration `uafricas_backend/doc/bd/schemas/44_jeu_tour_afrique.sql`. Elle suppose 37, 38, 40, 42 et 43. Elle est **additive et idempotente** (`IF NOT EXISTS`, `ON CONFLICT DO NOTHING`, contraintes recréées par `DROP … IF EXISTS` puis `ADD`) et se joue en un seul temps au déploiement.

## Tables nouvelles

### `jeu.voisinage` : donnée de référence (R6)

| Colonne | Type | Règle |
|---|---|---|
| `pays_id` | UUID | FK `shared.pays`, `ON DELETE CASCADE` |
| `voisin_id` | UUID | FK `shared.pays`, `ON DELETE CASCADE` |

- PK `(pays_id, voisin_id)` ; `CHECK (pays_id <> voisin_id)`.
- Symétrique : chaque paire est insérée dans les deux sens.
- Semée par paires ISO2 (`code_iso2`) : frontières terrestres (Natural Earth) + rattachements des îles.
- Garde de fin de migration (`DO $$ … RAISE EXCEPTION`) : chacun des 55 codes de la carte a au moins un voisin, et le graphe est connexe.

### `jeu.tour` : un par membre (R5)

| Colonne | Type | Règle |
|---|---|---|
| `utilisateur_id` | UUID PK | FK `iam.utilisateur`, `ON DELETE CASCADE` |
| `depart_pays_id` | UUID NOT NULL | FK `shared.pays` |
| `created_at` | TIMESTAMPTZ | `DEFAULT NOW()` |

Écrit à la première lecture du Tour, jamais modifié ensuite.

### `jeu.etape_tour` : progression (R3)

| Colonne | Type | Règle |
|---|---|---|
| `utilisateur_id` | UUID | FK `iam.utilisateur`, `ON DELETE CASCADE` |
| `pays_id` | UUID | FK `shared.pays`, `ON DELETE CASCADE` |
| `etoiles` | SMALLINT NOT NULL DEFAULT 0 | `CHECK (etoiles BETWEEN 0 AND 3)` |
| `tentatives` | SMALLINT NOT NULL DEFAULT 0 | parties d'étape terminées |
| `premiere_reussite_at` | TIMESTAMPTZ | posé la première fois que `etoiles ≥ 1` |
| `updated_at` | TIMESTAMPTZ | |

- PK `(utilisateur_id, pays_id)`.
- Écrite dans `terminer` d'une partie `etape` : `INSERT … ON CONFLICT DO UPDATE SET etoiles = GREATEST(etape_tour.etoiles, EXCLUDED.etoiles), tentatives = tentatives + 1, premiere_reussite_at = COALESCE(etape_tour.premiere_reussite_at, CASE WHEN EXCLUDED.etoiles ≥ 1 THEN NOW() END)`.
- **États dérivés, jamais stockés** : `voile`, `ouvert`, `bientot`, `reussi` (R4).

### `jeu.record_pose` (R8)

| Colonne | Type | Règle |
|---|---|---|
| `utilisateur_id` | UUID | FK `iam.utilisateur`, `ON DELETE CASCADE` |
| `zone` | VARCHAR(10) | `CHECK (zone IN ('afrique','nord','ouest','centre','est','australe'))` |
| `indice` | VARCHAR(10) | `CHECK (indice IN ('nom','capitale','drapeau'))` |
| `bonnes` | SMALLINT NOT NULL | |
| `total` | SMALLINT NOT NULL | `CHECK (bonnes BETWEEN 0 AND total)` |
| `temps_ms` | INT NOT NULL | |
| `partie_id` | UUID | FK `jeu.partie`, `ON DELETE SET NULL` |
| `atteint_at` | TIMESTAMPTZ NOT NULL | |

- PK `(utilisateur_id, zone, indice)`.
- Remplacé seulement si `(bonnes, -temps_ms)` est strictement meilleur.

## Colonnes et contraintes modifiées

### `jeu.partie`

- `+ zone VARCHAR(10)` et `+ indice VARCHAR(10)`, avec les mêmes CHECK de valeurs que `record_pose`.
- `ck_partie_cadre` : `IN ('libre','entrainement','defi','duel','fil','pose','etape')`.
- `+ ck_partie_pose CHECK ((cadre = 'pose') = (zone IS NOT NULL AND indice IS NOT NULL))`.
- `+ ck_partie_etape CHECK (cadre <> 'etape' OR pays_id IS NOT NULL)`.
- Index `idx_partie_ouverte_cadre ON jeu.partie (utilisateur_id, cadre) WHERE etat = 'en_cours'` : la clôture de la partie ouverte d'un même cadre.

### `jeu.reponse`

`cadre` est recopié de la partie. Aucune contrainte de valeur ne porte sur `reponse.cadre` (vérifié dans 37 à 43). Les index uniques partiels `cadre = 'libre'` et `cadre = 'fil'` ne concernent pas les nouveaux cadres, et c'est voulu : `pose` et `etape` se rejouent.

### `jeu.gain`

`ck_gain_origine` : `IN ('partie','defi','duel','concours','quiz','tour')`.

### `jeu.regles`

- `+ prime_etoile_tour SMALLINT NOT NULL DEFAULT 5 CHECK (prime_etoile_tour BETWEEN 0 AND 100)`
- `+ pays_depart_tour_id UUID REFERENCES shared.pays(id)` : renseigné à la migration par `code_iso2 = 'SN'`, modifiable par `PUT /api/admin/jeu/regles`.

## Référentiels d'engagement (0 point, H2)

- `engagement.regle_points` : `jeu_tour_pays_reussi`, « Pays réussi au Tour d'Afrique », 0 point, réputation 0, catégorie `jeux`.
- `engagement.badge` (`actions_comptees` sur `jeu_tour_pays_reussi`) :
  - `jeu_tour_10` : « Voyageur », seuil 10
  - `jeu_tour_27` : « Grand voyageur », seuil 27
  - `jeu_tour_complet` : « Griot du continent », seuil 55

## Dérivation (code, pas de schéma)

Deux formes dans `services/jeu_derivation.rs`, module `afripulse`, type `carte`, source `fiche_pays`, unicité déjà tenue par `(type_source, source_id, forme)` :

| Forme | Énoncé | Média | Condition |
|---|---|---|---|
| `carte_nom` | « Où se trouve {nom} ? Désignez-le sur la carte. » | aucun | pays de la carte du jeu |
| `carte_drapeau` | « Désignez sur la carte le pays de ce drapeau. » | `image`, `fiche_pays.image_drapeau_url` | drapeau renseigné |

`pays_id` et `reponse_pays_id` = le pays de la fiche, comme `carte_capitale`.

## Clés d'idempotence nouvelles

| Clé | Gain | Site |
|---|---|---|
| `decouverte:{uid}:{epreuve_id}` | score de la bonne réponse, cadres `pose` et `etape` | `inscrire_reponse` |
| `tour:{uid}:{pays_id}:{k}` (k = 1..3) | prime d'étoile, origine `tour` | `terminer` (étape) |
| `tour:reussi:{uid}:{pays_id}` | règle `jeu_tour_pays_reussi` (0 point) | `apres_fin_de_partie` |

## Transitions d'état d'un pays du plateau (calculées, R4)

```text
voile ──(un voisin réussi, ou départ)──▶ ouvert ──(étape ≥ 1 étoile)──▶ reussi (1..3★, ne redescend jamais)
  │                                         │
  └──(moins de 5 servables) ────────────────┴──▶ bientot (traversé : ouvre ses propres voisins)
```

Un pays `bientot` qui devient prêt repasse en `ouvert` ou `voile` selon ses voisins, sans écriture.
