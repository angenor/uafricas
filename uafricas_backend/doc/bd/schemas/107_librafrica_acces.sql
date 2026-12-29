-- ============================================================================
-- 107 : Librafrica, l'accès (maquette librafrica-v2, étape 5)
-- ============================================================================
--
-- Une demande part en un clic ; l'auteur seul répond, pour une durée, et
-- referme quand il veut. Une copie protégée est liée à un compte et à la clé
-- d'un appareil : chaque délivrance est notée. Un signalement de droits dont
-- le courriel est confirmé ferme le texte aussitôt ; la fiche reste.
--
-- `media_content.librafrica_bloque` est la SEULE règle qui dit si un
-- signalement ferme le texte.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 106.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_demande (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id    UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    objet       VARCHAR(5)  NOT NULL CHECK (objet IN ('lire', 'copie', 'impr', 'cours', 'trad')),
    raison      VARCHAR(500),
    reponse     VARCHAR(3)  CHECK (reponse IN ('oui', 'non')),
    repondu_le  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK ((reponse IS NULL) = (repondu_le IS NULL))
);
-- Une seule demande en attente par personne et par objet.
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_demande_attente
    ON media_content.librafrica_demande (livre_id, membre_id, objet) WHERE reponse IS NULL;
CREATE INDEX IF NOT EXISTS idx_librafrica_demande_membre
    ON media_content.librafrica_demande (membre_id, created_at DESC);

-- Ce que l'auteur a ouvert à une personne, et jusqu'à quand.
CREATE TABLE IF NOT EXISTS media_content.librafrica_acces (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id    UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    copie       BOOLEAN     NOT NULL DEFAULT FALSE,
    accorde_le  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    jusqu_au    TIMESTAMPTZ NOT NULL,
    ferme_le    TIMESTAMPTZ
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_acces_ouvert
    ON media_content.librafrica_acces (livre_id, membre_id) WHERE ferme_le IS NULL;

-- `appareil` : empreinte de la clé publique créée sur l'appareil. La clé privée
-- n'en sort jamais, et le serveur ne garde aucune clé.
CREATE TABLE IF NOT EXISTS media_content.librafrica_copie (
    id           UUID PRIMARY KEY,
    livre_id     UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id    UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    appareil     CHAR(64)    NOT NULL,
    deplacement  BOOLEAN     NOT NULL DEFAULT FALSE,
    delivree_le  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    vue_le       TIMESTAMPTZ,
    fermee_le    TIMESTAMPTZ
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_copie_ouverte
    ON media_content.librafrica_copie (livre_id, membre_id) WHERE fermee_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_librafrica_copie_membre
    ON media_content.librafrica_copie (membre_id, delivree_le DESC);

CREATE TABLE IF NOT EXISTS media_content.librafrica_signalement (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id     UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id    UUID         NOT NULL REFERENCES iam.utilisateur(id),
    qualite      VARCHAR(12)  NOT NULL CHECK (qualite IN ('auteur', 'coauteur', 'editeur', 'commanditaire', 'cite')),
    motif        VARCHAR(2000) NOT NULL CHECK (btrim(motif) <> ''),
    nom_signe    VARCHAR(160) NOT NULL CHECK (btrim(nom_signe) <> ''),
    courriel     VARCHAR(254) NOT NULL,
    code_hash    CHAR(64),
    essais       SMALLINT     NOT NULL DEFAULT 0,
    envois       SMALLINT     NOT NULL DEFAULT 1,
    expire_at    TIMESTAMPTZ,
    confirme_le  TIMESTAMPTZ,
    reponse      VARCHAR(2000),
    repondu_le   TIMESTAMPTZ,
    -- abandonne : retiré par celui qui l'a envoyé ; faux, fonde : tranché par l'équipe.
    issue        VARCHAR(10)  CHECK (issue IN ('abandonne', 'faux', 'fonde')),
    issue_le     TIMESTAMPTZ,
    juge_par     UUID         REFERENCES iam.utilisateur(id),
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CHECK ((issue IS NULL) = (issue_le IS NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_signalement_ouvert
    ON media_content.librafrica_signalement (livre_id, membre_id) WHERE issue IS NULL;

CREATE OR REPLACE FUNCTION media_content.librafrica_bloque(p_livre UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE AS $$
    SELECT EXISTS (SELECT 1 FROM media_content.librafrica_signalement s
                    WHERE s.livre_id = p_livre AND s.confirme_le IS NOT NULL
                      AND (s.issue IS NULL OR s.issue = 'fonde'))
$$;

COMMIT;
