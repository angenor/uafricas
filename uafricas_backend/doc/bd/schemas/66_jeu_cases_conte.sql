-- ============================================================================
--  Contes du terroir : cases illustrées (lecture en format webtoon)
-- ============================================================================
--
--  Additive et rejouable. Un conte se lisait comme une scène en parallaxe et
--  un texte qui défile dessous ; il se lit désormais aussi comme une bande
--  verticale : chaque fragment de narration peut porter une ou plusieurs
--  cases, illustrées, posées au-dessus de son texte.
--
--  Une case est rattachée à la SCÈNE et au NUMÉRO du fragment, pas à la ligne
--  du fragment : l'éditeur du back-office efface et recrée les fragments à
--  chaque enregistrement, une clé étrangère les emporterait.
--
--  Les cases ne sont jamais servies seules : le service les joint aux
--  fragments qu'il sert. Une case d'un fragment `apres_pari` ne part donc
--  qu'après le choix, comme son texte.
--
--  Les cases ne portent aucun texte (ni bulle ni onomatopée) : tout ce qui
--  se lit reste dans les fragments, couverts par la relecture culturelle et
--  traduisibles. Elles n'entrent pas dans l'empreinte : changer une image ne
--  dépublie pas un conte relu.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS jeu.case_conte (
    id                 UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    scene_id           UUID         NOT NULL REFERENCES jeu.scene_conte(id) ON DELETE CASCADE,
    fragment_ordre     SMALLINT     NOT NULL,
    ordre              SMALLINT     NOT NULL DEFAULT 1,
    image_url          VARCHAR(500) NOT NULL,
    largeur            INT          NOT NULL,
    hauteur            INT          NOT NULL,
    texte_alternatif   TEXT         NOT NULL,
    credit_auteur      VARCHAR(250),
    licence            VARCHAR(16),
    credit_source_url  VARCHAR(500),
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_case_conte          UNIQUE (scene_id, fragment_ordre, ordre),
    CONSTRAINT ck_case_conte_ordres   CHECK (fragment_ordre >= 1 AND ordre >= 1),
    CONSTRAINT ck_case_conte_taille   CHECK (largeur > 0 AND hauteur > 0),
    CONSTRAINT ck_case_conte_alt      CHECK (btrim(texte_alternatif) <> ''),
    CONSTRAINT ck_case_conte_licence  CHECK (licence IS NULL OR licence IN ('domaine_public', 'cc0', 'cc_by', 'cc_by_sa', 'cession'))
);

CREATE INDEX IF NOT EXISTS idx_case_conte_scene ON jeu.case_conte (scene_id, fragment_ordre, ordre);

COMMENT ON TABLE jeu.case_conte IS
    'Case illustrée d''un conte (format webtoon), servie avec le fragment de même numéro.';

COMMIT;
