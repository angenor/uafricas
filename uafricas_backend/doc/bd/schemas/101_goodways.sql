-- ════════════════════════════════════════════════════════════════════════════
-- 101_goodways.sql — Goodways : trouver, reprendre et raconter une bonne pratique
-- ════════════════════════════════════════════════════════════════════════════
--
--  Une bonne pratique marche, se prouve et se copie (Bouillons/goodways-v1).
--
--  1. governance.bad_habit, qui porte déjà les bonnes pratiques (migration 72),
--     gagne ce qu'une fiche affiche : effet, chiffre, étapes, limite, niveau de
--     preuve, source, photo créditée, arbre documenté, groupe WhatsApp. Rien
--     n'est effacé ; les contributions en place restent publiées, au niveau 1.
--  2. Une pratique publiée a TOUJOURS une limite (CHECK). La colonne a une
--     valeur par défaut : l'ancien code, encore en place pendant le
--     déploiement, continue donc de fonctionner. Le nouveau écrit NULL et
--     l'équipe la remplit avant la parution.
--  3. goodways_reprise : une branche de l'arbre, publique seulement après la
--     première réponse « Oui, ça tient ».
--  4. goodways_nouvelle : 30, 90 et 365 jours, une relance au plus. Le lien du
--     courriel est signé par le serveur : rien à garder en base.
--  5. goodways_bravo, goodways_geste, goodways_troc.
--
--  Additive et rejouable. À appliquer AVANT le déploiement, puis le seed 032,
--  puis 39b_i18n_seed.sql.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. La fiche ─────────────────────────────────────────────────────────────
ALTER TABLE governance.bad_habit
    ADD COLUMN IF NOT EXISTS code              VARCHAR(40),
    ADD COLUMN IF NOT EXISTS origine           VARCHAR(10)  NOT NULL DEFAULT 'membre',
    ADD COLUMN IF NOT EXISTS afrodescendant    BOOLEAN      NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS themes            TEXT[]       NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS theme_libre       VARCHAR(40),
    ADD COLUMN IF NOT EXISTS effet             VARCHAR(300),
    ADD COLUMN IF NOT EXISTS chiffre           VARCHAR(60),
    ADD COLUMN IF NOT EXISTS legende           VARCHAR(200),
    ADD COLUMN IF NOT EXISTS etapes            TEXT[]       NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS limite            TEXT         DEFAULT 'Récit d’un membre. L’effet reste à mesurer.',
    ADD COLUMN IF NOT EXISTS niveau_preuve     SMALLINT     NOT NULL DEFAULT 1,
    ADD COLUMN IF NOT EXISTS source_nom        VARCHAR(200),
    ADD COLUMN IF NOT EXISTS source_lien       VARCHAR(1000),
    -- Grand format « …-1000.ext » ; la vignette est au même endroit, « …-480.ext ».
    ADD COLUMN IF NOT EXISTS photo             VARCHAR(500),
    ADD COLUMN IF NOT EXISTS photo_alt         VARCHAR(300),
    ADD COLUMN IF NOT EXISTS photo_credit      VARCHAR(300),
    ADD COLUMN IF NOT EXISTS photo_position    VARCHAR(20),
    ADD COLUMN IF NOT EXISTS preuve_document   VARCHAR(500),
    -- Lieux documentés par la source, l'origine en premier : [{pays, lieu, date}].
    ADD COLUMN IF NOT EXISTS arbre             JSONB        NOT NULL DEFAULT '[]',
    ADD COLUMN IF NOT EXISTS voyage            VARCHAR(300),
    ADD COLUMN IF NOT EXISTS fuite             VARCHAR(200),
    ADD COLUMN IF NOT EXISTS solution          VARCHAR(200),
    ADD COLUMN IF NOT EXISTS bravo_a           VARCHAR(120),
    ADD COLUMN IF NOT EXISTS bravo_pour        VARCHAR(200),
    ADD COLUMN IF NOT EXISTS bravo_merci       VARCHAR(200),
    ADD COLUMN IF NOT EXISTS whatsapp_lien     VARCHAR(200),
    ADD COLUMN IF NOT EXISTS relu_par          UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS relu_le           TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS motif_refus       VARCHAR(500),
    ADD COLUMN IF NOT EXISTS preuve_demandee_le TIMESTAMPTZ,
    -- Terres afrodescendantes absentes de shared.pays : pays_id = France, et ici leur code.
    ADD COLUMN IF NOT EXISTS territoire_iso    VARCHAR(2) CHECK (territoire_iso IN ('gp', 'mq', 'gf', 're')),
    -- Preuve ajoutée après coup par l'auteur, en attente de l'équipe : {photo, document, lien, le}.
    ADD COLUMN IF NOT EXISTS preuve_proposee   JSONB;

ALTER TABLE governance.bad_habit
    DROP CONSTRAINT IF EXISTS ck_goodways_origine,
    DROP CONSTRAINT IF EXISTS ck_goodways_niveau,
    DROP CONSTRAINT IF EXISTS ck_goodways_source,
    DROP CONSTRAINT IF EXISTS ck_goodways_whatsapp,
    DROP CONSTRAINT IF EXISTS ck_goodways_limite;

