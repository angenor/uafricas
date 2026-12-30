-- ════════════════════════════════════════════════════════════════════════════
-- 122 : Afroconnect, la vie autour des avis (étapes 2 à 8 de la maquette)
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et rejouable. Suppose les migrations 16, 29, 82, 88 et 121.
-- Pistes, tags, suivis, essais de la question secrète ; accords ; route et
-- croisements ; alertes ; groupes ; promesses ; fiches « Sous le baobab ».
-- L'amitié, la messagerie, le blocage et les réactions restent ceux du schéma
-- `social` : aucune copie ici.

-- ── Étape 2 : reconnaître, taguer, suivre ───────────────────────────────────
ALTER TABLE retrouve_amis.reponse_publique
    -- Comment la connaissez-vous ? contact, sait_ou, famille, croit.
    ADD COLUMN IF NOT EXISTS precision VARCHAR(12),
    ADD COLUMN IF NOT EXISTS lu_at     TIMESTAMPTZ;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_reponse_precision') THEN
        ALTER TABLE retrouve_amis.reponse_publique ADD CONSTRAINT ck_reponse_precision
            CHECK (precision IS NULL OR precision IN ('contact', 'sait_ou', 'famille', 'croit'));
    END IF;
END $$;

-- Un avis passé à un ami. Jamais affiché : seul le nombre l'est.
CREATE TABLE IF NOT EXISTS retrouve_amis.avis_tag (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    avis_id    UUID        NOT NULL REFERENCES retrouve_amis.avis_recherche(id) ON DELETE CASCADE,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    ami_id     UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_avis_tag UNIQUE (avis_id, membre_id, ami_id),
    CONSTRAINT ck_avis_tag_pas_soi CHECK (membre_id <> ami_id)
);
CREATE INDEX IF NOT EXISTS idx_avis_tag_membre ON retrouve_amis.avis_tag (membre_id, created_at);

