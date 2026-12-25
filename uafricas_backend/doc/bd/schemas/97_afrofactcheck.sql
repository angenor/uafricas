-- ════════════════════════════════════════════════════════════════════
-- 97_afrofactcheck.sql — Afrofactcheck (maquette du 23/12/2026)
-- ════════════════════════════════════════════════════════════════════
--
--  Additive et rejouable. Suppose 10, 10f, 10g, 10h, 82 et 83.
--
--  Un sujet reste une ligne de governance.factcheck. `origine` dit d'où il
--  vient :
--    fil       publications d'avant Afrofactcheck et du fil (inchangées) ;
--    africans  jeux de la liste Afrofactcheck (seed 031), jouables ;
--    membre    sujets lancés par les membres, contrôlés avant de paraître.
--
--  Un jeu non vérifié reste `brouillon` : `ck_factcheck_jeu_publie` interdit
--  de le publier sans verdict, réponse, source et date de vérification.
--  Rien n'est supprimé.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

ALTER TABLE governance.factcheck
    ADD COLUMN IF NOT EXISTS code               VARCHAR(40),
    ADD COLUMN IF NOT EXISTS origine            VARCHAR(10) NOT NULL DEFAULT 'fil',
    ADD COLUMN IF NOT EXISTS portee             VARCHAR(16),
    ADD COLUMN IF NOT EXISTS theme              VARCHAR(20),
    ADD COLUMN IF NOT EXISTS pays_iso           TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS reponse            TEXT,
    ADD COLUMN IF NOT EXISTS detail             TEXT,
    ADD COLUMN IF NOT EXISTS source_nom         TEXT,
    ADD COLUMN IF NOT EXISTS source_lien        TEXT,
    ADD COLUMN IF NOT EXISTS source_a_remplacer BOOLEAN NOT NULL DEFAULT FALSE,
    -- « Le mot qui ment » : la phrase en morceaux, le rang du faux (dès 0), le bon.
    ADD COLUMN IF NOT EXISTS morceaux           TEXT[],
    ADD COLUMN IF NOT EXISTS morceau_faux       SMALLINT,
    ADD COLUMN IF NOT EXISTS mot_juste          TEXT,
    -- Noms de fichiers de public/afrofactcheck/photos, sans extension.
    ADD COLUMN IF NOT EXISTS photo              VARCHAR(40),
    ADD COLUMN IF NOT EXISTS photo_reponse      VARCHAR(40),
    ADD COLUMN IF NOT EXISTS verifie_le         TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS verifie_par        UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    -- Sujets des membres.
    ADD COLUMN IF NOT EXISTS facon              VARCHAR(10),
    ADD COLUMN IF NOT EXISTS cible              VARCHAR(8) NOT NULL DEFAULT 'tous',
    ADD COLUMN IF NOT EXISTS cercle_id          UUID REFERENCES social.cercle(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS controle           VARCHAR(6),
    ADD COLUMN IF NOT EXISTS controle_detail    JSONB,
    ADD COLUMN IF NOT EXISTS relecture          VARCHAR(12),
    ADD COLUMN IF NOT EXISTS motif_refus        TEXT,
    ADD COLUMN IF NOT EXISTS corrections        SMALLINT NOT NULL DEFAULT 0,
    -- Le grand vote : ouvert au premier vote, fermé 24 h après.
    ADD COLUMN IF NOT EXISTS vote_ouvert_le     TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS vote_ferme_le      TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS vote_tour          SMALLINT NOT NULL DEFAULT 1,
    -- Dernier tour dont la fin a été annoncée aux votants.
    ADD COLUMN IF NOT EXISTS vote_averti_tour   SMALLINT NOT NULL DEFAULT 0;

CREATE UNIQUE INDEX IF NOT EXISTS uq_factcheck_code ON governance.factcheck (code) WHERE code IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_factcheck_origine ON governance.factcheck (origine, etat) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_factcheck_pays_iso ON governance.factcheck USING GIN (pays_iso);

DO $$
DECLARE
    c RECORD;
BEGIN
    FOR c IN SELECT * FROM (VALUES
        ('ck_factcheck_origine',  $q$origine IN ('fil', 'africans', 'membre')$q$),
        ('ck_factcheck_portee',   $q$portee IN ('continent', 'pays', 'afrodescendants')$q$),
        ('ck_factcheck_facon',    $q$facon IN ('vote', 'pagne', 'mot', 'perles', 'arguments')$q$),
        ('ck_factcheck_cible',    $q$cible IN ('tous', 'amis', 'groupe')$q$),
        ('ck_factcheck_controle', $q$controle IN ('vert', 'orange', 'rouge')$q$),
        ('ck_factcheck_relecture', $q$relecture IN ('a_corriger', 'en_attente', 'acceptee', 'refusee')$q$),
        ('ck_factcheck_mot',      $q$morceaux IS NULL OR (cardinality(morceaux) BETWEEN 2 AND 12
                                     AND morceau_faux IS NOT NULL AND morceau_faux >= 0
                                     AND morceau_faux < cardinality(morceaux)
                                     AND mot_juste IS NOT NULL AND btrim(mot_juste) <> '')$q$),
        ('ck_factcheck_jeu',      $q$origine = 'fil' OR (portee IS NOT NULL AND theme IS NOT NULL)$q$),
        ('ck_factcheck_jeu_publie', $q$origine <> 'africans' OR etat <> 'publie'
                                     OR (verifie_le IS NOT NULL AND COALESCE(verdict IN ('vrai', 'faux', 'partiellement_vrai'), FALSE)
                                         AND btrim(COALESCE(reponse, '')) <> '' AND COALESCE(source_lien, '') ~ '^https://')$q$),
        -- L'agent ne valide jamais seul un sujet orange ou rouge.
        ('ck_factcheck_membre_publie', $q$origine <> 'membre' OR etat <> 'publie'
                                     OR COALESCE(controle = 'vert', FALSE) OR COALESCE(relecture = 'acceptee', FALSE)$q$),
        ('ck_factcheck_refus',    $q$relecture IS DISTINCT FROM 'refusee' OR btrim(COALESCE(motif_refus, '')) <> ''$q$)
    ) AS v(nom, regle) LOOP
        IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = c.nom
                          AND conrelid = 'governance.factcheck'::regclass) THEN
            EXECUTE format('ALTER TABLE governance.factcheck ADD CONSTRAINT %I CHECK (%s)', c.nom, c.regle);
        END IF;
    END LOOP;
