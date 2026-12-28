-- 103 : Codimoi, la bibliothèque mémorielle (maquette v110 de l'équipe design).
--
-- Additive et rejouable. `culture.codimoi` reste la table des publications : un
-- souvenir est une ligne de cette table, et tout ce qui la lit déjà (fil, jeu,
-- aujourd'hui, recherche) garde sa condition `etat = 'publie'`.
--
--   contenu      = le titre (ou le proverbe lui-même)
--   explication  = le texte (ou le sens du proverbe)
--
-- Règle tenue ICI et pas seulement dans le code : une ligne « publie » est
-- visible de tous. Un souvenir réservé est en état « prive », un souvenir public
-- qui attend l'équipe est en « relecture ». Aucun lecteur existant ne peut donc
-- montrer par oubli un souvenir privé.

-- La valeur n'est pas employée dans ce fichier : PostgreSQL l'interdit dans la
-- transaction qui l'ajoute.
ALTER TYPE culture.type_codimoi ADD VALUE IF NOT EXISTS 'souvenir';

ALTER TABLE culture.codimoi
    ADD COLUMN IF NOT EXISTS acces             VARCHAR(12) NOT NULL DEFAULT 'public',
    ADD COLUMN IF NOT EXISTS format            VARCHAR(12) NOT NULL DEFAULT 'parole',
    ADD COLUMN IF NOT EXISTS rubrique          VARCHAR(30),
    ADD COLUMN IF NOT EXISTS sujet             VARCHAR(160),
    ADD COLUMN IF NOT EXISTS lieu              VARCHAR(80),
    ADD COLUMN IF NOT EXISTS pays_iso          CHAR(2)[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS rive_iso          CHAR(2),
    ADD COLUMN IF NOT EXISTS epoque            VARCHAR(40),
    ADD COLUMN IF NOT EXISTS langue            VARCHAR(8),
    ADD COLUMN IF NOT EXISTS motif             VARCHAR(12),
    ADD COLUMN IF NOT EXISTS provenance        VARCHAR(10),
    ADD COLUMN IF NOT EXISTS detenteur         VARCHAR(160),
    ADD COLUMN IF NOT EXISTS rendre            BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS rendu_le          TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS sobre             BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS mystere           BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS verifie_le        TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS source_libelle    VARCHAR(200),
    ADD COLUMN IF NOT EXISTS source_url        VARCHAR(500),
    ADD COLUMN IF NOT EXISTS lien_externe      VARCHAR(500),
    ADD COLUMN IF NOT EXISTS lien_reseau       VARCHAR(12),
    ADD COLUMN IF NOT EXISTS voix              VARCHAR(60),
    ADD COLUMN IF NOT EXISTS voix_duree_s      SMALLINT,
    ADD COLUMN IF NOT EXISTS donnees           JSONB NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS cle_idempotence   UUID,
    ADD COLUMN IF NOT EXISTS veillee_expire_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS motif_refus       VARCHAR(300),
    ADD COLUMN IF NOT EXISTS decide_par        UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS decide_le         TIMESTAMPTZ;

COMMENT ON COLUMN culture.codimoi.pays_iso IS 'Pays nommés dans le lieu (ISO 3166-1 alpha 2). `pays_id` ne connaît pas les Caraïbes ni les Amériques.';
COMMENT ON COLUMN culture.codimoi.donnees IS 'Selon le format : {avant, apres}, {choix, bon, explication}, {jour_le, heure}, {lien}…';

ALTER TABLE culture.codimoi DROP CONSTRAINT IF EXISTS codimoi_etat_check;
ALTER TABLE culture.codimoi ADD CONSTRAINT codimoi_etat_check
    CHECK (etat IN ('publie', 'brouillon', 'suspendu', 'supprime', 'prive', 'relecture', 'refuse'));
ALTER TABLE culture.codimoi DROP CONSTRAINT IF EXISTS ck_codimoi_acces;
ALTER TABLE culture.codimoi ADD CONSTRAINT ck_codimoi_acces
    CHECK (acces IN ('moi', 'famille', 'communaute', 'public'));
ALTER TABLE culture.codimoi DROP CONSTRAINT IF EXISTS ck_codimoi_publie_est_public;
ALTER TABLE culture.codimoi ADD CONSTRAINT ck_codimoi_publie_est_public
    CHECK ((etat <> 'publie' OR acces = 'public') AND (etat <> 'prive' OR acces <> 'public'));
ALTER TABLE culture.codimoi DROP CONSTRAINT IF EXISTS ck_codimoi_format;
ALTER TABLE culture.codimoi ADD CONSTRAINT ck_codimoi_format
    CHECK (format IN ('parole', 'photos', 'mystere', 'temps', 'son', 'vote', 'alliance', 'recueil', 'rendezvous', 'conte'));
ALTER TABLE culture.codimoi DROP CONSTRAINT IF EXISTS ck_codimoi_provenance;
ALTER TABLE culture.codimoi ADD CONSTRAINT ck_codimoi_provenance
    CHECK (provenance IS NULL OR provenance IN ('moi', 'famille', 'archive', 'heritage'));
ALTER TABLE culture.codimoi DROP CONSTRAINT IF EXISTS ck_codimoi_lien;
ALTER TABLE culture.codimoi ADD CONSTRAINT ck_codimoi_lien
    CHECK (lien_externe IS NULL OR (lien_externe LIKE 'https://%' AND lien_reseau IN ('whatsapp', 'tiktok', 'instagram')));

-- Même envoi rejoué (réseau coupé) = même souvenir.
CREATE UNIQUE INDEX IF NOT EXISTS uq_codimoi_idempotence ON culture.codimoi (cree_par, cle_idempotence) WHERE cle_idempotence IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_codimoi_recents ON culture.codimoi (created_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_codimoi_pays_iso ON culture.codimoi USING GIN (pays_iso);
CREATE INDEX IF NOT EXISTS idx_codimoi_veillee ON culture.codimoi (veillee_expire_at) WHERE veillee_expire_at IS NOT NULL;

-- ── Photos ──────────────────────────────────────────────────────────────────
-- Fichiers sous COFFRE_DIR/codimoi, jamais sous /uploads : la route vérifie à
-- chaque demande que le lecteur peut voir le souvenir.
CREATE TABLE IF NOT EXISTS culture.codimoi_media (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    rang        SMALLINT NOT NULL CHECK (rang BETWEEN 0 AND 9),
    fichier     VARCHAR(60) NOT NULL UNIQUE,
    largeur     INTEGER NOT NULL,
    hauteur     INTEGER NOT NULL,
    legende     VARCHAR(60),
    credit      VARCHAR(200),
    UNIQUE (codimoi_id, rang)
);

-- ── Réactions de mémoire ────────────────────────────────────────────────────
-- Les émotions vont dans `social.reaction` (une par membre). Ces quatre-là se
-- cumulent : un membre peut avoir appris ET reconnaître. « partage » compte une
-- personne une seule fois, quels que soient ses canaux.
CREATE TABLE IF NOT EXISTS culture.codimoi_apport (
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    cle         VARCHAR(10) NOT NULL CHECK (cle IN ('partage', 'appris', 'cheznous', 'reconnais')),
    canaux      TEXT[] NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (codimoi_id, membre_id, cle)
);
CREATE INDEX IF NOT EXISTS idx_codimoi_apport_membre ON culture.codimoi_apport (membre_id);

CREATE TABLE IF NOT EXISTS culture.codimoi_garde (
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, codimoi_id)
);

-- « Je me reconnais » : l'auteur est prévenu, le nom n'est montré qu'à lui.
CREATE TABLE IF NOT EXISTS culture.codimoi_reconnu (
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (codimoi_id, membre_id)
);

CREATE TABLE IF NOT EXISTS culture.codimoi_presence (
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (codimoi_id, membre_id)
);

CREATE TABLE IF NOT EXISTS culture.codimoi_vote (
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    choix       SMALLINT NOT NULL CHECK (choix BETWEEN 0 AND 5),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (codimoi_id, membre_id)
);

-- ── Ce que les membres écrivent sous un souvenir ────────────────────────────
CREATE TABLE IF NOT EXISTS culture.codimoi_repere (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    x           SMALLINT NOT NULL CHECK (x BETWEEN 0 AND 100),
    y           SMALLINT NOT NULL CHECK (y BETWEEN 0 AND 100),
    texte       VARCHAR(60) NOT NULL CHECK (btrim(texte) <> ''),
    masque      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_codimoi_repere ON culture.codimoi_repere (codimoi_id);

CREATE TABLE IF NOT EXISTS culture.codimoi_regard (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte       VARCHAR(400) NOT NULL CHECK (btrim(texte) <> ''),
    masque      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_codimoi_regard ON culture.codimoi_regard (codimoi_id);

ALTER TABLE culture.codimoi_commentaire
    ADD COLUMN IF NOT EXISTS apport VARCHAR(10),
    ADD COLUMN IF NOT EXISTS masque BOOLEAN NOT NULL DEFAULT FALSE;
CREATE TABLE IF NOT EXISTS culture.codimoi_commentaire_aime (
    commentaire_id UUID NOT NULL REFERENCES culture.codimoi_commentaire(id) ON DELETE CASCADE,
    membre_id      UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (commentaire_id, membre_id)
);

CREATE TABLE IF NOT EXISTS culture.codimoi_correction (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte       VARCHAR(600) NOT NULL CHECK (btrim(texte) <> ''),
    source      VARCHAR(500) NOT NULL CHECK (btrim(source) <> ''),
    etat        VARCHAR(10) NOT NULL DEFAULT 'ouverte' CHECK (etat IN ('ouverte', 'acceptee', 'refusee')),
    reponse     VARCHAR(300),
    decide_par  UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_codimoi_correction_ouverte ON culture.codimoi_correction (created_at) WHERE etat = 'ouverte';

-- Un signalement masque la parole tout de suite ; l'équipe tranche. Celui d'une
-- photo (« Je suis sur cette photo ») suspend le souvenir pendant l'examen.
CREATE TABLE IF NOT EXISTS culture.codimoi_signalement (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    cible       VARCHAR(10) NOT NULL CHECK (cible IN ('souvenir', 'photo', 'parole', 'repere', 'regard', 'royaume')),
    cible_id    UUID NOT NULL,
    codimoi_id  UUID REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif       VARCHAR(300),
    etat        VARCHAR(10) NOT NULL DEFAULT 'ouvert' CHECK (etat IN ('ouvert', 'fonde', 'infonde')),
    decide_par  UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (cible, cible_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_codimoi_signalement_ouvert ON culture.codimoi_signalement (created_at) WHERE etat = 'ouvert';

-- ── Préférences, traductions, frise, défi ───────────────────────────────────
-- `gouts` : les points appris (rubriques, pays). Le membre les efface d'un geste.
CREATE TABLE IF NOT EXISTS culture.codimoi_preference (
    membre_id   UUID PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    traduire    BOOLEAN NOT NULL DEFAULT TRUE,
    theme       VARCHAR(10) NOT NULL DEFAULT 'jour',
    pays        TEXT[] NOT NULL DEFAULT '{}',
    rubriques   TEXT[] NOT NULL DEFAULT '{}',
    gouts       JSONB NOT NULL DEFAULT '{"r": {}, "p": {}}',
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS culture.codimoi_traduction (
    codimoi_id  UUID NOT NULL REFERENCES culture.codimoi(id) ON DELETE CASCADE,
    langue      VARCHAR(8) NOT NULL,
    titre       TEXT NOT NULL,
    texte       TEXT,
    origine     VARCHAR(12) NOT NULL DEFAULT 'automatique' CHECK (origine IN ('automatique', 'relue')),
    PRIMARY KEY (codimoi_id, langue)
);

CREATE TABLE IF NOT EXISTS culture.codimoi_royaume_avis (
    royaume     VARCHAR(30) NOT NULL,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    avis        VARCHAR(8) NOT NULL CHECK (avis IN ('jaime', 'pasaime')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (royaume, membre_id)
);
CREATE TABLE IF NOT EXISTS culture.codimoi_royaume_mot (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    royaume     VARCHAR(30) NOT NULL,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte       VARCHAR(400) NOT NULL CHECK (btrim(texte) <> ''),
    masque      BOOLEAN NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_codimoi_royaume_mot ON culture.codimoi_royaume_mot (royaume, created_at DESC);

-- « Où et quand ? » : la première partie du jour compte, le serveur la note.
CREATE TABLE IF NOT EXISTS culture.codimoi_defi (
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    jour        DATE NOT NULL,
    reponses    JSONB NOT NULL,
    score       SMALLINT NOT NULL CHECK (score BETWEEN 0 AND 1000),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, jour)
);

-- ── Reprise des anciens « j'aime » ──────────────────────────────────────────
-- Ceux donnés sur l'ancienne page depuis la migration 82. Une réaction déjà
-- posée avec les animaux reste celle du membre.
INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at)
SELECT 'codimoi', r.codimoi_id, r.utilisateur_id,
       CASE r.type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, r.created_at
  FROM culture.codimoi_reaction r
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

-- ── Classement des publications qui ne passent pas par la nouvelle page ─────
-- Le back-office, les seeds et le formulaire du fil ne connaissent que le type et
-- `pays_id` : la rubrique et le code du pays s'en déduisent.
CREATE OR REPLACE FUNCTION culture.classer_codimoi() RETURNS TRIGGER LANGUAGE plpgsql AS $f$
BEGIN
    IF NEW.rubrique IS NULL THEN
        NEW.rubrique := CASE NEW.type::text
            WHEN 'proverbe_adage' THEN 'proverbes'
            WHEN 'citation' THEN 'citations'
            WHEN 'ressource_historique' THEN 'archives'
            WHEN 'bonne_pratique' THEN 'aujourdhui'
            ELSE 'moments' END;
    END IF;
    IF NEW.cle_idempotence IS NULL AND NEW.pays_id IS NOT NULL
       AND (TG_OP = 'INSERT' OR NEW.pays_id IS DISTINCT FROM OLD.pays_id OR NEW.pays_iso = '{}') THEN
        NEW.pays_iso := COALESCE((SELECT ARRAY[UPPER(p.code_iso2)]::CHAR(2)[] FROM shared.pays p
                                   WHERE p.id = NEW.pays_id AND length(btrim(p.code_iso2)) = 2), '{}');
    END IF;
    RETURN NEW;
END $f$;
DROP TRIGGER IF EXISTS trg_codimoi_classer ON culture.codimoi;
CREATE TRIGGER trg_codimoi_classer BEFORE INSERT OR UPDATE ON culture.codimoi
    FOR EACH ROW EXECUTE FUNCTION culture.classer_codimoi();
-- Les lignes déjà là passent par le déclencheur.
UPDATE culture.codimoi SET rubrique = rubrique WHERE rubrique IS NULL;
CREATE INDEX IF NOT EXISTS idx_codimoi_rubrique ON culture.codimoi (rubrique) WHERE deleted_at IS NULL;

-- ── Permission ──────────────────────────────────────────────────────────────
INSERT INTO iam.permission (nom, slug, type_ressource, action, description) VALUES
    ('Relire et modérer Codimoi', 'codimoi.moderer', 'codimoi', 'moderer',
     'Relire les premiers souvenirs publics d''un membre, trancher les signalements et les corrections')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM iam.role r, iam.permission p
 WHERE r.slug IN ('admin', 'moderateur') AND p.slug = 'codimoi.moderer'
ON CONFLICT DO NOTHING;

-- ── Coffre familial : code du membre, accès par code, corbeille ─────────────
-- Un document « moi » n'est vu que de la personne qui l'a déposé.
ALTER TABLE coffre.document
    ADD COLUMN IF NOT EXISTS acces       VARCHAR(10) NOT NULL DEFAULT 'famille',
    ADD COLUMN IF NOT EXISTS rayon       VARCHAR(10),
    ADD COLUMN IF NOT EXISTS en_attente  BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS supprime_le TIMESTAMPTZ;
UPDATE coffre.document SET rayon = CASE WHEN type_mime = 'application/pdf' THEN 'papier' ELSE 'photo' END WHERE rayon IS NULL;
ALTER TABLE coffre.document DROP CONSTRAINT IF EXISTS ck_document_acces;
ALTER TABLE coffre.document ADD CONSTRAINT ck_document_acces CHECK (acces IN ('moi', 'famille'));
ALTER TABLE coffre.document DROP CONSTRAINT IF EXISTS ck_document_rayon;
ALTER TABLE coffre.document ADD CONSTRAINT ck_document_rayon CHECK (rayon IN ('photo', 'histoire', 'papier'));
CREATE INDEX IF NOT EXISTS idx_coffre_document_corbeille ON coffre.document (supprime_le) WHERE supprime_le IS NOT NULL;

ALTER TABLE coffre.journal DROP CONSTRAINT IF EXISTS journal_action_check;
ALTER TABLE coffre.journal ADD CONSTRAINT journal_action_check CHECK (action IN
    ('consultation', 'depot', 'modification', 'suppression', 'invitation', 'role', 'retrait', 'depart',
     'restauration', 'acces_cree', 'acces_coupe', 'acces_ouvert'));

-- Le code à 6 chiffres : empreinte bcrypt seulement, cinq essais puis un quart d'heure.
CREATE TABLE IF NOT EXISTS coffre.code_membre (
    utilisateur_id UUID PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    empreinte      VARCHAR(80) NOT NULL,
    version        UUID NOT NULL DEFAULT gen_random_uuid(),
    essais         SMALLINT NOT NULL DEFAULT 0,
    bloque_jusqua  TIMESTAMPTZ,
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
COMMENT ON COLUMN coffre.code_membre.version IS 'Change avec le code : les coffres ouverts avec l''ancien code se referment.';

-- Un accès donné à un proche, ou un document prêté (document_id).
CREATE TABLE IF NOT EXISTS coffre.acces_code (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    coffre_id      UUID NOT NULL REFERENCES coffre.coffre(id) ON DELETE CASCADE,
    document_id    UUID REFERENCES coffre.document(id) ON DELETE CASCADE,
    personne_id    UUID REFERENCES arbre_genealogique.personnes(id) ON DELETE CASCADE,
    nom            VARCHAR(40) NOT NULL CHECK (btrim(nom) <> ''),
    droit          VARCHAR(8) NOT NULL CHECK (droit IN ('voir', 'ajouter')),
    empreinte      CHAR(64) NOT NULL UNIQUE,
    expire_at      TIMESTAMPTZ,
    coupe_le       TIMESTAMPTZ,
    -- Le premier compte qui entre le code : personne d'autre ne peut plus s'en servir.
    utilisateur_id UUID REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    ouvert_le      TIMESTAMPTZ,
    cree_par       UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_coffre_acces ON coffre.acces_code (coffre_id);
CREATE INDEX IF NOT EXISTS idx_coffre_acces_invite ON coffre.acces_code (utilisateur_id) WHERE utilisateur_id IS NOT NULL;
CREATE TABLE IF NOT EXISTS coffre.essai_code (
    utilisateur_id UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_coffre_essai ON coffre.essai_code (utilisateur_id, created_at);