CREATE TABLE IF NOT EXISTS retrouve_amis.avis_suivi (
    avis_id    UUID        NOT NULL REFERENCES retrouve_amis.avis_recherche(id) ON DELETE CASCADE,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (avis_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_avis_suivi_membre ON retrouve_amis.avis_suivi (membre_id);

-- ── Étape 3 : essais de la question secrète (5 par avis et par 24 h) ────────
CREATE TABLE IF NOT EXISTS retrouve_amis.essai_secret (
    avis_id    UUID        NOT NULL REFERENCES retrouve_amis.avis_recherche(id) ON DELETE CASCADE,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_essai_secret ON retrouve_amis.essai_secret (avis_id, membre_id, created_at);

-- ── Étape 4 : accords et promesses ──────────────────────────────────────────
-- Un journal : l'accord en vigueur est la dernière ligne. Sans ligne, c'est non.
CREATE TABLE IF NOT EXISTS retrouve_amis.accord (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    type       VARCHAR(12) NOT NULL CHECK (type IN ('croisement', 'origine', 'suggestions', 'messages')),
    oui        BOOLEAN     NOT NULL,
    version    VARCHAR(12) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_accord_membre ON retrouve_amis.accord (membre_id, type, id DESC);

CREATE OR REPLACE FUNCTION retrouve_amis.accord_donne(p_membre UUID, p_type TEXT)
RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT COALESCE((SELECT oui FROM retrouve_amis.accord
                      WHERE membre_id = p_membre AND type = p_type ORDER BY id DESC LIMIT 1), FALSE)
$$;

CREATE TABLE IF NOT EXISTS retrouve_amis.promesse (
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    geste      VARCHAR(12) NOT NULL CHECK (geste IN ('repas', 'billet', 'ecole', 'mots')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, geste)
);

-- ── Étape 5 : ma route ──────────────────────────────────────────────────────
ALTER TYPE retrouve_amis.type_parcours ADD VALUE IF NOT EXISTS 'naissance';
ALTER TYPE retrouve_amis.type_parcours ADD VALUE IF NOT EXISTS 'universite';
ALTER TYPE retrouve_amis.type_parcours ADD VALUE IF NOT EXISTS 'travail';
ALTER TYPE retrouve_amis.type_parcours ADD VALUE IF NOT EXISTS 'origine';
ALTER TYPE retrouve_amis.type_parcours ADD VALUE IF NOT EXISTS 'loisir';
ALTER TYPE retrouve_amis.type_parcours ADD VALUE IF NOT EXISTS 'evenement';

-- « Je ne connais pas cette personne » : elle ne revient plus.
CREATE TABLE IF NOT EXISTS retrouve_amis.croisement_ecarte (
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    autre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, autre_id)
);

-- ── Étape 6 : alertes par lieu et par recherche, et leurs signaux ───────────
CREATE TABLE IF NOT EXISTS retrouve_amis.alerte (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    genre      VARCHAR(4)   NOT NULL CHECK (genre IN ('lieu', 'avis')),
    -- Lieu : la ville ou le village. Avis : les mots cherchés.
    mots       VARCHAR(120) NOT NULL DEFAULT '',
    pays_code  VARCHAR(2)   NOT NULL DEFAULT '',
    lien       VARCHAR(16)  NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_alerte UNIQUE (membre_id, genre, mots, pays_code, lien)
);
CREATE INDEX IF NOT EXISTS idx_alerte_genre ON retrouve_amis.alerte (genre, pays_code);

-- Rythme des alertes : tout de suite ou chaque semaine.
CREATE TABLE IF NOT EXISTS retrouve_amis.reglage (
    membre_id    UUID PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    rythme       VARCHAR(8)  NOT NULL DEFAULT 'semaine' CHECK (rythme IN ('aussitot', 'semaine')),
    pays_prefere VARCHAR(2),
    envoye_at    TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS retrouve_amis.signal (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    genre      VARCHAR(4)   NOT NULL CHECK (genre IN ('lieu', 'avis')),
    lieu       VARCHAR(200) NOT NULL DEFAULT '',
    avis_id    UUID         REFERENCES retrouve_amis.avis_recherche(id) ON DELETE CASCADE,
    autre_id   UUID         REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    lu_at      TIMESTAMPTZ,
    notifie_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_signal_avis ON retrouve_amis.signal (membre_id, avis_id) WHERE avis_id IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_signal_lieu ON retrouve_amis.signal (membre_id, autre_id, lieu) WHERE autre_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_signal_attente ON retrouve_amis.signal (membre_id, created_at DESC);

-- ── Étape 7 : groupes d'échange ─────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS retrouve_amis.groupe (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- Groupe d'un lieu, ouvert à la première arrivée : « abidjan-ci ». NULL sinon.
    cle_lieu    VARCHAR(140) UNIQUE,
    nom         VARCHAR(80)  NOT NULL CHECK (btrim(nom) <> ''),
    type_lieu   VARCHAR(12)  NOT NULL,
    ville       VARCHAR(80)  NOT NULL,
    pays_code   VARCHAR(2)   NOT NULL,
    annee_debut INT CHECK (annee_debut BETWEEN 1920 AND 2100),
    annee_fin   INT CHECK (annee_fin BETWEEN 1920 AND 2100),
    -- route : ceux dont la route passe ici. accord : le créateur accepte.
    entree      VARCHAR(6)   NOT NULL DEFAULT 'route' CHECK (entree IN ('route', 'accord')),
    createur_id UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    ferme_at    TIMESTAMPTZ,
    CONSTRAINT ck_groupe_annees CHECK ((annee_debut IS NULL) = (annee_fin IS NULL) AND (annee_debut IS NULL OR annee_debut <= annee_fin))
);
CREATE INDEX IF NOT EXISTS idx_groupe_lieu ON retrouve_amis.groupe (pays_code);

CREATE TABLE IF NOT EXISTS retrouve_amis.groupe_membre (
    groupe_id  UUID        NOT NULL REFERENCES retrouve_amis.groupe(id) ON DELETE CASCADE,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    etat       VARCHAR(8)  NOT NULL CHECK (etat IN ('membre', 'demande', 'invite', 'refuse')),
    invite_par UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    lu_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (groupe_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_groupe_membre ON retrouve_amis.groupe_membre (membre_id, etat);

CREATE TABLE IF NOT EXISTS retrouve_amis.groupe_message (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    groupe_id  UUID         NOT NULL REFERENCES retrouve_amis.groupe(id) ON DELETE CASCADE,
    auteur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    contenu    VARCHAR(300) NOT NULL CHECK (btrim(contenu) <> ''),
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    masque_at  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_groupe_message ON retrouve_amis.groupe_message (groupe_id, created_at DESC);

CREATE TABLE IF NOT EXISTS retrouve_amis.groupe_signalement (
    message_id UUID        NOT NULL REFERENCES retrouve_amis.groupe_message(id) ON DELETE CASCADE,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (message_id, membre_id)
);

-- ── Étape 8 : sous le baobab ────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS retrouve_amis.baobab_fiche (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    genre       VARCHAR(12)  NOT NULL CHECK (genre IN ('lieu', 'personnalite', 'pratique')),
    slug        VARCHAR(140) NOT NULL UNIQUE,
    nom         VARCHAR(120) NOT NULL CHECK (btrim(nom) <> ''),
    -- Rôle d'une personnalité, sous-titre d'une pratique, ville d'un lieu.
    sous_titre  VARCHAR(160),
    pays_code   VARCHAR(2),
    -- Type de lieu, thème d'une personnalité, domaine d'une pratique.
    theme       VARCHAR(12)  NOT NULL,
    theme_2     VARCHAR(12),
    allie       BOOLEAN      NOT NULL DEFAULT FALSE,
    resume      VARCHAR(600) NOT NULL DEFAULT '',
    decor       VARCHAR(12),
    -- dates, accomplissements, héritage, nuance ; étapes et détail d'une pratique.
    contenu     JSONB        NOT NULL DEFAULT '{}'::jsonb,
    source      VARCHAR(400),
    -- Rien ne paraît sans une relecture humaine, nommée et datée.
    verifie     BOOLEAN      NOT NULL DEFAULT FALSE,
    verifie_par UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    verifie_le  TIMESTAMPTZ,
    propose_par UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    motif_refus VARCHAR(400),
    refuse_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_baobab_verifie CHECK (NOT verifie OR verifie_le IS NOT NULL),
    CONSTRAINT ck_baobab_source CHECK (NOT verifie OR genre = 'lieu' OR btrim(COALESCE(source, '')) <> '')
);
CREATE INDEX IF NOT EXISTS idx_baobab_visible ON retrouve_amis.baobab_fiche (genre, theme) WHERE verifie;

CREATE TABLE IF NOT EXISTS retrouve_amis.baobab_souvenir (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    fiche_id   UUID         NOT NULL REFERENCES retrouve_amis.baobab_fiche(id) ON DELETE CASCADE,
    membre_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    decennie   INT          NOT NULL CHECK (decennie BETWEEN 1920 AND 2100 AND decennie % 10 = 0),
    texte      VARCHAR(160) NOT NULL CHECK (btrim(texte) <> ''),
    etat       VARCHAR(10)  NOT NULL DEFAULT 'en_attente' CHECK (etat IN ('en_attente', 'publie', 'refuse')),
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_baobab_souvenir ON retrouve_amis.baobab_souvenir (fiche_id, etat);

CREATE TABLE IF NOT EXISTS retrouve_amis.baobab_moi_aussi (
    souvenir_id UUID        NOT NULL REFERENCES retrouve_amis.baobab_souvenir(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (souvenir_id, membre_id)
);

-- Ce qu'on garde : une clé, un geste à transmettre ou à apprendre, une personnalité reconnue.
CREATE TABLE IF NOT EXISTS retrouve_amis.baobab_garde (
    fiche_id   UUID        NOT NULL REFERENCES retrouve_amis.baobab_fiche(id) ON DELETE CASCADE,
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    sorte      VARCHAR(10) NOT NULL CHECK (sorte IN ('cle', 'transmet', 'apprend', 'reconnu')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (fiche_id, membre_id)
);
