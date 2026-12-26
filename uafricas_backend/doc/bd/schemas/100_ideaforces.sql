-- ============================================================================
-- 100 : Ideaforces et l'Observatoire de l'intégration africaine
--       (maquette de l'équipe design, `Bouillons/ideaforces-v3`)
-- ============================================================================
--
-- Une seule page, /universite/gouvernance/ideaforces, sur les routes
-- `/api/ideaforces` (`handlers/ideaforces.rs`).
--
--   governance.idea_force              la table EN PLACE, étendue : les idées
--                                      déjà publiées restent, le fil, le
--                                      back-office et les réactions la lisent
--                                      toujours. Une idée cachée = 'suspendu'.
--   governance.ideaforces_soutien      un soutien par membre (idée ou avis)
--   governance.ideaforces_commentaire  avis, offres d'aide et forces ajoutées
--   governance.ideaforces_signalement  un par membre et par contenu
--   governance.ideaforces_rendez_vous  concours de la semaine, consultation du mois
--   governance.ideaforces_avis         l'avis d'un membre sur une consultation
--   governance.ideaforces_sponsor      les récompenses offertes
--   governance.ideaforces_institution  l'institution confirmée d'un compte
--   governance.ideaforces_code         codes envoyés aux courriels officiels
--                                      (hachés ; l'adresse n'est pas gardée)
--   governance.ideaforces_barometre    les réponses ; _mois et _point : le
--                                      relevé du 1er de chaque mois
--   governance.ideaforces_note         note des usagers sur un pays (1 à 5)
--   governance.ideaforces_indice       notes des experts (0 à 100)
--   governance.ideaforces_document     notes, alertes et rapports
--   governance.ideaforces_comite       comité directeur
--   governance.ideaforces_contribution témoignages et chiffres d'une étude
--   governance.ideaforces_suivi        « prévenez-moi à la parution »
--   governance.ideaforces_agent        appels de l'agent (compte seul, aucun texte)
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

-- ── 1. Les idées ───────────────────────────────────────────────────────────
ALTER TABLE governance.idea_force
    -- « Toute l’Afrique », une région, un pays ou une diaspora, tel que la page
    -- le nomme. `pays_id` reste posé quand c'est un pays connu de shared.pays.
    ADD COLUMN IF NOT EXISTS territoire          VARCHAR(80),
    ADD COLUMN IF NOT EXISTS theme               VARCHAR(30),
    ADD COLUMN IF NOT EXISTS sujet               VARCHAR(200),
    ADD COLUMN IF NOT EXISTS sujet_propose       BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS pour                TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS echelle             VARCHAR(10),
    ADD COLUMN IF NOT EXISTS appel               BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS origine_id          UUID REFERENCES governance.idea_force(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS exemple             VARCHAR(300),
    ADD COLUMN IF NOT EXISTS limite              VARCHAR(400),
    ADD COLUMN IF NOT EXISTS acteurs             VARCHAR(300),
    ADD COLUMN IF NOT EXISTS outils              VARCHAR(300),
    ADD COLUMN IF NOT EXISTS chacun              VARCHAR(600),
    ADD COLUMN IF NOT EXISTS type_auteur         VARCHAR(20) NOT NULL DEFAULT 'citoyen',
    ADD COLUMN IF NOT EXISTS type_autre          VARCHAR(60),
    -- L'institution au moment de la publication. `verifiee` : son courriel est
    -- officiel ; sinon la mention « à vérifier » paraît à côté du nom du membre.
    ADD COLUMN IF NOT EXISTS institution_nom     VARCHAR(90),
    ADD COLUMN IF NOT EXISTS institution_type    VARCHAR(20),
    ADD COLUMN IF NOT EXISTS institution_domaine VARCHAR(120),
    ADD COLUMN IF NOT EXISTS institution_verifiee BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS rendez_vous_id      UUID,
    ADD COLUMN IF NOT EXISTS photo_accord        BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS photo_refus         VARCHAR(120),
    -- Faux : l'auteur n'a pas voulu relayer son idée sur le fil d'actualité.
    ADD COLUMN IF NOT EXISTS sur_fil             BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN IF NOT EXISTS etape               VARCHAR(12) NOT NULL DEFAULT 'debat',
    ADD COLUMN IF NOT EXISTS synthese            TEXT,
    ADD COLUMN IF NOT EXISTS synthese_avant      TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS cachee_par          VARCHAR(12),
    -- Les signalements d'avant cette date ne comptent plus (idée corrigée, ou
    -- remise en ligne par l'équipe).
    ADD COLUMN IF NOT EXISTS signalements_depuis TIMESTAMPTZ;

-- Une idée peut toucher tout le continent, une région ou les diasporas.
ALTER TABLE governance.idea_force ALTER COLUMN pays_id DROP NOT NULL;

ALTER TABLE governance.idea_force
    DROP CONSTRAINT IF EXISTS ck_idea_force_etape,
    DROP CONSTRAINT IF EXISTS ck_idea_force_echelle,
    DROP CONSTRAINT IF EXISTS ck_idea_force_cachee,
    DROP CONSTRAINT IF EXISTS ck_idea_force_lieu,
    DROP CONSTRAINT IF EXISTS ck_idea_force_institution;
ALTER TABLE governance.idea_force
    ADD CONSTRAINT ck_idea_force_etape   CHECK (etape IN ('debat', 'synthese', 'consulter', 'africalive')),
    ADD CONSTRAINT ck_idea_force_echelle CHECK (echelle IS NULL OR echelle IN ('nous', 'commune', 'pays', 'afrique')),
    ADD CONSTRAINT ck_idea_force_cachee  CHECK (cachee_par IS NULL OR cachee_par IN ('signalements', 'equipe')),
    ADD CONSTRAINT ck_idea_force_lieu    CHECK (pays_id IS NOT NULL OR territoire IS NOT NULL),
    ADD CONSTRAINT ck_idea_force_institution CHECK (NOT institution_verifiee OR institution_nom IS NOT NULL);

CREATE INDEX IF NOT EXISTS idx_idea_force_publiees
    ON governance.idea_force (created_at DESC) WHERE deleted_at IS NULL AND etat = 'publie';
CREATE INDEX IF NOT EXISTS idx_idea_force_auteur
    ON governance.idea_force (cree_par, created_at DESC) WHERE deleted_at IS NULL;

-- ── 2. Concours et consultations ───────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.ideaforces_rendez_vous (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    genre       VARCHAR(12) NOT NULL CHECK (genre IN ('concours', 'consultation')),
    question    VARCHAR(200) NOT NULL CHECK (btrim(question) <> ''),
    theme       VARCHAR(30) NOT NULL,
    -- Le défi auquel répond le concours.
    sujet       VARCHAR(200),
    -- Les réponses possibles ; `favorables` : celles qui comptent comme un oui.
    choix       TEXT[] NOT NULL DEFAULT '{}',
    favorables  TEXT[] NOT NULL DEFAULT '{}',
    -- Du lundi au dimanche pour un concours, le mois entier pour une consultation.
    debut       DATE NOT NULL,
    fin         DATE NOT NULL,
    -- Ce qui a suivi le vote (« Présentée sur Africalive »), écrit par l'équipe.
    suite       VARCHAR(120),
    cree_par    UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_ideaforces_rdv UNIQUE (genre, debut),
    CONSTRAINT ck_ideaforces_rdv_dates CHECK (fin >= debut),
    CONSTRAINT ck_ideaforces_rdv_choix CHECK (
        (genre = 'consultation' AND cardinality(choix) BETWEEN 2 AND 6 AND favorables <@ choix AND cardinality(favorables) >= 1)
        OR (genre = 'concours' AND sujet IS NOT NULL AND cardinality(choix) = 0))
);

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_idea_force_rendez_vous') THEN
        ALTER TABLE governance.idea_force ADD CONSTRAINT fk_idea_force_rendez_vous
            FOREIGN KEY (rendez_vous_id) REFERENCES governance.ideaforces_rendez_vous(id) ON DELETE SET NULL;
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS governance.ideaforces_avis (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    rendez_vous_id UUID NOT NULL REFERENCES governance.ideaforces_rendez_vous(id) ON DELETE CASCADE,
    membre_id      UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    choix          TEXT NOT NULL,
    texte          VARCHAR(600) NOT NULL DEFAULT '',
    photo_accord   BOOLEAN NOT NULL DEFAULT FALSE,
    -- Le pays du membre quand il répond : la carte des votes ne bouge plus s'il déménage.
    pays_id        UUID REFERENCES shared.pays(id) ON DELETE SET NULL,
    cache          BOOLEAN NOT NULL DEFAULT FALSE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_ideaforces_avis UNIQUE (rendez_vous_id, membre_id)
);

-- ── 3. Soutiens, commentaires, signalements ────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.ideaforces_soutien (
    cible_type VARCHAR(6) NOT NULL CHECK (cible_type IN ('idee', 'avis')),
    cible_id   UUID NOT NULL,
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (cible_type, cible_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_soutien_membre ON governance.ideaforces_soutien (membre_id);

CREATE TABLE IF NOT EXISTS governance.ideaforces_commentaire (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    idee_id    UUID NOT NULL REFERENCES governance.idea_force(id) ON DELETE CASCADE,
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    -- NULL : un avis ; 'aide' : « Je peux aider » ; sinon une des six forces.
    force      VARCHAR(10) CHECK (force IS NULL OR force IN ('aide', 'probleme', 'solution', 'pas', 'cout', 'exemple', 'limite')),
    texte      VARCHAR(600) NOT NULL CHECK (btrim(texte) <> ''),
    cache      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_commentaire_idee ON governance.ideaforces_commentaire (idee_id, created_at);
CREATE INDEX IF NOT EXISTS idx_ideaforces_commentaire_membre ON governance.ideaforces_commentaire (membre_id, created_at);

CREATE TABLE IF NOT EXISTS governance.ideaforces_signalement (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    cible_type VARCHAR(12) NOT NULL CHECK (cible_type IN ('idee', 'commentaire', 'avis', 'contribution')),
    cible_id   UUID NOT NULL,
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif      VARCHAR(60) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_ideaforces_signalement UNIQUE (cible_type, cible_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_signalement_membre ON governance.ideaforces_signalement (membre_id, created_at);

-- ── 4. Récompenses ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.ideaforces_sponsor (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id      UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    sponsor        VARCHAR(80) NOT NULL CHECK (btrim(sponsor) <> ''),
    lot            VARCHAR(80) NOT NULL CHECK (btrim(lot) <> ''),
    -- 'concours', 'consultation' ou le titre d'un défi.
    cible          VARCHAR(200) NOT NULL,
    rendez_vous_id UUID REFERENCES governance.ideaforces_rendez_vous(id) ON DELETE SET NULL,
    -- promis : annoncée ; remis : le gagnant l'a confirmée ; retire : rien reçu
    -- 14 jours après le vote ; sans_gagnant : personne n'a participé.
    etat           VARCHAR(12) NOT NULL DEFAULT 'promis'
                   CHECK (etat IN ('promis', 'remis', 'retire', 'sans_gagnant')),
    -- Fin du vote : le gagnant est désigné à ce moment.
    vote_fin       TIMESTAMPTZ NOT NULL,
    gagnant_id     UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    idee_id        UUID REFERENCES governance.idea_force(id) ON DELETE SET NULL,
    echeance       TIMESTAMPTZ,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_ideaforces_sponsor_remis CHECK (etat <> 'remis' OR echeance IS NOT NULL)
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_sponsor_etat ON governance.ideaforces_sponsor (etat, vote_fin);

-- ── 5. Institutions ────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.ideaforces_institution (
    membre_id     UUID PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    nom           VARCHAR(90) NOT NULL,
    type          VARCHAR(20) NOT NULL,
    domaine       VARCHAR(120) NOT NULL,
    -- Vide : domaine officiel et nom reconnu dans l'adresse.
    doute         VARCHAR(80) NOT NULL DEFAULT '',
    confirmee_le  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    fin           TIMESTAMPTZ NOT NULL
);

CREATE TABLE IF NOT EXISTS governance.ideaforces_code (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    nom        VARCHAR(90) NOT NULL,
    type       VARCHAR(20) NOT NULL,
    -- Le domaine seul : l'adresse complète n'est gardée nulle part.
    domaine    VARCHAR(120) NOT NULL,
    code_hash  CHAR(64) NOT NULL,
    essais     SMALLINT NOT NULL DEFAULT 0,
    utilise    BOOLEAN NOT NULL DEFAULT FALSE,
    expire_at  TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_code_membre ON governance.ideaforces_code (membre_id, created_at DESC);

-- ── 6. L'Observatoire ──────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.ideaforces_barometre (
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    question   VARCHAR(20) NOT NULL,
    note       SMALLINT NOT NULL CHECK (note BETWEEN 1 AND 5),
    -- 0 Ouest, 1 Centre, 2 Est, 3 australe, 4 Nord, 5 diasporas.
    region     SMALLINT NOT NULL CHECK (region BETWEEN 0 AND 5),
    -- Un des 54 États, ou NULL (réponse donnée hors d'Afrique).
    pays       CHAR(2),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, question)
);
-- Le mois relevé, même sans réponse : un relevé par mois, jamais deux.
CREATE TABLE IF NOT EXISTS governance.ideaforces_barometre_mois (
    mois    DATE PRIMARY KEY CHECK (EXTRACT(DAY FROM mois) = 1),
    fait_le TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS governance.ideaforces_barometre_point (
    mois     DATE NOT NULL REFERENCES governance.ideaforces_barometre_mois(mois) ON DELETE CASCADE,
    question VARCHAR(20) NOT NULL,
    region   SMALLINT NOT NULL,
    pays     CHAR(2),
    notes    INT[] NOT NULL CHECK (cardinality(notes) = 5),
    CONSTRAINT uq_ideaforces_point UNIQUE NULLS NOT DISTINCT (mois, question, region, pays)
);

CREATE TABLE IF NOT EXISTS governance.ideaforces_note (
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pays       CHAR(2) NOT NULL,
    dimension  VARCHAR(20) NOT NULL,
    note       SMALLINT NOT NULL CHECK (note BETWEEN 1 AND 5),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, pays, dimension)
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_note_pays ON governance.ideaforces_note (pays, dimension);

CREATE TABLE IF NOT EXISTS governance.ideaforces_indice (
    pays       CHAR(2) PRIMARY KEY,
    -- { "nationalite": 62, … } : une note absente reste absente, jamais zéro.
    notes      JSONB NOT NULL DEFAULT '{}'::jsonb,
    modifie_par UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS governance.ideaforces_document (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    -- NULL : une note ou une alerte générale.
    pays       CHAR(2),
    type       VARCHAR(10) NOT NULL CHECK (type IN ('Note', 'Alerte', 'Rapport')),
    titre      VARCHAR(200) NOT NULL CHECK (btrim(titre) <> ''),
    -- « Pour qui ? » d'une note générale (« Pour les ministères du Commerce »).
    pour       VARCHAR(120),
    image      VARCHAR(20) CHECK (image IS NULL OR image IN ('note-alerte', 'note-frontiere', 'note-diplome')),
    lien       VARCHAR(500) CHECK (lien IS NULL OR lien ~* '^https?://'),
    cree_par   UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ
);

CREATE TABLE IF NOT EXISTS governance.ideaforces_comite (
    id       BIGINT PRIMARY KEY,
    ordre    SMALLINT NOT NULL,
    fonction VARCHAR(120) NOT NULL,
    nom      VARCHAR(120) NOT NULL DEFAULT '',
    photo    VARCHAR(300) NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS governance.ideaforces_contribution (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    etude      VARCHAR(200) NOT NULL,
    genre      VARCHAR(20) NOT NULL,
    texte      VARCHAR(1000) NOT NULL CHECK (btrim(texte) <> ''),
    lien       VARCHAR(500) CHECK (lien IS NULL OR lien ~* '^https?://'),
    cache      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_contribution_membre ON governance.ideaforces_contribution (membre_id, created_at);

CREATE TABLE IF NOT EXISTS governance.ideaforces_suivi (
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    titre      VARCHAR(200) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, titre)
);

CREATE TABLE IF NOT EXISTS governance.ideaforces_agent (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ideaforces_agent_membre ON governance.ideaforces_agent (membre_id, created_at);

COMMIT;
