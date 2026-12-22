-- ════════════════════════════════════════════════════════════════════════════
-- AFRICANS-WORLD — Schema : social — Africanité v2 : défis, vidéo de 30 s,
-- réactions, réponse privée, purge, duels (fil v2, étape 4 ; note partie 9)
-- ════════════════════════════════════════════════════════════════════════════
-- Dépend de : 36 (social.africanite), 29 (social.message), 82 et 83 (reaction).
-- Additive et rejouable : rien n'est supprimé.
--
-- Les nouveaux fichiers d'Africanité vivent sous COFFRE_DIR/africanite/ (que
-- Nginx ne sert pas) et ne se lisent que par une adresse signée, pour un ami
-- seulement. Les anciens (`media_url` sous /uploads/africanites/) restent servis
-- comme avant, jusqu'à leur purge.

ALTER TABLE social.africanite ADD COLUMN IF NOT EXISTS defi       VARCHAR(10);
ALTER TABLE social.africanite ADD COLUMN IF NOT EXISTS fichier    TEXT;
ALTER TABLE social.africanite ADD COLUMN IF NOT EXISTS vignette   TEXT;
ALTER TABLE social.africanite ADD COLUMN IF NOT EXISTS duree_s    SMALLINT;
ALTER TABLE social.africanite ADD COLUMN IF NOT EXISTS traitement VARCHAR(12) NOT NULL DEFAULT 'prete';
ALTER TABLE social.africanite ADD COLUMN IF NOT EXISTS duel_id    UUID;

ALTER TABLE social.africanite DROP CONSTRAINT IF EXISTS ck_africanite_defi;
ALTER TABLE social.africanite ADD CONSTRAINT ck_africanite_defi
    CHECK (defi IS NULL OR defi IN ('mode', 'nappy', 'village', 'ancetre'));

ALTER TABLE social.africanite DROP CONSTRAINT IF EXISTS ck_africanite_traitement;
ALTER TABLE social.africanite ADD CONSTRAINT ck_africanite_traitement
    CHECK (traitement IN ('prete', 'conversion'));

ALTER TABLE social.africanite DROP CONSTRAINT IF EXISTS ck_africanite_duree;
ALTER TABLE social.africanite ADD CONSTRAINT ck_africanite_duree
    CHECK (duree_s IS NULL OR duree_s BETWEEN 0 AND 30);

-- Un média vit soit à l'ancienne adresse publique, soit dans le coffre.
ALTER TABLE social.africanite DROP CONSTRAINT IF EXISTS ck_africanite_contenu;
ALTER TABLE social.africanite ADD CONSTRAINT ck_africanite_contenu CHECK (
    (forme IN ('image', 'video') AND (media_url IS NOT NULL OR fichier IS NOT NULL) AND texte IS NULL)
 OR (forme = 'texte' AND media_url IS NULL AND fichier IS NULL AND texte IS NOT NULL AND btrim(texte) <> '')
);

-- Les fichiers du coffre à purger (échus, retirés) : sert la tournée de purge.
CREATE INDEX IF NOT EXISTS idx_africanite_a_purger_coffre
    ON social.africanite (expire_at)
    WHERE media_detruit_at IS NULL AND fichier IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_africanite_defi_jour
    ON social.africanite (defi, created_at)
    WHERE defi IS NOT NULL AND deleted_at IS NULL;

-- ── Duels de défi ───────────────────────────────────────────────────────────
-- Un contre un, sur un des quatre défis. `adversaire_id` vide = ouvert à tous
-- les amis du lanceur : le premier qui accepte joue. `quand` vide = « dès qu'il
-- accepte ». `propose_par` = celui qui a fait la dernière proposition de date :
-- c'est l'autre qui doit répondre. Fixé, le duel dure 24 h à partir de
-- `debut_at` ; chacun y poste une photo, les amis communs votent.
CREATE TABLE IF NOT EXISTS social.duel_defi (
    id            UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    defi          VARCHAR(10) NOT NULL,
    lanceur_id    UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    adversaire_id UUID REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    quand         TIMESTAMPTZ,
    propose_par   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    mot           VARCHAR(120),
    etat          VARCHAR(10) NOT NULL DEFAULT 'attente',
    debut_at      TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_duel_defi CHECK (defi IN ('mode', 'nappy', 'village', 'ancetre')),
    CONSTRAINT ck_duel_etat CHECK (etat IN ('attente', 'fixe', 'refuse', 'annule')),
    CONSTRAINT ck_duel_soi CHECK (adversaire_id IS NULL OR adversaire_id <> lanceur_id),
    CONSTRAINT ck_duel_fixe CHECK (etat <> 'fixe' OR (adversaire_id IS NOT NULL AND debut_at IS NOT NULL))
);

CREATE INDEX IF NOT EXISTS idx_duel_defi_lanceur ON social.duel_defi (lanceur_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_duel_defi_adversaire ON social.duel_defi (adversaire_id, created_at DESC);

-- Une voix par membre et par duel, pour l'un des deux joueurs.
CREATE TABLE IF NOT EXISTS social.duel_vote (
    duel_id    UUID NOT NULL REFERENCES social.duel_defi(id) ON DELETE CASCADE,
    votant_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pour_id    UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (duel_id, votant_id)
);

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_africanite_duel') THEN
        ALTER TABLE social.africanite ADD CONSTRAINT fk_africanite_duel
            FOREIGN KEY (duel_id) REFERENCES social.duel_defi(id) ON DELETE SET NULL;
    END IF;
END $$;

-- Une photo par joueur et par duel.
CREATE UNIQUE INDEX IF NOT EXISTS uq_africanite_duel_auteur
    ON social.africanite (duel_id, auteur_id)
    WHERE duel_id IS NOT NULL AND deleted_at IS NULL;

-- ── Réponse privée : le message garde la référence du statut ───────────────
ALTER TABLE social.message ADD COLUMN IF NOT EXISTS africanite_id UUID;
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_message_africanite') THEN
        ALTER TABLE social.message ADD CONSTRAINT fk_message_africanite
            FOREIGN KEY (africanite_id) REFERENCES social.africanite(id) ON DELETE SET NULL;
    END IF;
END $$;

-- ── Réactions aux statuts : la table commune des douze animaux ─────────────
ALTER TABLE social.reaction DROP CONSTRAINT IF EXISTS ck_reaction_type_objet;
ALTER TABLE social.reaction ADD CONSTRAINT ck_reaction_type_objet CHECK (type_objet IN (
    'codimoi', 'factcheck', 'ideaforces', 'goodhabits',
    'fiche_pays', 'site_touristique', 'recette_culinaire', 'personnalite_connue', 'secteur_developpement',
    'profil', 'video',
    'chaine_tv', 'station_radio', 'emission_tele', 'emission_radio', 'episode_tele', 'episode_radio',
    'salle_afrolang', 'mot_lexique', 'avis_recherche', 'annonce', 'programme_sabbatique',
    'evenement', 'decouverte', 'publication', 'africanite'
));
