# Modèle de données : Contes du terroir (027)

Migration **`52_jeu_contes.sql`** : additive, idempotente. Elle suppose les migrations 37, 38, 44, 46 et 47 ; le numéro 51 est réservé à la feature 026. Elle vit dans le schéma `jeu` et suit les conventions de la base : UUID v4, `TIMESTAMPTZ`, suppression douce par `deleted_at` sur les objets éditoriaux, CHECK plutôt qu'enum.

`LICENCE` désigne partout la liste fermée de la migration 47 : `domaine_public`, `cc0`, `cc_by`, `cc_by_sa`, `cession`.

---

## 1. `jeu.conte`

| Colonne | Type | Règle |
|---|---|---|
| `id` | UUID PK | |
| `slug` | VARCHAR(160) | unique hors supprimés, `^[a-z0-9]+(-[a-z0-9]+)*$` |
| `titre` | VARCHAR(200) | non vide |
| `accroche` | VARCHAR(300) | |
| `duree_minutes` | SMALLINT | 1–60, défaut 10 |
| `couverture_url`, `vignette_url` | VARCHAR(500) | requises à la soumission |
| `morale` | TEXT | requise à la soumission |
| `morales_leurres` | TEXT[] | 2–3 phrases distinctes de la morale, requises à la soumission (R3) |
| `proverbe_id` | UUID → `culture.codimoi(id)` ON DELETE SET NULL | facultatif, type `proverbe` vérifié par l'API |
| **Provenance** | | |
| `peuple` | VARCHAR(160) | requis à la soumission |
| `langue` | VARCHAR(80) | requise à la soumission |
| `region` | VARCHAR(20) | `ouest`, `centre`, `est`, `nord`, `australe` ; requise si aucun pays |
| `type_source` | VARCHAR(16) | `collecte_orale`, `archive`, `reecriture` |
| `references_sources` | TEXT | requises pour `archive` et `reecriture` |
| `auteur_reecriture` | VARCHAR(200) | requis pour `reecriture` |
| `conteur`, `collecteur` | VARCHAR(200) | requis pour `collecte_orale` |
| `date_collecte` | DATE | requise pour `collecte_orale` |
| `consentement_atteste` | BOOLEAN | doit être vrai pour `collecte_orale` |
| `licence_texte` | VARCHAR(16) | `LICENCE`, requise |
| `contexte_recit` | TEXT | requis : quand et pourquoi on le raconte |
| `formule_ouverture`, `formule_cloture` | VARCHAR(300) | facultatives |
| `formule_ouverture_langue`, `formule_cloture_langue` | VARCHAR(300) | facultatives (texte en langue) |
| **Cycle** | | |
| `etat` | VARCHAR(14) | `brouillon`, `en_relecture`, `approuve`, `publie`, `retire` |
| `publie_at` | TIMESTAMPTZ | requise si `publie` |
| `motif_retrait` | VARCHAR(12) | `source`, `contenu`, `autre` ; requis si `retire` |
| `cree_par` | UUID → `iam.utilisateur` | |
| `created_at`, `updated_at`, `deleted_at` | TIMESTAMPTZ | |

**CHECK clés.**
- `ck_conte_soumis`, hors brouillon :
  - `peuple`, `langue`, `type_source`, `licence_texte`, `contexte_recit`, `morale`, `couverture_url` non vides ;
  - et `cardinality(morales_leurres) BETWEEN 2 AND 3`.
- `ck_conte_collecte` : `type_source <> 'collecte_orale' OR (conteur, collecteur, date_collecte non nuls AND consentement_atteste)`, appliqué hors brouillon.
- `ck_conte_reecriture` : `type_source <> 'reecriture' OR (auteur_reecriture AND references_sources non vides)`, appliqué hors brouillon.
- `ck_conte_publie` : `etat <> 'publie' OR publie_at IS NOT NULL`.
- `ck_conte_retire` : `(etat = 'retire') = (motif_retrait IS NOT NULL)`.

## 2. `jeu.conte_pays`

`(conte_id → conte ON DELETE CASCADE, pays_id → shared.pays, principal BOOLEAN)`, clé primaire `(conte_id, pays_id)`. Index unique partiel `(conte_id) WHERE principal` : au plus un pays principal. Le pays principal alimente la forme `conte_peuple_carte` (R3).

## 3. `jeu.personnage_conte` (répertoire)

| Colonne | Règle |
|---|---|
| `id`, `slug` (unique) | |
| `nom` VARCHAR(120) | non vide |
| `nom_langue` VARCHAR(120), `langue` VARCHAR(80) | facultatifs |
| `trait` VARCHAR(80) | non vide (ex. « la ruse ») |
| `symbolique` TEXT | non vide |
| `tradition` VARCHAR(160) | peuple ou aire culturelle |
| `silhouette_url` VARCHAR(500) | WebP avec transparence (R6) |
| `credit_auteur`, `licence` (`LICENCE`), `credit_source_url` | requis si `silhouette_url` |
| `created_at`, `updated_at`, `deleted_at` | |

## 4. `jeu.scene_conte`

