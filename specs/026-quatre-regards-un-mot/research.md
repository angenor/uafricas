# Research — 026 Quatre regards, un mot

## R1 — Un nouveau `type_reponse`, pas une nouvelle table d'épreuve

- **Decision** : `type_reponse = 'mot'` sur `jeu.epreuve`, avec des colonnes additives. La réserve de lettres réutilise `propositions` (une lettre par élément, STOCKÉES mélangées) et `solution` (une suite de clés qui épelle le mot) ; les quatre photos sont quatre tableaux alignés (`photos_url`, `photos_alt`, `photos_credit`, `photos_source`).
- **Rationale** : tout le moteur (tirage `SERVABLE_SQL`, horloge, `inscrire_reponse`, `crediter`, revue, signalement, duels, défis, Tour) lit `EpreuveRow` via la seule liste `EPREUVE_COLONNES`. Un type de plus y passe partout sans chemin parallèle. Les tableaux alignés gardent `servir()` synchrone (aucune requête de plus par épreuve servie), comme `propositions`/`valeurs` le font déjà.
- **Alternatives** : table `jeu.epreuve_photo` (une ligne par photo) — plus normalisée, mais oblige à charger en asynchrone dans `servir`, `servir_stable`, la correction et l'admin ; quatre colonnes scalaires `photo1…photo4` — rigide et verbeuse.

## R2 — La réserve : clés opaques, ordre stable

- **Decision** : la réserve est stockée déjà mélangée dans `propositions` ; la clé d'une lettre est son rang dans ce tableau (même règle que ordre/paires, feature 014). `servir` ne remélange PAS une épreuve `mot` : l'ordre stocké est l'ordre servi, identique pour tous (FR-003, duels et défis équitables).
- **Rationale** : le rang ne dit rien du mot puisque le tableau est mélangé à l'écriture ; ne pas remélanger évite d'avoir à graver une graine par partie.
- **Alternatives** : remélanger par partie avec une graine (`servir_stable`) — inutile et casse l'égalité entre joueurs d'un défi.

## R3 — La réponse : des clés, jamais un texte libre

- **Decision** : `ReponseJoueur.lettres: Option<Vec<i16>>` = les clés de la réserve dans l'ordre des cases. `evaluer` refuse (400) une clé inconnue, répétée, ou un nombre de clés ≠ longueur du mot ; sinon il recompose le mot et compare la forme normalisée. Enregistré dans `jeu.reponse.reponse_detail` (déjà là).
- **Rationale** : une réponse ne peut contenir que des lettres réellement offertes (anti-forgeage) ; les lettres en double (BAOBAB) sont équivalentes puisque la comparaison porte sur les lettres et non sur les clés.
- **Alternatives** : envoyer la chaîne tapée — permettrait de répondre hors réserve, et donc de deviner le mot sans le jeu.

## R4 — Normalisation

- **Decision** : `normaliser_mot` (Rust) : décomposition Unicode NFD, suppression des diacritiques, majuscules, suppression de tout ce qui n'est pas A–Z (espaces, tirets, apostrophes). Le mot affiché (`mot`) garde sa graphie (« pain de singe », « Éthiopie »). La création refuse un mot dont la forme normalisée sort de 3–12 lettres ou qui contient un caractère hors latin (ɛ, ɔ, ŋ) après normalisation.
- **Rationale** : FR-004 et FR-016 ; un seul point de normalisation, partagé par l'écriture (réserve) et le jugement.
- **Dépendance** : `unicode-normalization` est déjà présent dans `Cargo.lock` par transitivité ; on l'ajoute en dépendance directe (crate pure Rust, sans effet au déploiement). À défaut, une table de correspondance des voyelles accentuées françaises suffit.

## R5 — Indices : une table, un coût en pourcentage, appliqué au crédit

