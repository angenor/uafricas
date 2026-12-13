-- ════════════════════════════════════════════════════════════════════════════
-- AFRICANS-WORLD — Engagement : assainissement avant mise en avant (Lot 0)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 35c à 35g (barème, badges, partage externe, recadrage, cadeaux).
-- Opération de DONNÉES uniquement : aucune table, aucune colonne, aucun type.
-- Idempotente, rejouable sans effet.
--
-- 1. `paiement_reel_actif` remis à FALSE : le paiement reste simulé tant que
--    CinetPay n'est pas branché (le code refuse désormais de l'activer).
-- 2. Plafonds sur les J'aime et les partages reçus : livrés illimités par 35f,
--    ils laissaient n'importe quelle ferme de comptes hisser un membre au
--    statut Platinum. Seuls les plafonds encore NULL sont posés : une valeur
--    déjà réglée en back-office n'est jamais écrasée.
-- 3. Règles de contribution réactivées À ZÉRO POINT : elles redeviennent
--    COMPTÉES par les badges sans rapporter de points, sur le modèle des règles
--    de jeu de 37. Le recadrage en 3 sources (008) n'est pas remis en cause.
-- 4. Badges recâblés : les 7 badges dont la condition ne pouvait plus se
--    réaliser depuis 35f retrouvent une condition atteignable, et le statut
--    Gold reçoit enfin le sien.
-- 5. Attribution rétroactive, sans notification (même règle que 35d).
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. Paiement réel ────────────────────────────────────────────────────────
UPDATE engagement.parametre_monetisation
   SET paiement_reel_actif = FALSE, updated_at = NOW()
 WHERE paiement_reel_actif = TRUE;

-- ── 2. Plafonds (en POINTS, pas en occurrences : 1 J'aime = 1 point) ────────
-- Un mouvement écrêté reste journalisé (`plafond_atteint = TRUE`) : il continue
-- de compter pour les badges, seul le solde cesse de monter.
UPDATE engagement.regle_points SET plafond_journalier = 50,  updated_at = NOW()
 WHERE type_action = 'jaime_recu'   AND plafond_journalier IS NULL;
UPDATE engagement.regle_points SET plafond_mensuel    = 600, updated_at = NOW()
 WHERE type_action = 'jaime_recu'   AND plafond_mensuel    IS NULL;
UPDATE engagement.regle_points SET plafond_journalier = 20,  updated_at = NOW()
 WHERE type_action = 'partage_recu' AND plafond_journalier IS NULL;
UPDATE engagement.regle_points SET plafond_mensuel    = 250, updated_at = NOW()
 WHERE type_action = 'partage_recu' AND plafond_mensuel    IS NULL;

-- ── 3. Règles comptées par les badges, à zéro point ────────────────────────
-- Montants d'avant 35f, pour mémoire (35f les avait conservés en vue d'une
-- réactivation) : contribution_validee +2, factcheck_valide +3 (réputation +1),
-- proposition_media_validee +5 (réputation +1). La réputation est gardée telle
-- quelle : elle ne touche ni le solde ni le statut.
UPDATE engagement.regle_points
   SET points = 0, actif = TRUE, updated_at = NOW()
 WHERE type_action IN ('contribution_validee', 'factcheck_valide', 'proposition_media_validee')
   AND (points <> 0 OR actif = FALSE);

-- ── 4. Badges ───────────────────────────────────────────────────────────────
-- Premier pas, Conteur, Pilier, Vérificateur : condition inchangée, redevenue
-- atteignable par l'étape 3.

UPDATE engagement.badge
   SET type_condition = 'actions_comptees', parametre_action = 'jaime_recu',
       parametre_categorie_id = NULL, seuil = 500,
       description = '500 « j''aime » reçus sur vos contenus.', updated_at = NOW()
 WHERE code = 'voix_qui_porte' AND type_condition = 'palier_popularite';

UPDATE engagement.badge
   SET type_condition = 'actions_comptees', parametre_action = 'proposition_media_validee',
       parametre_categorie_id = NULL, seuil = 1,
       description = 'Une chaîne, une station ou une émission proposée et validée.',
       updated_at = NOW()
 WHERE code = 'batisseur_medias' AND type_condition = 'points_categorie';

UPDATE engagement.badge
   SET parametre_action = 'partage_recu', seuil = 25,
       description = 'Vos contenus partagés 25 fois par d''autres membres.', updated_at = NOW()
 WHERE code = 'ambassadeur' AND parametre_action = 'partage_externe_5reseaux';

-- Statut Gold : intercalé entre Premium (8) et Platinum, qui recule d'un rang.
UPDATE engagement.badge SET ordre = 11, updated_at = NOW()
 WHERE code = 'distinction_editoriale' AND ordre = 10;
UPDATE engagement.badge SET ordre = 10, updated_at = NOW()
 WHERE code = 'statut_platinum' AND ordre = 9;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel,
     type_condition, parametre_niveau_code)
VALUES ('statut_gold', 'Membre Gold', 'Avoir atteint le statut Gold.',
        'yellow', 'medal', 9, FALSE,
        'niveau_atteint'::engagement.type_condition_badge, 'gold')
ON CONFLICT (code) DO NOTHING;

-- ── 5. Attribution rétroactive (origine `retroactif`, aucune notification) ──
-- Les mouvements antérieurs à 35f (contributions et vérifications créditées
-- quand ces règles rapportaient des points) comptent eux aussi.
INSERT INTO engagement.badge_obtenu (utilisateur_id, badge_id, origine)
SELECT m.utilisateur_id, b.id, 'retroactif'::engagement.origine_badge
  FROM engagement.badge b
  JOIN engagement.mouvement_points m ON m.type_action = b.parametre_action
 WHERE b.manuel = FALSE AND b.actif = TRUE AND b.type_condition = 'actions_comptees'
 GROUP BY m.utilisateur_id, b.id, b.seuil
HAVING COUNT(*) >= b.seuil
ON CONFLICT (utilisateur_id, badge_id) DO NOTHING;

INSERT INTO engagement.badge_obtenu (utilisateur_id, badge_id, origine)
SELECT c.utilisateur_id, b.id, 'retroactif'::engagement.origine_badge
  FROM engagement.badge b
  JOIN engagement.niveau cible ON cible.code = b.parametre_niveau_code
  JOIN engagement.compte c ON TRUE
  JOIN engagement.niveau courant ON courant.code = c.niveau_code
 WHERE b.manuel = FALSE AND b.actif = TRUE AND b.type_condition = 'niveau_atteint'
   AND courant.ordre >= cible.ordre
ON CONFLICT (utilisateur_id, badge_id) DO NOTHING;

COMMIT;
