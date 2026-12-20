-- ============================================================================
-- 69 : niveau d'identification des membres (point de couleur près du nom)
-- ============================================================================
--
--  1 (gris)   e-mail et mot de passe
--  2 (orange) numéro de téléphone renseigné (déclaré, non vérifié)
--  3 (vert)   pièce d'identité contrôlée par l'équipe
--
-- La pièce est une donnée sensible : chiffrée (`services/coffre.rs`), lisible
-- par la seule permission `identite.verifier`, effacée dès la décision. Ne
-- restent que le type de pièce, la décision, sa date et son auteur. Effacer la
-- ligne du fichier détruit sa clé : le contenu devient illisible même si une
-- copie du fichier subsiste dans une sauvegarde.
--
-- `iam.utilisateur.documents_verifie`, prévue dès 04 et jamais écrite jusqu'ici,
-- porte le résultat ; les annonces d'AfroZMarket la lisaient déjà.
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS iam.piece_identite (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    type_piece      VARCHAR(20)  NOT NULL,
    etat            VARCHAR(12)  NOT NULL DEFAULT 'en_attente',
    motif_refus     TEXT,
    decide_par      UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at       TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_piece_type  CHECK (type_piece IN ('passeport', 'carte_identite')),
    -- `caduque` : validée, puis le nom ou la date de naissance a changé.
    CONSTRAINT ck_piece_etat  CHECK (etat IN ('en_attente', 'validee', 'refusee', 'caduque')),
    CONSTRAINT ck_piece_motif CHECK (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> '')
);
-- Une seule pièce à contrôler par membre, une seule validation en cours.
CREATE UNIQUE INDEX IF NOT EXISTS uq_piece_en_cours
    ON iam.piece_identite (utilisateur_id) WHERE etat IN ('en_attente', 'validee');
CREATE INDEX IF NOT EXISTS idx_piece_file
    ON iam.piece_identite (created_at) WHERE etat = 'en_attente';

CREATE TABLE IF NOT EXISTS iam.piece_identite_fichier (
    id            UUID         PRIMARY KEY,
    piece_id      UUID         NOT NULL REFERENCES iam.piece_identite(id) ON DELETE CASCADE,
    face          VARCHAR(5)   NOT NULL,
    type_mime     VARCHAR(40)  NOT NULL,
    cle_chiffree  BYTEA        NOT NULL,
    empreinte     VARCHAR(64)  NOT NULL,
    CONSTRAINT ck_piece_face CHECK (face IN ('recto', 'verso')),
    CONSTRAINT uq_piece_face UNIQUE (piece_id, face)
);

-- ── Le niveau, une seule définition ────────────────────────────────────────
-- Un numéro a entre 8 et 15 chiffres (E.164) : « à venir » ne compte pas.
CREATE OR REPLACE FUNCTION iam.niveau_identification(p_telephone TEXT, p_documents_verifie BOOLEAN)
RETURNS SMALLINT LANGUAGE sql IMMUTABLE AS $$
    SELECT (CASE
        WHEN p_documents_verifie THEN 3
        WHEN length(regexp_replace(coalesce(p_telephone, ''), '\D', '', 'g')) BETWEEN 8 AND 15 THEN 2
        ELSE 1
    END)::SMALLINT
$$;

-- ── Changer d'identité retire la validation ────────────────────────────────
-- Sans quoi un compte validé prendrait un autre nom en gardant le point vert.
-- En base et non dans un handler : plusieurs chemins écrivent le nom.
CREATE OR REPLACE FUNCTION iam.trigger_identite_modifiee()
RETURNS TRIGGER LANGUAGE plpgsql AS $$
BEGIN
    NEW.documents_verifie := FALSE;
    UPDATE iam.piece_identite SET etat = 'caduque'
     WHERE utilisateur_id = NEW.id AND etat = 'validee';
    RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS trg_utilisateur_identite_modifiee ON iam.utilisateur;
CREATE TRIGGER trg_utilisateur_identite_modifiee
    BEFORE UPDATE OF nom, prenom, date_naissance ON iam.utilisateur
    FOR EACH ROW
    WHEN (OLD.documents_verifie AND (
           lower(btrim(OLD.nom))    IS DISTINCT FROM lower(btrim(NEW.nom))
        OR lower(btrim(OLD.prenom)) IS DISTINCT FROM lower(btrim(NEW.prenom))
        OR OLD.date_naissance       IS DISTINCT FROM NEW.date_naissance))
    EXECUTE FUNCTION iam.trigger_identite_modifiee();

-- ── Permission ─────────────────────────────────────────────────────────────
-- Administrateurs seulement : le rôle général « Modérateur » ne la reçoit pas.
INSERT INTO iam.permission (nom, slug, type_ressource, action, description) VALUES
    ('Contrôler les pièces d''identité', 'identite.verifier', 'identite', 'verifier',
     'Ouvrir les passeports et cartes d''identité déposés, les valider ou les refuser')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id FROM iam.role r, iam.permission p
 WHERE r.slug = 'admin' AND p.slug = 'identite.verifier'
ON CONFLICT DO NOTHING;

COMMIT;
