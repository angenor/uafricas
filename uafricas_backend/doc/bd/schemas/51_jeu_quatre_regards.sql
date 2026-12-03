-- ════════════════════════════════════════════════════════════════════════════
-- 51 — « Quatre regards, un mot » (feature 026)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37, 38 et 46. Additive et idempotente : se joue AVANT le déploiement.
--
-- Un cinquième type de réponse, `mot` : quatre photos montrent un même mot, le
-- joueur le compose avec une réserve de lettres. Il passe par le moteur
-- existant (tirage, horloge, `evaluer`, `crediter`, revue) sans chemin
-- parallèle :
--
--   • la réserve réutilise `propositions` (une lettre A–Z par élément), STOCKÉE
--     MÉLANGÉE : la clé d'une lettre est son rang, qui ne dit donc rien du mot ;
--   • `solution` est une suite de clés qui épelle le mot ;
--   • le mot (`mot`) n'est jamais servi avant la réponse ;
--   • les quatre photos sont quatre tableaux alignés, dans la ligne même de
--     l'épreuve : servir une épreuve ne coûte aucune requête de plus.
--
-- Les indices payants (révéler une lettre, retirer les intrus) sont tenus dans
-- `jeu.indice_mot` ; leur coût, en pourcentage, est retiré du SCORE de jeu
-- crédité, jamais des points d'engagement.

BEGIN;

-- ── 1. Module « Quatre regards » : l'entrée dédiée ──────────────────────────
INSERT INTO jeu.module (code, libelle, route, icone, ordre) VALUES
    ('regards', 'Quatre regards', '/activites', 'eye', 5)
ON CONFLICT (code) DO NOTHING;

-- ── 2. Épreuve : colonnes du type `mot` ─────────────────────────────────────
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS mot                 TEXT;
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS mot_langue          VARCHAR(60);
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS mot_traduction      TEXT;
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS photos_url          TEXT[];
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS photos_alt          TEXT[];
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS photos_credit       TEXT[];
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS photos_source       TEXT[];
-- Case de revue « aucune photo ne montre le mot écrit » (FR-018) ; remise à
-- FALSE dès que le mot ou une photo change (FR-019).
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS mot_absent_confirme BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_type_reponse;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_type_reponse
    CHECK (type_reponse IN ('choix', 'carte', 'ordre', 'paires', 'mot'));

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_solution_si_ordre_paires;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_solution_si_ordre_paires
    CHECK ((solution IS NOT NULL) = (type_reponse IN ('ordre', 'paires', 'mot')));

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_mot_si_mot;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_mot_si_mot
    CHECK ((mot IS NOT NULL) = (type_reponse = 'mot')
       AND (photos_url IS NOT NULL) = (type_reponse = 'mot'));

-- Une réserve de 5 à 16 lettres d'un caractère, un mot de 3 à 12 lettres
-- distinctes de clés, au moins une lettre intruse, quatre photos créditées.
ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_mot;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_mot CHECK (
    type_reponse <> 'mot'
    OR (btrim(mot) <> ''
        AND cardinality(propositions) BETWEEN 5 AND 16
        AND cardinality(solution) BETWEEN 3 AND 12
        AND cardinality(solution) < cardinality(propositions)
        AND cardinality(photos_url) = 4
        AND cardinality(photos_alt) = 4
        AND cardinality(photos_credit) = 4
        AND cardinality(photos_source) = 4
        AND array_position(photos_alt, '') IS NULL
        AND array_position(photos_credit, '') IS NULL
        AND media_type IS NULL));

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_traduction;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_traduction
    CHECK (mot_langue IS NULL OR btrim(COALESCE(mot_traduction, '')) <> '');

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_mot_revu;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_mot_revu
    CHECK (type_reponse <> 'mot' OR etat <> 'jouable' OR mot_absent_confirme);

-- ── 3. Indices achetés ───────────────────────────────────────────────────────
-- Une ligne par (partie, rang, nature) : le rejeu d'un achat ne facture pas
-- deux fois ; un second « lettre » incrémente `nombre`, volontairement.
CREATE TABLE IF NOT EXISTS jeu.indice_mot (
    partie_id   UUID        NOT NULL REFERENCES jeu.partie(id) ON DELETE CASCADE,
    rang        SMALLINT    NOT NULL,
    nature      VARCHAR(8)  NOT NULL,
    nombre      SMALLINT    NOT NULL DEFAULT 1,
    cout_pct    SMALLINT    NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (partie_id, rang, nature),
    CONSTRAINT ck_indice_nature CHECK (nature IN ('lettre', 'intrus')),
    CONSTRAINT ck_indice_nombre CHECK (nombre BETWEEN 1 AND 2 AND (nature = 'lettre' OR nombre = 1)),
    CONSTRAINT ck_indice_cout   CHECK (cout_pct BETWEEN 0 AND 100)
);

-- ── 4. Réglages : coût des indices, en pourcentage du score de l'épreuve ────
ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS cout_indice_lettre_pct SMALLINT NOT NULL DEFAULT 25;
ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS cout_indice_intrus_pct SMALLINT NOT NULL DEFAULT 30;
ALTER TABLE jeu.regles DROP CONSTRAINT IF EXISTS ck_regles_cout_indices;
ALTER TABLE jeu.regles ADD  CONSTRAINT ck_regles_cout_indices
    CHECK (cout_indice_lettre_pct BETWEEN 0 AND 50 AND cout_indice_intrus_pct BETWEEN 0 AND 50);

COMMIT;
