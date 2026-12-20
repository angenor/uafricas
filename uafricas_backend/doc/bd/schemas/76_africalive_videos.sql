-- ============================================================================
-- 76 : vidéos courtes d'Africalive
-- ============================================================================
--
-- Une à cinq minutes, sur un thème de la liste commune (migration 75). Une seule
-- vidéothèque : une vidéo déposée avec une initiative porte `africantive_id` et
-- paraît aussi sur Africalive. Fichier du téléphone OU lien YouTube, jamais les
-- deux. Rien ne paraît avant la décision de l'équipe.
--
--  traitement  en_cours : le fichier envoyé attend sa conversion en 720p
--              pret     : lisible (un lien YouTube l'est d'emblée)
--  source      fichier d'origine, effacé dès la conversion : il porte la
--              position du tournage, que la vidéo publiée n'a plus
--
-- Un refus, un retrait ou une suppression efface les fichiers ; la ligne reste,
-- pour le motif et la limite quotidienne.
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.video_africalive (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    auteur_id      UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    africantive_id UUID         REFERENCES innovation.africantive(id) ON DELETE SET NULL,
    titre          VARCHAR(350) NOT NULL,
    description    TEXT         NOT NULL,
    theme          VARCHAR(80)  NOT NULL,
    theme_autre    VARCHAR(200),
    pays_id        UUID         REFERENCES shared.pays(id) ON DELETE SET NULL,
    ville          VARCHAR(200),
    youtube_id     VARCHAR(11),
    source         VARCHAR(100),
    fichier_url    VARCHAR(500),
    vignette_url   VARCHAR(500),
    duree_ms       INTEGER,
    traitement     VARCHAR(10)  NOT NULL,
    etat           VARCHAR(12)  NOT NULL DEFAULT 'en_attente',
    motif_refus    TEXT,
    decide_par     UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at      TIMESTAMPTZ,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at     TIMESTAMPTZ,
    CONSTRAINT ck_video_africalive_etat       CHECK (etat IN ('en_attente', 'publie', 'refuse')),
    CONSTRAINT ck_video_africalive_traitement CHECK (traitement IN ('en_cours', 'pret')),
    CONSTRAINT ck_video_africalive_motif      CHECK (etat <> 'refuse' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_video_africalive_media      CHECK (youtube_id IS NULL OR (source IS NULL AND fichier_url IS NULL)),
    CONSTRAINT ck_video_africalive_publiee    CHECK (
        etat <> 'publie' OR deleted_at IS NOT NULL
        OR (traitement = 'pret' AND (youtube_id IS NOT NULL OR fichier_url IS NOT NULL)))
);

CREATE INDEX IF NOT EXISTS idx_video_africalive_public
    ON media_content.video_africalive (decide_at DESC) WHERE etat = 'publie' AND deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_video_africalive_file
    ON media_content.video_africalive (created_at) WHERE etat = 'en_attente' AND deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_video_africalive_auteur
    ON media_content.video_africalive (auteur_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_video_africalive_africantive
    ON media_content.video_africalive (africantive_id) WHERE africantive_id IS NOT NULL;

DROP TRIGGER IF EXISTS trg_video_africalive_updated_at ON media_content.video_africalive;
CREATE TRIGGER trg_video_africalive_updated_at BEFORE UPDATE ON media_content.video_africalive
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();

COMMIT;
