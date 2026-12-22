-- ════════════════════════════════════════════════════════════════════════════
-- 89 — Fil v2, étape 10 : la cloche (note, partie 14)
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et rejouable. Aucune nouvelle table de notifications : la cloche
-- reste sur `arbre_genealogique.notifications` (générique) et sur
-- `social.notification` (demandes d'amitié), qu'elle réunit.
--   • `reporte_a` : « Plus tard », la notification revient 24 h après, non lue ;
--   • `acteur_id` : le membre à l'origine (son visage dans la cloche) ;
--   • `famille_notification` : la SEULE règle qui range un type en Jeu, Amis
--     ou Applications (filtres de la cloche et réglages) ;
--   • `social.reglage_notification` : ce que le membre veut recevoir, et
--     « Recevoir aussi un e-mail », non coché par défaut.

ALTER TABLE arbre_genealogique.notifications
    ADD COLUMN IF NOT EXISTS reporte_a TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS acteur_id UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL;

ALTER TABLE social.notification
    ADD COLUMN IF NOT EXISTS reporte_a TIMESTAMPTZ;

CREATE OR REPLACE FUNCTION arbre_genealogique.famille_notification(t TEXT)
RETURNS TEXT
LANGUAGE sql IMMUTABLE AS $$
    SELECT CASE
        WHEN t LIKE 'jeu%' OR t LIKE 'africanite.duel%' OR t LIKE 'concours%' THEN 'jeu'
        WHEN t IN ('demande_recue', 'demande_acceptee', 'fil.mention', 'africanite.reaction')
          OR t LIKE 'amitie%' OR t LIKE 'rendez%' OR t LIKE 'appel%' OR t LIKE 'partage%'
          OR t LIKE 'message%' THEN 'amis'
        ELSE 'applications'
    END
$$;

CREATE TABLE IF NOT EXISTS social.reglage_notification (
    membre_id     UUID PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    jeu           BOOLEAN NOT NULL DEFAULT TRUE,
    amis          BOOLEAN NOT NULL DEFAULT TRUE,
    applications  BOOLEAN NOT NULL DEFAULT TRUE,
    courriel      BOOLEAN NOT NULL DEFAULT FALSE,
    modifie_le    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Une famille coupée : la cloche ne la montre plus et ne la compte plus.
-- Absence de ligne = tout est reçu, pas d'e-mail.
CREATE OR REPLACE FUNCTION social.notification_recue(membre UUID, famille TEXT)
RETURNS BOOLEAN
LANGUAGE sql STABLE AS $$
    SELECT COALESCE((
        SELECT CASE famille WHEN 'jeu' THEN r.jeu WHEN 'amis' THEN r.amis ELSE r.applications END
        FROM social.reglage_notification r WHERE r.membre_id = membre
    ), TRUE)
$$;

CREATE INDEX IF NOT EXISTS idx_notifications_reporte
    ON arbre_genealogique.notifications (destinataire_id, reporte_a) WHERE reporte_a IS NOT NULL;