END $$;

-- « Les arguments » : un commentaire de plus, sans soutien ni contradiction.
DO $$
DECLARE
    nom TEXT;
BEGIN
    SELECT conname INTO nom FROM pg_constraint
     WHERE conrelid = 'governance.factcheck_commentaire'::regclass AND contype = 'c'
       AND pg_get_constraintdef(oid) LIKE '%type_commentaire%' AND pg_get_constraintdef(oid) NOT LIKE '%argument%'
     LIMIT 1;
    IF nom IS NOT NULL THEN
        EXECUTE format('ALTER TABLE governance.factcheck_commentaire DROP CONSTRAINT %I', nom);
        ALTER TABLE governance.factcheck_commentaire
            ADD CONSTRAINT factcheck_commentaire_type_commentaire_check
            CHECK (type_commentaire IN ('soutien', 'contradiction', 'argument'));
    END IF;
END $$;

-- ── Parties ─────────────────────────────────────────────────────────
-- Sans compte, `membre_id` est nul : l'identifiant tiré au hasard sert de clé,
-- et la partie est effacée au bout de deux jours.
CREATE TABLE IF NOT EXISTS governance.factcheck_partie (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id    UUID REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    jeu          VARCHAR(8) NOT NULL CHECK (jeu IN ('pagne', 'mot', 'perles')),
    choix        JSONB NOT NULL DEFAULT '{}',
    sujets       UUID[] NOT NULL CHECK (cardinality(sujets) BETWEEN 1 AND 10),
    comptees     SMALLINT NOT NULL DEFAULT 0,
    bonnes       SMALLINT NOT NULL DEFAULT 0,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    terminee_le  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_fc_partie_membre ON governance.factcheck_partie (membre_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_fc_partie_visiteur ON governance.factcheck_partie (created_at) WHERE membre_id IS NULL;

CREATE TABLE IF NOT EXISTS governance.factcheck_partie_reponse (
    partie_id   UUID NOT NULL REFERENCES governance.factcheck_partie(id) ON DELETE CASCADE,
    sujet_id    UUID NOT NULL REFERENCES governance.factcheck(id) ON DELETE CASCADE,
    choix       VARCHAR(4) CHECK (choix IN ('vrai', 'faux')),
    -- « Le mot qui ment » : rangs touchés à tort.
    rates       SMALLINT[] NOT NULL DEFAULT '{}',
    -- NULL = sujet à nuancer, hors du score ; FALSE + trouve = trouvé après une erreur.
    juste       BOOLEAN,
    trouve      BOOLEAN NOT NULL DEFAULT TRUE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (partie_id, sujet_id)
);

-- ── Duels ───────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.factcheck_duel (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    facon          VARCHAR(6) NOT NULL CHECK (facon IN ('ami', 'lien', 'ouvert', 'ici')),
    choix          VARCHAR(8) NOT NULL DEFAULT 'deux' CHECK (choix IN ('deux', 'afrique', 'afro')),
    auteur_id      UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    adversaire_id  UUID REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    -- Prénom saisi : invité par lien, ou second joueur du même écran.
    nom_invite     VARCHAR(24),
    jeton_hash     VARCHAR(64) UNIQUE,
    sujets         UUID[] NOT NULL CHECK (cardinality(sujets) BETWEEN 1 AND 10),
    etat           VARCHAR(10) NOT NULL DEFAULT 'attente'
                   CHECK (etat IN ('attente', 'en_cours', 'termine', 'expire', 'annule', 'decline')),
    revanche_de    UUID REFERENCES governance.factcheck_duel(id) ON DELETE SET NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    accepte_le     TIMESTAMPTZ,
    expire_le      TIMESTAMPTZ NOT NULL,
    termine_le     TIMESTAMPTZ,
    CONSTRAINT ck_fc_duel_soi CHECK (adversaire_id IS DISTINCT FROM auteur_id),
    CONSTRAINT ck_fc_duel_adversaire CHECK (facon = 'ici' OR etat NOT IN ('en_cours', 'termine') OR adversaire_id IS NOT NULL)
);
CREATE INDEX IF NOT EXISTS idx_fc_duel_auteur ON governance.factcheck_duel (auteur_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_fc_duel_adversaire ON governance.factcheck_duel (adversaire_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_fc_duel_vivant ON governance.factcheck_duel (expire_le) WHERE etat IN ('attente', 'en_cours');

CREATE TABLE IF NOT EXISTS governance.factcheck_duel_reponse (
    duel_id     UUID NOT NULL REFERENCES governance.factcheck_duel(id) ON DELETE CASCADE,
    -- 1 = l'auteur du duel, 2 = l'adversaire. « Ici, à deux » n'a qu'un compte.
    cote        SMALLINT NOT NULL CHECK (cote IN (1, 2)),
    sujet_id    UUID NOT NULL REFERENCES governance.factcheck(id) ON DELETE CASCADE,
    choix       VARCHAR(4) NOT NULL CHECK (choix IN ('vrai', 'faux')),
    juste       BOOLEAN NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (duel_id, cote, sujet_id)
);

-- ── Le grand vote ───────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS governance.factcheck_vote (
    sujet_id    UUID NOT NULL REFERENCES governance.factcheck(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    tour        SMALLINT NOT NULL DEFAULT 1,
    choix       VARCHAR(4) NOT NULL CHECK (choix IN ('vrai', 'faux')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    vu_le       TIMESTAMPTZ,
    PRIMARY KEY (sujet_id, membre_id, tour)
);
CREATE INDEX IF NOT EXISTS idx_fc_vote_membre ON governance.factcheck_vote (membre_id) WHERE vu_le IS NULL;

COMMIT;