| Colonne | Règle |
|---|---|
| `id`, `conte_id → conte ON DELETE CASCADE`, `ordre` ≥ 1 | unique `(conte_id, ordre)` hors supprimées |
| `titre` VARCHAR(160) | non vide (sert à la forme `conte_ordre_scenes`) |
| `texte_alternatif` TEXT | non vide (FR-028) |
| `fond_url`, `milieu_url`, `avant_url` VARCHAR(500) | fond requis à la soumission, milieu et avant facultatifs |
| `largeur`, `hauteur` INT | dimensions du plan médian (ou du fond s'il n'y a pas de milieu) ; repère de `u, v` |
| `credit_auteur`, `licence` (`LICENCE`), `credit_source_url` | requis à la soumission (crédit du décor) |
| `poids_octets` INT | somme des couches, pour l'alerte « au-delà de 450 Ko » (R6) |
| `savez_vous` TEXT | facultatif (FR-011) |
| `savez_vous_mot`, `savez_vous_traduction` VARCHAR(120) | facultatifs (mot en langue) |

Un conte publiable a de 5 à 8 scènes non supprimées. La garde est dans l'API au moment de soumettre, nommée dans la réponse 400.

## 5. `jeu.fragment_conte`

| Colonne | Règle |
|---|---|
| `id`, `scene_id → scene_conte ON DELETE CASCADE`, `ordre` ≥ 1 | unique `(scene_id, ordre)` |
| `moment` VARCHAR(12) | `avant_pari` (défaut) ou `apres_pari` (R4) |
| `texte` TEXT | non vide |
| `texte_langue` TEXT | facultatif (transcription en langue) |
| `audio_url`, `audio_langue_url` VARCHAR(500) | facultatifs, MP3 sans métadonnées (R5) |
| `credit_voix`, `licence_voix` (`LICENCE`) | requis si un audio est présent |

`ck_fragment_voix` : `(audio_url IS NULL AND audio_langue_url IS NULL) OR (credit_voix non vide AND licence_voix IS NOT NULL)`.

Une scène **sans pari** n'a que des fragments `avant_pari` (garde API). Une scène **avec pari** a au moins un fragment de chaque moment.

## 6. `jeu.scene_personnage`

`(scene_id → scene_conte ON DELETE CASCADE, personnage_id → personnage_conte, u REAL, v REAL, echelle REAL DEFAULT 1, miroir BOOLEAN DEFAULT FALSE)`, clé primaire `(scene_id, personnage_id)`.
- `u, v ∈ [0, 1]` sur le plan médian.
- `echelle ∈ [0.2, 3]`.

## 7. `jeu.pari_conte`

| Colonne | Règle |
|---|---|
| `id`, `scene_id → scene_conte ON DELETE CASCADE` | **unique `(scene_id)`** : au plus un pari par scène (FR-013) |
| `question` VARCHAR(300) | non vide |
| `suites` TEXT[] | 2–4, **stockées mélangées** (R4) |
| `bonne_suite` SMALLINT | `BETWEEN 1 AND cardinality(suites)` |

## 8. `jeu.detail_conte`

Calqué sur `jeu.point_interet`. Les colonnes sont `scene_id`, `ordre`, `libelle`, `indice`, `indice_renforce`, `explication`, `u`, `v` et `tolerance`.
- `tolerance` est un pourcentage de la largeur, entre 1 et 20.
- Au plus 3 détails par scène (garde API, FR-012).
- Tous comptent dans les étoiles : pas de détail facultatif, à la différence des visites, pour rester simple.

## 9. `jeu.variante_conte` et `jeu.variante_pays`

- `variante_conte (id, conte_id → conte ON DELETE CASCADE, ordre, peuple VARCHAR(160), resume TEXT, source TEXT)` : tous non vides.
- `variante_pays (variante_id → variante_conte ON DELETE CASCADE, pays_id → shared.pays)`, clé primaire composée.

## 10. `jeu.conte_epreuve`

`(conte_id, epreuve_id → jeu.epreuve ON DELETE CASCADE, ordre)` : les épreuves **saisies** liées à la main (R2), en plus des dérivées, qui se retrouvent par `type_source = 'conte' AND source_id = conte.id`.

## 11. `jeu.relecture_conte` (journal)

| Colonne | Règle |
|---|---|
| `id`, `conte_id → conte`, `relecteur_id → iam.utilisateur` | |
| `qualite` VARCHAR(160) | non vide (ex. « conteuse akan, Kumasi ») |
| `decision` VARCHAR(10) | `approuve`, `renvoye` |
| `motif` TEXT | requis si `renvoye` |
| `atteste_non_sacre` BOOLEAN | doit être vrai si `approuve` (FR-037) |
| `empreinte` VARCHAR(32) | `jeu.empreinte_conte(conte_id)` au moment de la décision |
| `created_at` | |

Ce journal n'est jamais modifié ni supprimé. « Dernière approbation » = la ligne `approuve` la plus récente du conte.

## 12. Fonction `jeu.empreinte_conte(uuid) RETURNS varchar(32)`

