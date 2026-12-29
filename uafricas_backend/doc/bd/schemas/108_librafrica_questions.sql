-- ============================================================================
-- 108 : Librafrica, questions, sujets, alertes (maquette librafrica-v2, étape 6)
-- ============================================================================
--
-- Une question paraît tout de suite ; « Nous aussi » compte une fois par
-- membre ; trois signalements la masquent. Un sujet se réserve un an, puis il
-- redevient libre tout seul : l'échéance est lue, aucune tâche ne la pose.
-- Une alerte prévient quand un titre arrive : sur une recherche, ou un pays.
--
-- `livre.librafrica_annonce_le` : ce titre a été annoncé. Les titres déjà en
-- ligne le sont d'office, une seule fois, pour ne prévenir de rien d'ancien.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 107.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_question (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pays        CHAR(2)      NOT NULL REFERENCES media_content.librafrica_territoire(code),
    lieu        VARCHAR(120) CHECK (btrim(lieu) <> ''),
    domaine     VARCHAR(20)  NOT NULL REFERENCES media_content.librafrica_domaine(cle),
    metier      VARCHAR(20)  NOT NULL REFERENCES media_content.librafrica_metier(cle),
    texte       VARCHAR(140) NOT NULL CHECK (btrim(texte) <> ''),
    masquee_le  TIMESTAMPTZ,
    retiree_le  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_librafrica_question_lieu
    ON media_content.librafrica_question (pays, domaine) WHERE masquee_le IS NULL AND retiree_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_librafrica_question_membre
    ON media_content.librafrica_question (membre_id, created_at DESC);

CREATE TABLE IF NOT EXISTS media_content.librafrica_question_aussi (
    question_id UUID        NOT NULL REFERENCES media_content.librafrica_question(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (question_id, membre_id)
);
CREATE TABLE IF NOT EXISTS media_content.librafrica_question_signalement (
    question_id UUID        NOT NULL REFERENCES media_content.librafrica_question(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (question_id, membre_id)
);

-- Sans question : un pays et un domaine. Plusieurs étudiants peuvent y
-- travailler ; une question, elle, n'est réservée que par un seul.
CREATE TABLE IF NOT EXISTS media_content.librafrica_sujet (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pays        CHAR(2)     NOT NULL REFERENCES media_content.librafrica_territoire(code),
    domaine     VARCHAR(20) NOT NULL REFERENCES media_content.librafrica_domaine(cle),
    question_id UUID        REFERENCES media_content.librafrica_question(id) ON DELETE SET NULL,
    reserve_le  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    jusqu_au    TIMESTAMPTZ NOT NULL,
    rendu_le    TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_librafrica_sujet_question
    ON media_content.librafrica_sujet (question_id) WHERE rendu_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_librafrica_sujet_membre
    ON media_content.librafrica_sujet (membre_id) WHERE rendu_le IS NULL;

CREATE TABLE IF NOT EXISTS media_content.librafrica_alerte (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    genre       VARCHAR(9)   NOT NULL CHECK (genre IN ('recherche', 'pays')),
    valeur      VARCHAR(120) NOT NULL CHECK (btrim(valeur) <> ''),
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE (membre_id, genre, valeur)
);

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM information_schema.columns
                    WHERE table_schema = 'media_content' AND table_name = 'livre' AND column_name = 'librafrica_annonce_le') THEN
        ALTER TABLE media_content.livre ADD COLUMN librafrica_annonce_le TIMESTAMPTZ;
        UPDATE media_content.livre SET librafrica_annonce_le = NOW() WHERE etat = 'publie' AND deleted_at IS NULL;
    END IF;
END $$;

COMMIT;