- **Decision** : table `jeu.indice_mot (partie_id, rang, nature, nombre, cout_pct)`, clé `(partie_id, rang, nature)`. `POST /api/jeu/parties/{id}/indices` (`{ rang, nature: 'lettre' | 'intrus' }`) vérifie : partie en cours du membre, rang affiché, épreuve `mot`, temps non écoulé, cadre ≠ `duel`, plafond (lettre ≤ 2, intrus ≤ 1). Il renvoie l'état des indices de l'épreuve (lettres révélées `{position, cle}`, intrus `[cle]`, coût cumulé). `inscrire_reponse` applique `montant = base × multiplicateur × (100 − Σcout_pct) / 100`, plancher 0, dans les deux branches de crédit (découverte et réponse).
- **Rationale** : idempotent par la clé primaire (un rejeu ne facture pas deux fois, FR-010) ; l'état revient avec l'épreuve présentée, donc survit au rechargement. Le coût en pourcentage s'adapte à la difficulté et au multiplicateur de la Journée d'un pays.
- **Choix des lettres révélées** : la position suivante non révélée, en partant de la première ; la clé renvoyée est une clé de la réserve portant cette lettre et pas encore révélée (doublons gérés).
- **Duels** : refusés en 409 (le duel se gagne au compte des bonnes réponses ; un indice y serait gratuit). Duel direct : aucune route, l'écran ne propose pas d'indice.
- **Alternatives** : coût en points fixes — injuste entre difficultés ; coût sur l'engagement — interdit (FR-009, décision H2 de la 014).

## R6 — Un module `regards`, pour l'entrée dédiée

- **Decision** : nouveau module `jeu.module ('regards', 'Quatre regards', '/activites', 'eye', 5)`. Toutes les épreuves `mot` y appartiennent ; la page existante `/activites/[module]` sert l'entrée dédiée (FR-023), `POST /api/jeu/parties { module: 'regards' }` lance la partie sans changement d'API.
- **Rationale** : le module est déjà l'unité de « jouer à X » (page, compteurs, ouverture/fermeture). Aucune route ni filtre nouveau.
- **Alternatives** : filtre `type_reponse` sur la création de partie — nouvelle API pour le même résultat.

## R7 — Temps et média

- **Decision** : `delai_ms` ajoute `MARGE_MEDIA_MS` et la majoration ordre/paires au type `mot` (quatre photos à charger, un mot à composer).
- **Exclusions** : le Grand Quiz tire déjà des `choix` sans média ; le Vrai ou fake est un `choix` du fil. Aucune modification.

## R8 — Correction et anti-fuite

- **Decision** : `Solution` gagne `mot`, `mot_langue`, `mot_traduction` ; `Correction` gagne `credits_photos: Vec<{credit, source}>`. `EpreuveServie` gagne `photos: [{url, alternative}]` et `nb_lettres`. Les URL sont opaques (`/uploads/jeu/images/<uuid>.<ext>`) ; `photos_alt` est saisi neutre et relu à la revue. `enonce` vaut « Qu'ont-ils en commun ? » (champ obligatoire du schéma).
- **Revue** : colonne `mot_absent_confirme BOOLEAN`, exigée par `CHECK` pour `etat = 'jouable'` d'une épreuve `mot`, remise à `FALSE` (et l'épreuve repasse `a_revoir`) quand le mot ou une photo change (FR-018, FR-019).

## R9 — Contenu de départ

- **Decision** : `seeds/outils/quatre_regards.json` (mots, explications, langues, références aux fichiers de `public/medias-jeu/catalogue.json`) → `seeds/outils/generer_018_quatre_regards.py` → `seeds/018_jeu_quatre_regards.{sh,sql}`. Le `.sh` copie les images vers `uploads/jeu/images/` sous un nom opaque dérivé de façon déterministe (empreinte du fichier source), en retirant les métadonnées (ffmpeg, comme la 014) ; le `.sql` insère par clé naturelle (`mot` normalisé + module), `ON CONFLICT DO NOTHING`, réserve mélangée par graine fixe pour rester stable au rejeu.
- **Rationale** : même circuit que 014–016, idempotent, crédité, sans UUID en dur.
