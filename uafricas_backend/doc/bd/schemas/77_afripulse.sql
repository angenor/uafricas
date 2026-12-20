-- ============================================================================
-- 77 : Afripulse, la nouvelle page (maquette de l'équipe design, 17/12/2026)
-- ============================================================================
--
-- Les données propres aux membres de la page /afripulse, servies par les routes
-- `/api/afripulse` (`handlers/afripulse.rs`). Le contenu des fiches (lieux,
-- plats, personnalités, visas, climat…) vient de la page elle-même ; ces
-- tables gardent ce que les membres y ajoutent :
--
--   afripulse_marque        pays visités, rêvés, tamponnés au jeu, aimés ;
--                           fêtes dont on veut le rappel
--   afripulse_voyage        circuits gardés dans le passeport
--   afripulse_reaction      j'aime / je n'aime pas sur un lieu, un plat, une adresse
--   afripulse_retour        appréciations (note sur 5 et mot), publiées aussitôt
--   afripulse_contribution  ajouts et corrections, publiés après relecture
--   afripulse_avis          idées pour mieux accueillir, publiées après relecture
--   afripulse_promotion     mises en avant payées d'une semaine (hôte, office, agence)
--   afripulse_tarif         prix d'une semaine, fixés par l'administrateur (une ligne)
--
-- Les codes de pays sont ceux de la page : ISO 3166-1 alpha-2 en minuscules.
-- Relecture : administrateurs et permission `fiche_pays.moderer` (migration 68).
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS country_profile.afripulse_marque (
    utilisateur_id UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    genre          VARCHAR(10) NOT NULL,
    -- Code de pays, ou identifiant de fête pour un rappel.
    valeur         VARCHAR(80) NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, genre, valeur),
    CONSTRAINT ck_afripulse_marque_genre
        CHECK (genre IN ('visites', 'reves', 'tampons', 'aimes', 'rappels'))
);

CREATE TABLE IF NOT EXISTS country_profile.afripulse_voyage (
    utilisateur_id UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    -- Identifiant donné par la page (durée, mois et pays) : le même circuit
    -- composé deux fois ne se garde qu'une fois.
    id             VARCHAR(200) NOT NULL,
    jours          SMALLINT     NOT NULL,
    mois           SMALLINT     NOT NULL,
    pays           TEXT[]       NOT NULL,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, id),
    CONSTRAINT ck_afripulse_voyage CHECK (
        jours BETWEEN 1 AND 90 AND mois BETWEEN 0 AND 11
        AND cardinality(pays) BETWEEN 1 AND 10)
);

CREATE TABLE IF NOT EXISTS country_profile.afripulse_reaction (
    utilisateur_id UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    -- `pays/rubrique/id`, par exemple `ci/plats/kedjenou-de-poulet`.
    cle            VARCHAR(200) NOT NULL,
    avis           VARCHAR(8)   NOT NULL,
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, cle),
    CONSTRAINT ck_afripulse_reaction_avis CHECK (avis IN ('aime', 'non'))
);
CREATE INDEX IF NOT EXISTS idx_afripulse_reaction_cle ON country_profile.afripulse_reaction (cle);

CREATE TABLE IF NOT EXISTS country_profile.afripulse_retour (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    cle            VARCHAR(200) NOT NULL,
    -- 0 : un mot sans étoiles.
    note           SMALLINT     NOT NULL DEFAULT 0,
    texte          VARCHAR(1000) NOT NULL DEFAULT '',
    auteur         VARCHAR(120) NOT NULL,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    -- Retiré par son auteur ou par l'équipe : les appréciations paraissent
    -- sans relecture, il faut pouvoir les ôter.
    retire_at      TIMESTAMPTZ,
    retire_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    CONSTRAINT ck_afripulse_retour CHECK (note BETWEEN 0 AND 5 AND (note > 0 OR btrim(texte) <> ''))
);
CREATE INDEX IF NOT EXISTS idx_afripulse_retour_public
    ON country_profile.afripulse_retour (created_at DESC) WHERE retire_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_afripulse_retour_auteur
    ON country_profile.afripulse_retour (utilisateur_id, created_at DESC);

