-- ============================================================================
-- 109 : Librafrica, « C'est mon travail », « Il nous a servi », « Adopter »
--       (maquette librafrica-v2, étape 7)
-- ============================================================================
--
-- « C'est mon travail » : un code part à l'adresse de l'auteur, relevée par
-- l'équipe dans le document ou auprès de son université. Le bon code donne la
-- fiche à l'auteur (il signe ensuite l'accord : lui seul met en ligne) ou la
-- retire. Un code faux ou expiré ne donne aucun droit.
--
-- « Il nous a servi » et « Adopter » paraissent tout de suite, au nom du
-- membre ; trois signalements masquent (`librafrica_abus`, commun aux avis,
-- voix et autres gestes des étapes suivantes).
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 106.
-- ============================================================================

BEGIN;

ALTER TABLE media_content.livre
    ADD COLUMN IF NOT EXISTS auteur_courriel    VARCHAR(254),  -- jamais servi au public
    ADD COLUMN IF NOT EXISTS auteur_source      VARCHAR(300),  -- où l'adresse a été lue
    ADD COLUMN IF NOT EXISTS auteur_ecrit_le    TIMESTAMPTZ,   -- l'équipe a prévenu l'auteur
    ADD COLUMN IF NOT EXISTS auteur_reconnu_le  TIMESTAMPTZ;   -- l'auteur a donné le bon code

CREATE TABLE IF NOT EXISTS media_content.librafrica_reconnaissance (
    id          UUID PRIMARY KEY,
    livre_id    UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    code_hash   CHAR(64)    NOT NULL,
    essais      SMALLINT    NOT NULL DEFAULT 0,
    expire_at   TIMESTAMPTZ NOT NULL,
    utilise_le  TIMESTAMPTZ,                      -- un code ne sert qu'une fois
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_librafrica_reconnaissance_livre
    ON media_content.librafrica_reconnaissance (livre_id, created_at DESC);

CREATE TABLE IF NOT EXISTS media_content.librafrica_usage (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id    UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    lieu        VARCHAR(120) NOT NULL CHECK (btrim(lieu) <> ''),
    texte       VARCHAR(260) NOT NULL CHECK (btrim(texte) <> ''),
    masque_le   TIMESTAMPTZ,
    retire_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
-- Une fois par membre et par titre : le compte est celui des personnes.
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_usage_membre
    ON media_content.librafrica_usage (livre_id, membre_id) WHERE retire_le IS NULL;

CREATE TABLE IF NOT EXISTS media_content.librafrica_promesse (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id     UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    qui          VARCHAR(12)  NOT NULL CHECK (qui IN ('mairie', 'universite', 'ecole', 'radio', 'association', 'cooperative')),
    nom          VARCHAR(160) NOT NULL CHECK (btrim(nom) <> ''),
    promesse     VARCHAR(12)  NOT NULL CHECK (promesse IN ('catalogue', 'reunion', 'essai', 'inviter', 'feuille')),
    rappel_le    TIMESTAMPTZ,                     -- la seule relance, après six mois
    resultat     VARCHAR(600),
    resultat_le  TIMESTAMPTZ,
    masque_le    TIMESTAMPTZ,
    retire_le    TIMESTAMPTZ,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CHECK ((resultat IS NULL) = (resultat_le IS NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_promesse_membre
    ON media_content.librafrica_promesse (livre_id, membre_id, LOWER(nom)) WHERE retire_le IS NULL;

CREATE TABLE IF NOT EXISTS media_content.librafrica_abus (
    genre       VARCHAR(12) NOT NULL,             -- la liste est tenue par le serveur
    cible_id    UUID        NOT NULL,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (genre, cible_id, membre_id)
);

COMMIT;