`md5` de la concaténation ordonnée de :
- la provenance (toutes les colonnes de la section « Provenance ») ;
- la morale et les leurres, le proverbe lié ;
- les pays triés ;
- pour chaque scène par ordre : le titre, les fragments (moment, texte, texte en langue), le « Le saviez-vous ? », le pari (question, suites, bonne suite), les personnages placés (id, u, v) ;
- les variantes (peuple, résumé, source, pays).

**Hors empreinte** : les médias (couches, silhouettes, audio), les crédits de médias, les fiches du répertoire (R7, R8). `STABLE`, écrite en SQL.

**Servabilité** (`jeu.conte_servable(uuid) RETURNS boolean`) : `etat = 'publie' AND deleted_at IS NULL AND` la dernière approbation porte `empreinte_conte(id)`.

## 13. Lecture d'un membre

`jeu.lecture_conte` :

| Colonne | Règle |
|---|---|
| `id`, `utilisateur_id`, `conte_id`, `partie_id → jeu.partie ON DELETE SET NULL` | |
| `etat` | `en_cours`, `terminee` ; `terminee_at` ssi `terminee` |
| `etoiles` 0–3, `bonnes`, `comptees`, `paris_justes`, `paris_faits` | figés à la fin |
| `commencee_at`, `terminee_at` | |

Index unique partiel `(utilisateur_id, conte_id) WHERE etat = 'en_cours'`, et index carnet `(utilisateur_id) WHERE etat = 'terminee'`.

Avancement :
- `jeu.scene_lecture (lecture_id, scene_id, essais_manques ≥ 0, franchie_at)`, clé primaire composée ;
- `jeu.detail_lecture (lecture_id, detail_id, issue IN ('trouve','passe'), at)`, clé primaire composée ;
- `jeu.pari_lecture (lecture_id, pari_id, choix SMALLINT, juste BOOLEAN, at)`, clé primaire composée : le premier choix gagne (R4).

**Déduits, jamais stockés** : la scène courante (première non franchie), l'entrée de carnet (meilleures étoiles et première `terminee_at` par conte), le nombre de contes terminés.

## 14. Signalement

`jeu.signalement_conte (id, conte_id, utilisateur_id, motif IN ('sacre','inexact','irrespectueux','droits','autre'), texte, traite_at, traite_par, created_at)`, unique `(conte_id, utilisateur_id)`. Aucun seuil de suspension (R10).

## 15. Socle du jeu étendu

- `jeu.module` : ligne `('contes', 'Contes du terroir', '/activites/contes', …)`.
- `ck_partie_cadre` : ajoute `conte`.
- `ck_gain_origine` : ajoute `conte`.
- `jeu.regles` : `prime_conte SMALLINT DEFAULT 30` et `prime_etoile_conte SMALLINT DEFAULT 15`, chacune `BETWEEN 0 AND 1000`.
- `jeu.v_source` : branche `conte` (visible si `etat IN ('approuve','publie')` et non supprimé, empreinte de dérivation R3, `pays_id` = pays principal). Les empreintes des autres sources sont relevées avant la nouvelle définition de la vue puis réalignées, avec la recette déjà écrite dans la migration 37.
- `iam.permission` : `('Relire les contes', 'conte.relire', 'conte', 'relire')`, rattachée au rôle `super_admin`.
- `engagement.regle_points` : `jeu_conte_termine` (0 point).
- `engagement.badge` : `jeu_conte_1`, `jeu_conte_5`, `jeu_conte_15` (R11).

## Transitions et gardes (API)

| Action | Depuis | Vers | Gardes |
|---|---|---|---|
| soumettre | `brouillon` | `en_relecture` | 5–8 scènes ; chaque scène a un fond, un crédit et un texte de remplacement ; ≥ 1 personnage dans le conte ; un pari ⇒ fragments des deux moments ; provenance complète (sinon 400 avec la liste) |
| renvoyer | `en_relecture` | `brouillon` | permission `conte.relire`, motif, qualité |
| approuver | `en_relecture` | `approuve` | permission `conte.relire`, qualité, attestation, relecteur ≠ auteur sauf `CONTE_AUTO_RELECTURE` |
| publier | `approuve` | `publie` | dernière approbation = empreinte courante ; ≥ 3 épreuves servables pour le quiz |
| modifier le contenu | `publie` ou `approuve` | `en_relecture` | automatique, et rattrapé par la servabilité (R8) |
| retirer | `approuve` ou `publie` | `retire` | motif ; `source` ⇒ fichiers audio supprimés (R10) |

Toute transition est journalisée par `audit::log_action` :

| Action | Code |
|---|---|
| créer | `CONTE_CREE` |
| modifier | `CONTE_MODIFIE` |
| soumettre | `CONTE_SOUMIS` |
| approuver | `CONTE_APPROUVE` |
| renvoyer | `CONTE_RENVOYE` |
| publier | `CONTE_PUBLIE` |
| retirer | `CONTE_RETIRE` |
| téléverser un média | `MEDIA_CONTE_TELEVERSE` |
| modifier un personnage | `PERSONNAGE_CONTE_MODIFIE` |
