-- ============================================================================
-- 85 — Fil v2, étape 5 : suivre un événement à distance, « Me prévenir »
-- (Bouillons/africans-fil-v2/NOTE.md, partie 10).
--
-- ADDITIVE et REJOUABLE : rien n'est supprimé.
--  * media_content.evenement.suivi : comment le suivre à distance.
--      'africalive' : le direct d'Africalive (evenement_session) ;
--      'page'       : une page, un réseau ou une visio (lien_en_ligne, https) ;
--      'sur_place'  : seuls les présents le verront.
--    NULL = publié avant cette question : la carte invite son auteur à
--    « Ajouter un lien ».
--  * media_content.evenement_rappel : un membre, un événement, l'envoi.
--    Le rappel part UNE fois, 15 minutes avant le début, par la cloche et,
--    si le membre l'a coché, par e-mail (lien de désabonnement par jeton).
-- ============================================================================

ALTER TABLE media_content.evenement ADD COLUMN IF NOT EXISTS suivi VARCHAR(20);

ALTER TABLE media_content.evenement DROP CONSTRAINT IF EXISTS ck_evenement_suivi;
ALTER TABLE media_content.evenement ADD CONSTRAINT ck_evenement_suivi
    CHECK (suivi IS NULL OR suivi IN ('africalive', 'page', 'sur_place'));

-- Reprise unique (seulement là où la question n'a pas de réponse) :
-- un direct déjà tenu sur Africalive, sinon un lien https déjà saisi.
UPDATE media_content.evenement e SET suivi = 'africalive'
 WHERE e.suivi IS NULL
   AND EXISTS (SELECT 1 FROM media_content.evenement_session s WHERE s.evenement_id = e.id);
UPDATE media_content.evenement SET suivi = 'page'
 WHERE suivi IS NULL AND lien_en_ligne ~ '^https://';

-- « Une page » exige son lien https (posé après la reprise).
ALTER TABLE media_content.evenement DROP CONSTRAINT IF EXISTS ck_evenement_suivi_lien;
ALTER TABLE media_content.evenement ADD CONSTRAINT ck_evenement_suivi_lien
    CHECK (suivi IS DISTINCT FROM 'page' OR lien_en_ligne ~ '^https://');

CREATE TABLE IF NOT EXISTS media_content.evenement_rappel (
    evenement_id  UUID        NOT NULL REFERENCES media_content.evenement(id) ON DELETE CASCADE,
    membre_id     UUID        NOT NULL,          -- [xref] iam.utilisateur
    par_email     BOOLEAN     NOT NULL DEFAULT FALSE,
    jeton         UUID        NOT NULL DEFAULT gen_random_uuid(),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    -- Posé AVANT d'envoyer, sous condition « encore NULL » : une seule fois,
    -- même avec deux instances du serveur.
    envoye_at     TIMESTAMPTZ,
    email_at      TIMESTAMPTZ,
    email_erreur  TEXT,
    PRIMARY KEY (evenement_id, membre_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS uq_evenement_rappel_jeton ON media_content.evenement_rappel (jeton);
CREATE INDEX IF NOT EXISTS idx_evenement_rappel_a_envoyer
    ON media_content.evenement_rappel (evenement_id) WHERE envoye_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_evenement_rappel_membre ON media_content.evenement_rappel (membre_id);
