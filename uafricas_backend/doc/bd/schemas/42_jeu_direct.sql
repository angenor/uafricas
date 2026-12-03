-- ════════════════════════════════════════════════════════════════════════════
-- AFRICANS-WORLD — Jeu : le direct — Match en direct et Grand Quiz (feature 018)
-- ════════════════════════════════════════════════════════════════════════════
-- Additive ; suppose 37 (jeu) et 41 (série d'activité). Idempotente.
-- Aucune tâche de fond : le déroulé se calcule depuis l'heure de début, les
-- transitions (clôture, éliminations) se résolvent à la lecture sous verrou.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. MATCH EN DIRECT ──────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.match_direct (
    id               UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    titre            VARCHAR(120)  NOT NULL,
    theme            VARCHAR(200)  NOT NULL,
    pays_a_id        UUID          NOT NULL REFERENCES shared.pays(id),
    pays_b_id        UUID          NOT NULL REFERENCES shared.pays(id),
    format           VARCHAR(10)   NOT NULL DEFAULT 'pays',
    createur_a_id    UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    createur_b_id    UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    debut_at         TIMESTAMPTZ   NOT NULL,
    duree_minutes    SMALLINT      NOT NULL DEFAULT 5,
    sprint_secondes  SMALLINT      NOT NULL DEFAULT 60,
    etat             VARCHAR(10)   NOT NULL DEFAULT 'brouillon',
    points_a         INT           NOT NULL DEFAULT 0,
    points_b         INT           NOT NULL DEFAULT 0,
    soutiens_a       INT           NOT NULL DEFAULT 0,
    soutiens_b       INT           NOT NULL DEFAULT 0,
    vainqueur        CHAR(1),
    close_at         TIMESTAMPTZ,
    cree_par         UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at       TIMESTAMPTZ,

    CONSTRAINT ck_direct_titre     CHECK (btrim(titre) <> '' AND btrim(theme) <> ''),
    CONSTRAINT ck_direct_pays      CHECK (pays_a_id <> pays_b_id),
    CONSTRAINT ck_direct_format    CHECK (format IN ('pays', 'createurs')),
    CONSTRAINT ck_direct_createurs CHECK (
        (format = 'createurs') = (createur_a_id IS NOT NULL AND createur_b_id IS NOT NULL)
        AND (createur_a_id IS NULL OR createur_a_id <> createur_b_id)),
    CONSTRAINT ck_direct_duree     CHECK (duree_minutes BETWEEN 3 AND 30),
    CONSTRAINT ck_direct_sprint    CHECK (sprint_secondes BETWEEN 30 AND 120),
    CONSTRAINT ck_direct_etat      CHECK (etat IN ('brouillon', 'publie', 'annule')),
    CONSTRAINT ck_direct_vainqueur CHECK (vainqueur IS NULL OR vainqueur IN ('a', 'b'))
);

-- Créateurs exclus du direct par l'administration : leur jeton n'autorise
-- plus la publication, même redemandé.
ALTER TABLE jeu.match_direct ADD COLUMN IF NOT EXISTS createurs_exclus UUID[] NOT NULL DEFAULT '{}';

CREATE INDEX IF NOT EXISTS idx_match_direct_etat ON jeu.match_direct (etat, debut_at) WHERE deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS jeu.voix_direct (
    match_id        UUID         NOT NULL REFERENCES jeu.match_direct(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    camp            CHAR(1)      NOT NULL CHECK (camp IN ('a', 'b')),
    points          SMALLINT     NOT NULL CHECK (points IN (1, 2)),
    comptee         BOOLEAN      NOT NULL,
    pays_id         UUID         REFERENCES shared.pays(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (match_id, utilisateur_id)
);

-- ── 2. GRAND QUIZ ───────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.grand_quiz (
    id                UUID           PRIMARY KEY DEFAULT uuid_generate_v4(),
    titre             VARCHAR(120)   NOT NULL,
    debut_at          TIMESTAMPTZ    NOT NULL,
    nombre_questions  SMALLINT       NOT NULL DEFAULT 15,
    duree_question_s  SMALLINT       NOT NULL DEFAULT 10,
    pause_s           SMALLINT       NOT NULL DEFAULT 5,
    modules           VARCHAR(30)[]  NOT NULL,
    epreuve_ids       UUID[],
    etat              VARCHAR(10)    NOT NULL DEFAULT 'brouillon',
    derniere_traitee  SMALLINT       NOT NULL DEFAULT 0,
    close_at          TIMESTAMPTZ,
    cree_par          UUID           REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at        TIMESTAMPTZ    NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ    NOT NULL DEFAULT NOW(),
    deleted_at        TIMESTAMPTZ,

    CONSTRAINT ck_quiz_titre      CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_quiz_questions  CHECK (nombre_questions BETWEEN 5 AND 30),
    CONSTRAINT ck_quiz_duree      CHECK (duree_question_s BETWEEN 8 AND 20),
    CONSTRAINT ck_quiz_pause      CHECK (pause_s BETWEEN 3 AND 10),
    CONSTRAINT ck_quiz_modules    CHECK (cardinality(modules) >= 1),
    CONSTRAINT ck_quiz_tirage     CHECK (epreuve_ids IS NULL OR cardinality(epreuve_ids) = nombre_questions),
    CONSTRAINT ck_quiz_etat       CHECK (etat IN ('brouillon', 'publie', 'annule')),
    CONSTRAINT ck_quiz_publie     CHECK (etat <> 'publie' OR epreuve_ids IS NOT NULL)
);

CREATE INDEX IF NOT EXISTS idx_grand_quiz_etat ON jeu.grand_quiz (etat, debut_at) WHERE deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS jeu.participant_quiz (
    quiz_id         UUID         NOT NULL REFERENCES jeu.grand_quiz(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pays_id         UUID         REFERENCES shared.pays(id) ON DELETE SET NULL,
    elimine_a       SMALLINT,
    bonnes          SMALLINT     NOT NULL DEFAULT 0,
    inscrit_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (quiz_id, utilisateur_id)
);

CREATE TABLE IF NOT EXISTS jeu.reponse_quiz (
    quiz_id         UUID         NOT NULL REFERENCES jeu.grand_quiz(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    numero          SMALLINT     NOT NULL,
    proposition     SMALLINT     NOT NULL,
    correcte        BOOLEAN      NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (quiz_id, utilisateur_id, numero)
);

-- ── 3. Score de jeu du quiz : nouvelle origine de gain ──────────────────────
ALTER TABLE jeu.gain DROP CONSTRAINT IF EXISTS ck_gain_origine;
ALTER TABLE jeu.gain ADD CONSTRAINT ck_gain_origine CHECK (origine IN ('partie', 'defi', 'duel', 'concours', 'quiz'));

-- ── 4. Distinction « Champion du Grand Quiz » (0 point : H2) ────────────────
INSERT INTO engagement.regle_points
    (type_action, libelle, points, reputation_delta, plafond_journalier,
     plafond_mensuel, seuil_declencheur, categorie_id, actif)
SELECT 'jeu_quiz_vainqueur', 'Vainqueur d''un Grand Quiz', 0, 3, NULL, NULL, NULL,
       (SELECT id FROM engagement.categorie_points WHERE code = 'jeux'), TRUE
ON CONFLICT (type_action) DO NOTHING;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel, type_condition, parametre_action, seuil)
VALUES ('jeu_champion_quiz', 'Champion du Grand Quiz', 'Avoir survécu jusqu''à la dernière question d''un Grand Quiz.',
        'amber', 'trophy', 29, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_quiz_vainqueur', 1)
ON CONFLICT (code) DO NOTHING;

COMMIT;
