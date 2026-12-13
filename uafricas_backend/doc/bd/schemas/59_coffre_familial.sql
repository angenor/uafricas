-- ============================================================================
-- 59 — Coffre-fort familial (demande d'Issa du 2026-12-03)
-- ============================================================================
-- Une famille numérise ses documents (livre de famille, actes, photos) SANS les
-- publier. Un coffre appartient à un membre, qui y invite des proches parmi ses
-- amis ; un document peut être rattaché à une personne de l'arbre généalogique.
--
-- Les fichiers ne sont jamais servis par Nginx : ils vivent hors de `uploads/`
-- (COFFRE_DIR), chiffrés en AES-256-GCM avec une clé propre à chaque document,
-- elle-même chiffrée par la clé du serveur (COFFRE_CLE, hors de la base). Une
-- copie de la base sans la clé, ou des fichiers sans la base, ne livre rien.
--
-- Additive et rejouable.
-- ============================================================================

CREATE SCHEMA IF NOT EXISTS coffre;

CREATE TABLE IF NOT EXISTS coffre.coffre (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    nom             VARCHAR(120) NOT NULL CHECK (btrim(nom) <> ''),
    description     TEXT,
    proprietaire_id UUID NOT NULL REFERENCES iam.utilisateur(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
COMMENT ON TABLE coffre.coffre IS 'Coffre-fort familial : documents privés, jamais publiés (migration 59).';

-- Le propriétaire figure aussi ici (rôle `proprietaire`) : une seule requête
-- dit qui peut lire un coffre.
CREATE TABLE IF NOT EXISTS coffre.membre (
    coffre_id      UUID NOT NULL REFERENCES coffre.coffre(id) ON DELETE CASCADE,
    utilisateur_id UUID NOT NULL REFERENCES iam.utilisateur(id),
    role           VARCHAR(20) NOT NULL CHECK (role IN ('proprietaire', 'contributeur', 'lecteur')),
    ajoute_par     UUID REFERENCES iam.utilisateur(id),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (coffre_id, utilisateur_id)
);
CREATE INDEX IF NOT EXISTS idx_coffre_membre_utilisateur ON coffre.membre (utilisateur_id);
-- Un seul propriétaire par coffre.
CREATE UNIQUE INDEX IF NOT EXISTS uq_coffre_un_proprietaire ON coffre.membre (coffre_id) WHERE role = 'proprietaire';

CREATE TABLE IF NOT EXISTS coffre.document (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    coffre_id       UUID NOT NULL REFERENCES coffre.coffre(id) ON DELETE CASCADE,
    titre           VARCHAR(200) NOT NULL CHECK (btrim(titre) <> ''),
    description     TEXT,
    annee           SMALLINT CHECK (annee BETWEEN 1000 AND 2100),
    nom_original    VARCHAR(255),
    -- Type reconnu par la signature du fichier, jamais celui annoncé par le navigateur.
    type_mime       VARCHAR(40) NOT NULL CHECK (type_mime IN ('application/pdf', 'image/jpeg', 'image/png', 'image/webp')),
    taille          BIGINT NOT NULL CHECK (taille > 0 AND taille <= 26214400),
    -- Clé du document chiffrée par la clé du serveur (nonce + texte chiffré + étiquette).
    cle_chiffree    BYTEA NOT NULL,
    -- Empreinte du fichier en clair : vérifiée à chaque lecture.
    empreinte       CHAR(64) NOT NULL,
    personne_id     UUID REFERENCES arbre_genealogique.personnes(id) ON DELETE SET NULL,
    depose_par      UUID NOT NULL REFERENCES iam.utilisateur(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_coffre_document_coffre ON coffre.document (coffre_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_coffre_document_personne ON coffre.document (personne_id) WHERE personne_id IS NOT NULL;

-- Qui a ouvert, déposé, retiré quoi : visible du propriétaire. Le titre est
-- recopié pour rester lisible après la suppression du document.
CREATE TABLE IF NOT EXISTS coffre.journal (
    id             BIGSERIAL PRIMARY KEY,
    coffre_id      UUID NOT NULL REFERENCES coffre.coffre(id) ON DELETE CASCADE,
    document_id    UUID REFERENCES coffre.document(id) ON DELETE SET NULL,
    utilisateur_id UUID NOT NULL REFERENCES iam.utilisateur(id),
    action         VARCHAR(20) NOT NULL CHECK (action IN ('consultation', 'depot', 'modification', 'suppression', 'invitation', 'role', 'retrait', 'depart')),
    detail         VARCHAR(255),
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_coffre_journal_coffre ON coffre.journal (coffre_id, created_at DESC);