ALTER TABLE governance.bad_habit
    ADD CONSTRAINT ck_goodways_origine CHECK (origine IN ('membre', 'africans')),
    ADD CONSTRAINT ck_goodways_niveau  CHECK (niveau_preuve BETWEEN 1 AND 3),
    ADD CONSTRAINT ck_goodways_source  CHECK (source_lien IS NULL OR source_lien LIKE 'https://%'),
    ADD CONSTRAINT ck_goodways_whatsapp
        CHECK (whatsapp_lien IS NULL OR whatsapp_lien ~ '^https://chat\.whatsapp\.com/[A-Za-z0-9]{8,40}$'),
    ADD CONSTRAINT ck_goodways_limite
        CHECK (type_pratique <> 'bonne' OR etat <> 'publie' OR btrim(COALESCE(limite, '')) <> '');

CREATE UNIQUE INDEX IF NOT EXISTS uq_bad_habit_code ON governance.bad_habit (code) WHERE code IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_bad_habit_relecture
    ON governance.bad_habit (created_at) WHERE etat = 'en_attente' AND deleted_at IS NULL;

COMMENT ON COLUMN governance.bad_habit.origine IS
    'africans = fiche documentée par l''équipe (seed 032) ; membre = récit d''un membre.';
COMMENT ON COLUMN governance.bad_habit.niveau_preuve IS
    '1 reconnu, à mesurer ; 2 résultats mesurés ; 3 testé par des chercheurs. Seule l''équipe le change.';

-- Anciennes contributions : le thème, quand leur catégorie n'en désigne qu'un.
UPDATE governance.bad_habit
   SET themes = ARRAY[CASE categorie_probleme
           WHEN 'transparence' THEN 'corruption' WHEN 'environnement' THEN 'environnement'
           WHEN 'education' THEN 'ecole' WHEN 'sante' THEN 'sante'
           WHEN 'service_public_exemplaire' THEN 'services' END]
 WHERE type_pratique = 'bonne' AND origine = 'membre' AND themes = '{}' AND theme_libre IS NULL AND effet IS NULL
   AND categorie_probleme IN ('transparence', 'environnement', 'education', 'sante', 'service_public_exemplaire');

-- ── 2. Les reprises (une branche de l'arbre) ────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.goodways_reprise (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    pratique_id   UUID        NOT NULL REFERENCES governance.bad_habit(id) ON DELETE CASCADE,
    membre_id     UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    ville         VARCHAR(40) NOT NULL CHECK (btrim(ville) <> ''),
    pays_iso      CHAR(2)     NOT NULL CHECK (pays_iso ~ '^[a-z]{2}$'),
    qui           VARCHAR(12) NOT NULL CHECK (qui IN ('famille', 'voisins', 'association', 'ecole')),
    quand         VARCHAR(10) NOT NULL CHECK (quand IN ('semaine', 'mois', 'annee')),
    semaines      SMALLINT[]  NOT NULL DEFAULT '{}',
    publique_le   TIMESTAMPTZ,
    retiree_le    TIMESTAMPTZ,
    -- « Ne plus me demander », depuis un courriel.
    sans_courriel BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_goodways_reprise_active
    ON governance.goodways_reprise (pratique_id, membre_id) WHERE retiree_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_goodways_reprise_membre ON governance.goodways_reprise (membre_id);

-- ── 3. Les nouvelles, à 30, 90 et 365 jours ─────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.goodways_nouvelle (
    id             UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    reprise_id     UUID        NOT NULL REFERENCES governance.goodways_reprise(id) ON DELETE CASCADE,
    echeance       SMALLINT    NOT NULL CHECK (echeance IN (30, 90, 365)),
    envoyee_le     TIMESTAMPTZ,
    relancee_le    TIMESTAMPTZ,
    reponse        VARCHAR(4)  CHECK (reponse IN ('oui', 'dur', 'stop')),
    repondu_le     TIMESTAMPTZ,
    raison         VARCHAR(300),
    accord_montrer BOOLEAN     NOT NULL DEFAULT FALSE,
    -- L'équipe peut masquer une raison déjà montrée.
    raison_masquee BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (reprise_id, echeance),
    CONSTRAINT ck_goodways_nouvelle_reponse CHECK ((reponse IS NULL) = (repondu_le IS NULL)),
    CONSTRAINT ck_goodways_nouvelle_relance CHECK (relancee_le IS NULL OR envoyee_le IS NOT NULL)
);

-- ── 4. Bravos, gestes, trocs ────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.goodways_bravo (
    pratique_id UUID        NOT NULL REFERENCES governance.bad_habit(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (pratique_id, membre_id)
);

CREATE TABLE IF NOT EXISTS governance.goodways_geste (
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    jour       DATE        NOT NULL,
    geste      VARCHAR(12) NOT NULL
               CHECK (geste IN ('lieu', 'enfant', 'aine', 'merci', 'billet', 'artisan')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, jour)
);

CREATE TABLE IF NOT EXISTS governance.goodways_troc (
    id           UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    membre_id    UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    don          VARCHAR(10) NOT NULL CHECK (don IN ('cours', 'metier', 'langue', 'conseil', 'accueil', 'main')),
    voeu         VARCHAR(10) NOT NULL
                 CHECK (voeu IN ('cours', 'metier', 'langue', 'conseil', 'accueil', 'main', 'surprise')),
    etat         VARCHAR(10) NOT NULL DEFAULT 'ouvert' CHECK (etat IN ('ouvert', 'accepte', 'retire')),
    repondant_id UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    accepte_le   TIMESTAMPTZ,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_goodways_troc_echange CHECK (don <> voeu),
    CONSTRAINT ck_goodways_troc_soi     CHECK (repondant_id IS NULL OR repondant_id <> membre_id)
);
CREATE INDEX IF NOT EXISTS idx_goodways_troc_ouvert
    ON governance.goodways_troc (created_at DESC) WHERE etat = 'ouvert';

COMMIT;
