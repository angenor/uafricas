-- ════════════════════════════════════════════════════════════════════
-- 96a_humantech_rappels.sql — rappels avant une rencontre, salle de visio,
-- libellé corrigé.
-- ════════════════════════════════════════════════════════════════════
--
--  Additive et rejouable. Suppose 96_humantech et 39b_i18n_seed.
--
--  • Deux rappels par rencontre acceptée, aux deux personnes : la veille
--    (24 h avant) et 15 minutes avant. Chaque colonne est posée par un seul
--    `UPDATE … WHERE … IS NULL RETURNING` AVANT l'envoi : deux tournées ne
--    préviennent jamais deux fois (services/humantech_rappels.rs).
--  • `iam.humantech_duree_minutes` : la durée choisie, en minutes, pour
--    borner la salle de visio (ouverte 10 minutes avant, fermée 30 minutes
--    après la fin prévue).
--  • « Écoute par la modération » devient « En cours d'écoute » : 39b ne
--    réécrit jamais une valeur déjà semée.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

ALTER TABLE iam.humantech_rencontre ADD COLUMN IF NOT EXISTS rappel_veille_at TIMESTAMPTZ;
ALTER TABLE iam.humantech_rencontre ADD COLUMN IF NOT EXISTS rappel_at TIMESTAMPTZ;

-- La tournée ne lit que les rencontres acceptées à venir.
CREATE INDEX IF NOT EXISTS idx_humantech_rencontre_a_rappeler
    ON iam.humantech_rencontre (debut_at)
    WHERE statut = 'acceptee' AND rappel_at IS NULL;

CREATE OR REPLACE FUNCTION iam.humantech_duree_minutes(duree TEXT)
RETURNS INTEGER
LANGUAGE sql IMMUTABLE AS $$
    SELECT CASE duree
        WHEN '30 min' THEN 30
        WHEN '1 h'    THEN 60
        WHEN '1 h 30' THEN 90
        ELSE 120
    END
$$;

UPDATE shared.cle_traduction
   SET valeur_source = 'En cours d''écoute', updated_at = NOW()
 WHERE cle = 'bibliotheque.espace_humantech.recit_statut.en_attente'
   AND valeur_source = 'Écoute par la modération';

UPDATE shared.traduction
   SET valeur = 'En cours d''écoute', updated_at = NOW()
 WHERE cle = 'bibliotheque.espace_humantech.recit_statut.en_attente'
   AND langue_code = 'fr'
   AND valeur = 'Écoute par la modération';

COMMIT;
