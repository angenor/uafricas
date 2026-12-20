-- ============================================================================
-- 70 : lexique collaboratif d'Afrolang
-- ============================================================================
--
-- Un membre propose une signification et le mot qui lui correspond dans une ou
-- plusieurs langues des salles publiques. Une ligne = UN mot dans UNE langue,
-- jugé seul : un modérateur peut connaître le wolof et pas le lingala. Les mots
-- de même signification (normalisée) se lisent ensemble, quel qu'en soit l'auteur.
--
-- `langue` recopie `afrolang.salle.langue_cible` (aucun référentiel de langues
-- n'existe, `langue_code` est vide) : l'API n'accepte qu'une langue listée par
-- `GET /api/afrolang/langues`. Un mot validé reste au lexique si la salle ferme.
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

-- ── Comparaison : casse, espaces, apostrophes et composition Unicode ───────
-- Les accents COMPTENT : dans une langue à tons ils changent le mot.
CREATE OR REPLACE FUNCTION afrolang.normaliser_terme(p_texte TEXT)
RETURNS TEXT LANGUAGE sql IMMUTABLE AS $$
    SELECT lower(btrim(regexp_replace(
        translate(normalize(p_texte, NFC), '’‘ʼ', ''''''''), '\s+', ' ', 'g')))
$$;

CREATE TABLE IF NOT EXISTS afrolang.mot_lexique (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    auteur_id      UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    signification  VARCHAR(200) NOT NULL,
    langue         VARCHAR(100) NOT NULL,
    mot            VARCHAR(100) NOT NULL,
    prononciation  VARCHAR(100),
    exemple        VARCHAR(300),
    etat           VARCHAR(12)  NOT NULL DEFAULT 'en_attente',
    motif_refus    TEXT,
    decide_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at      TIMESTAMPTZ,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    signification_norm TEXT GENERATED ALWAYS AS (afrolang.normaliser_terme(signification)) STORED,
    langue_norm        TEXT GENERATED ALWAYS AS (afrolang.normaliser_terme(langue)) STORED,
    mot_norm           TEXT GENERATED ALWAYS AS (afrolang.normaliser_terme(mot)) STORED,
    -- `retire` : repris par son auteur avant décision. La ligne reste, pour que
    -- proposer puis retirer ne contourne pas la limite quotidienne.
    CONSTRAINT ck_mot_lexique_etat  CHECK (etat IN ('en_attente', 'valide', 'refuse', 'retire')),
    CONSTRAINT ck_mot_lexique_motif CHECK (etat <> 'refuse' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_mot_lexique_texte CHECK (btrim(signification) <> '' AND btrim(langue) <> '' AND btrim(mot) <> '')
);

-- Le même mot, au même sens, dans la même langue : une fois. Un refus ou un
-- retrait libère la place pour une nouvelle proposition.
CREATE UNIQUE INDEX IF NOT EXISTS uq_mot_lexique
    ON afrolang.mot_lexique (langue_norm, mot_norm, signification_norm)
    WHERE etat IN ('en_attente', 'valide');
CREATE INDEX IF NOT EXISTS idx_mot_lexique_public
    ON afrolang.mot_lexique (signification_norm) WHERE etat = 'valide';
CREATE INDEX IF NOT EXISTS idx_mot_lexique_file
    ON afrolang.mot_lexique (created_at) WHERE etat = 'en_attente';
CREATE INDEX IF NOT EXISTS idx_mot_lexique_auteur
    ON afrolang.mot_lexique (auteur_id, created_at DESC);

DROP TRIGGER IF EXISTS trg_mot_lexique_updated_at ON afrolang.mot_lexique;
CREATE TRIGGER trg_mot_lexique_updated_at BEFORE UPDATE ON afrolang.mot_lexique
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();

COMMIT;