CREATE TABLE IF NOT EXISTS country_profile.afripulse_contribution (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    pays           CHAR(2)      NOT NULL,
    rubrique       VARCHAR(12)  NOT NULL,
    -- `{ id, nom }` pour une correction, NULL pour un ajout.
    cible          JSONB,
    -- Les champs de la rubrique. `photo` : adresse sous /uploads/afripulse/.
    -- `registre` (numéro d'enregistrement d'une activité) ne sort jamais vers
    -- le public : seuls l'auteur et l'équipe le lisent.
    valeurs        JSONB        NOT NULL,
    points         SMALLINT     NOT NULL DEFAULT 0,
    profil         VARCHAR(10)  NOT NULL,
    statut         VARCHAR(8)   NOT NULL DEFAULT 'attente',
    -- Coche verte : activité contrôlée par l'équipe (numéro d'enregistrement).
    verifie        BOOLEAN      NOT NULL DEFAULT FALSE,
    auteur         VARCHAR(120) NOT NULL,
    decide_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at      TIMESTAMPTZ,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_afripulse_contribution_statut CHECK (statut IN ('attente', 'publiee', 'refusee')),
    CONSTRAINT ck_afripulse_contribution_rubrique CHECK (rubrique IN
        ('sites', 'plats', 'gens', 'memoires', 'savoirs', 'infos', 'secteurs', 'fetes', 'adresses', 'circuits')),
    CONSTRAINT ck_afripulse_contribution_profil CHECK (profil IN
        ('citoyen', 'diaspora', 'voyageur', 'hote', 'office', 'agence')),
    CONSTRAINT ck_afripulse_contribution_pays CHECK (pays ~ '^[a-z]{2}$')
);
CREATE INDEX IF NOT EXISTS idx_afripulse_contribution_publiee
    ON country_profile.afripulse_contribution (pays, rubrique) WHERE statut = 'publiee';
CREATE INDEX IF NOT EXISTS idx_afripulse_contribution_file
    ON country_profile.afripulse_contribution (created_at) WHERE statut = 'attente';
CREATE INDEX IF NOT EXISTS idx_afripulse_contribution_auteur
    ON country_profile.afripulse_contribution (utilisateur_id, created_at DESC);

CREATE TABLE IF NOT EXISTS country_profile.afripulse_avis (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    pays           CHAR(2)      NOT NULL,
    auteur         VARCHAR(120) NOT NULL,
    -- Où vit l'auteur, en clair (« Sénégal », « France »).
    vit            VARCHAR(80)  NOT NULL DEFAULT '',
    note           NUMERIC(3,2) NOT NULL,
    criteres       JSONB        NOT NULL,
    propositions   JSONB        NOT NULL DEFAULT '{}'::jsonb,
    texte          TEXT         NOT NULL DEFAULT '',
    statut         VARCHAR(8)   NOT NULL DEFAULT 'attente',
    decide_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at      TIMESTAMPTZ,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_afripulse_avis_statut CHECK (statut IN ('attente', 'publiee', 'refusee')),
    CONSTRAINT ck_afripulse_avis_note CHECK (note BETWEEN 1 AND 5),
    CONSTRAINT ck_afripulse_avis_pays CHECK (pays ~ '^[a-z]{2}$')
);
CREATE INDEX IF NOT EXISTS idx_afripulse_avis_publie
    ON country_profile.afripulse_avis (pays) WHERE statut = 'publiee';
CREATE INDEX IF NOT EXISTS idx_afripulse_avis_auteur
    ON country_profile.afripulse_avis (utilisateur_id, created_at DESC);

CREATE TABLE IF NOT EXISTS country_profile.afripulse_promotion (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    contribution_id UUID        NOT NULL REFERENCES country_profile.afripulse_contribution(id) ON DELETE CASCADE,
    utilisateur_id UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    -- `avant` : tête de liste et badge ; `pub` : en plus, une carte sur l'accueil.
    formule        VARCHAR(5)   NOT NULL,
    -- Prix en vigueur à la demande, repris par le serveur, jamais du navigateur.
    prix           NUMERIC(12,2) NOT NULL,
    devise         VARCHAR(10)  NOT NULL,
    statut         VARCHAR(8)   NOT NULL DEFAULT 'attente',
    debut          TIMESTAMPTZ,
    fin            TIMESTAMPTZ,
    decide_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_afripulse_promotion_formule CHECK (formule IN ('avant', 'pub')),
    CONSTRAINT ck_afripulse_promotion_statut CHECK (statut IN ('attente', 'active', 'refusee')),
    CONSTRAINT ck_afripulse_promotion_prix CHECK (prix >= 0),
    -- Une semaine lancée a toujours ses deux dates.
    CONSTRAINT ck_afripulse_promotion_dates CHECK (statut <> 'active' OR (debut IS NOT NULL AND fin > debut))
);
-- Une seule demande en attente par publication.
CREATE UNIQUE INDEX IF NOT EXISTS uq_afripulse_promotion_attente
    ON country_profile.afripulse_promotion (contribution_id) WHERE statut = 'attente';
CREATE INDEX IF NOT EXISTS idx_afripulse_promotion_active
    ON country_profile.afripulse_promotion (fin) WHERE statut = 'active';

CREATE TABLE IF NOT EXISTS country_profile.afripulse_tarif (
    id         BOOLEAN       PRIMARY KEY DEFAULT TRUE CHECK (id),
    -- NULL : pas en vente ; 0 : offert.
    avant      NUMERIC(12,2) CHECK (avant >= 0),
    pub        NUMERIC(12,2) CHECK (pub >= 0),
    devise     VARCHAR(10)   NOT NULL DEFAULT 'FCFA',
    -- Comment régler, en clair (numéro de paiement mobile, virement…).
    payer      VARCHAR(500)  NOT NULL DEFAULT '',
    modifie_par UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
INSERT INTO country_profile.afripulse_tarif (id) VALUES (TRUE) ON CONFLICT (id) DO NOTHING;

COMMIT;
