-- ============================================================================
-- 111 : proposer un modérateur pour une salle publique d'AfroLang
-- ============================================================================
--
-- Un membre se propose, ou propose un autre membre, pour modérer une salle.
-- Une ligne = UNE personne pour UNE salle, décidée seule. Accepter désigne la
-- personne dans `afrolang.salle_moderateur`, qui reste la seule source des
-- modérateurs attitrés (`handlers/admin/suggestions_moderateur.rs`).
--
-- Proposée par un autre, la personne donne d'abord son accord (`accord`) :
-- l'équipe ne voit la proposition qu'ensuite.
--
--   accord ──oui──► en_attente ──► acceptee | refusee
--      └──non──► declinee            (retiree : reprise avant la décision)
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS afrolang.suggestion_moderateur (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    salle_id       UUID         NOT NULL REFERENCES afrolang.salle(id) ON DELETE CASCADE,
    candidat_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    -- Égal à `candidat_id` quand la personne se propose elle-même.
    propose_par    UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    motivation     VARCHAR(600) NOT NULL,
    -- Dite par la personne elle-même, jamais par celle qui la propose.
    disponibilite  VARCHAR(200),
    etat           VARCHAR(12)  NOT NULL DEFAULT 'en_attente',
    motif_refus    TEXT,
    decide_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at      TIMESTAMPTZ,
    -- Entrée dans la file de l'équipe : le dépôt, ou l'accord de la personne.
    soumise_at     TIMESTAMPTZ,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_suggestion_mod_etat CHECK (etat IN
        ('accord', 'en_attente', 'acceptee', 'refusee', 'declinee', 'retiree')),
    CONSTRAINT ck_suggestion_mod_accord CHECK
        (etat NOT IN ('accord', 'declinee') OR propose_par IS DISTINCT FROM candidat_id),
    CONSTRAINT ck_suggestion_mod_soumise CHECK
        (etat NOT IN ('en_attente', 'refusee') OR soumise_at IS NOT NULL),
    CONSTRAINT ck_suggestion_mod_motif CHECK
        (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_suggestion_mod_texte CHECK (btrim(motivation) <> '')
);

-- Une seule proposition ouverte par personne et par salle.
CREATE UNIQUE INDEX IF NOT EXISTS uq_suggestion_mod_ouverte
    ON afrolang.suggestion_moderateur (salle_id, candidat_id)
    WHERE etat IN ('accord', 'en_attente');
CREATE INDEX IF NOT EXISTS idx_suggestion_mod_file
    ON afrolang.suggestion_moderateur (soumise_at) WHERE etat = 'en_attente';
CREATE INDEX IF NOT EXISTS idx_suggestion_mod_candidat
    ON afrolang.suggestion_moderateur (candidat_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_suggestion_mod_auteur
    ON afrolang.suggestion_moderateur (propose_par, created_at DESC);

DROP TRIGGER IF EXISTS trg_suggestion_mod_updated_at ON afrolang.suggestion_moderateur;
CREATE TRIGGER trg_suggestion_mod_updated_at BEFORE UPDATE ON afrolang.suggestion_moderateur
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();

COMMIT;
