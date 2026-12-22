-- =============================================================================
-- 86 — « Aujourd'hui pour vous », la colonne de droite du fil (fil v2, étape 7)
-- =============================================================================
-- Additive et rejouable.
--   * social.encart_choix : le réglage d'un membre pour chaque encart (chaque
--     jour = épinglé, selon le jour, retiré) et le masquage pour une journée.
--     Gardé sur le compte : il survit à une reconnexion.
--   * social.encart_du_jour : le contenu tiré pour une journée (proverbe, mot,
--     vrai ou faux, idée, recette). Écrit une fois par jour et par encart, au
--     premier qui ouvre la colonne : le proverbe ne change pas dans la journée,
--     même si un autre est publié entre-temps.
--   * social.garde : ce qu'un membre a gardé (« Garder » → « Gardé »).
-- =============================================================================

CREATE TABLE IF NOT EXISTS social.encart_choix (
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    encart      VARCHAR(20) NOT NULL,
    mode        VARCHAR(12) NOT NULL DEFAULT 'selon_jour',
    masque_le   DATE,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, encart),
    CONSTRAINT ck_encart_choix_encart CHECK (encart IN
        ('defi', 'direct', 'mot', 'proverbe', 'vrai_ou_faux', 'idee', 'recette', 'amis')),
    CONSTRAINT ck_encart_choix_mode CHECK (mode IN ('chaque_jour', 'selon_jour', 'retire'))
);

CREATE TABLE IF NOT EXISTS social.encart_du_jour (
    jour        DATE        NOT NULL,
    encart      VARCHAR(20) NOT NULL,
    contenu_id  UUID        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (jour, encart)
);

CREATE TABLE IF NOT EXISTS social.garde (
    membre_id     UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    type_contenu  VARCHAR(30) NOT NULL,
    contenu_id    UUID        NOT NULL,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, type_contenu, contenu_id)
);

CREATE INDEX IF NOT EXISTS idx_garde_membre ON social.garde (membre_id, created_at DESC);
