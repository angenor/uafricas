-- ════════════════════════════════════════════════════════════════════════════
-- 79 — AfroLang, étape 2 de la note du 18/12/2026 : se parler
--
-- Additive. Suppose 08b (salles, sessions), 78 (inventaire des langues).
--
--   • afrolang.rencontre : une rencontre à heure fixe (leçon, causerie, atelier,
--     groupe de pratique) menée par un membre, le guide. Elle se tient dans une
--     salle privée créée pour elle (`salle_privee.pour_rencontre`), donc dans la
--     visioconférence actuelle, dont le guide est le modérateur d'office.
--   • afrolang.reservation_rencontre : une place par personne ; la fonction
--     `afrolang.reserver_place` la prend sous verrou de la rencontre, si bien que
--     deux personnes qui touchent le bouton ensemble ne prennent pas la même
--     dernière place.
--   • afrolang.essai_code_rencontre : les essais de code, pour les limiter.
--   • afrolang.demande_parole et session.parole_a : le tour de parole en salle.
--
-- Heures en temps universel (TIMESTAMPTZ), affichées à l'heure de la personne.
-- Rien n'est supprimé.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- Une salle privée peut porter une rencontre : elle n'entre pas dans la règle
-- « une salle privée par personne et par salle publique », un guide pouvant
-- mener plusieurs rencontres dans la même langue.
ALTER TABLE afrolang.salle_privee
    ADD COLUMN IF NOT EXISTS pour_rencontre BOOLEAN NOT NULL DEFAULT FALSE;

DROP INDEX IF EXISTS afrolang.idx_afrolang_privee_unique_par_salle;
CREATE UNIQUE INDEX idx_afrolang_privee_unique_par_salle
    ON afrolang.salle_privee(salle_id, cree_par)
    WHERE archivee_at IS NULL AND deleted_at IS NULL AND NOT pour_rencontre;


CREATE TABLE IF NOT EXISTS afrolang.rencontre (
    id               UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    code             VARCHAR(12)  NOT NULL REFERENCES afrolang.langue(code),
    type             VARCHAR(12)  NOT NULL CHECK (type IN ('cours', 'causerie', 'atelier', 'pratique')),
    -- Pour qui, pour une leçon seulement.
    pour             VARCHAR(10)  CHECK (pour IN ('adultes', 'enfants', 'tous')),
    titre            VARCHAR(70)  NOT NULL CHECK (btrim(titre) <> ''),
    niveau           VARCHAR(40)  NOT NULL DEFAULT 'Tous niveaux',
    debut_at         TIMESTAMPTZ  NOT NULL,
    duree_minutes    INT          NOT NULL CHECK (duree_minutes BETWEEN 10 AND 180),
    -- Places, guide compris.
    places           INT          NOT NULL CHECK (places BETWEEN 2 AND 50),
    prive            BOOLEAN      NOT NULL DEFAULT FALSE,
    -- Code d'une rencontre privée : SHA-256 du secret du serveur et du code,
    -- jamais le code lui-même. Unique, pour retrouver la rencontre par son code.
    code_hash        CHAR(64),
    guide_id         UUID         NOT NULL,           -- [xref] iam.utilisateur
    salle_privee_id  UUID         NOT NULL REFERENCES afrolang.salle_privee(id) ON DELETE RESTRICT,
    annulee_at       TIMESTAMPTZ,
    created_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_rencontre_code CHECK (prive = (code_hash IS NOT NULL)),
    CONSTRAINT ck_rencontre_pour CHECK (pour IS NULL OR type = 'cours')
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_rencontre_code_hash
    ON afrolang.rencontre(code_hash) WHERE code_hash IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_rencontre_a_venir
    ON afrolang.rencontre(debut_at) WHERE annulee_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_rencontre_guide ON afrolang.rencontre(guide_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_rencontre_salle_privee ON afrolang.rencontre(salle_privee_id);


CREATE TABLE IF NOT EXISTS afrolang.reservation_rencontre (
    rencontre_id    UUID        NOT NULL REFERENCES afrolang.rencontre(id) ON DELETE CASCADE,
    utilisateur_id  UUID        NOT NULL,             -- [xref] iam.utilisateur
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (rencontre_id, utilisateur_id)
);
CREATE INDEX IF NOT EXISTS idx_reservation_utilisateur
    ON afrolang.reservation_rencontre(utilisateur_id);


CREATE TABLE IF NOT EXISTS afrolang.essai_code_rencontre (
    id              BIGSERIAL   PRIMARY KEY,
    utilisateur_id  UUID        NOT NULL,
    tente_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    succes          BOOLEAN     NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_essai_code_rencontre
    ON afrolang.essai_code_rencontre(utilisateur_id, tente_at DESC);


-- Prendre une place. Rend :
--   'ok'        place prise
--   'deja'      la personne avait déjà sa place (rien ne change)
--   'guide'     le guide a toujours sa place
--   'complet'   plus de place libre
--   'terminee'  rencontre annulée ou finie
--   'introuvable'
-- Le verrou de la ligne `rencontre` sérialise les réservations d'une même
-- rencontre : deux appels simultanés comptent l'un après l'autre.
CREATE OR REPLACE FUNCTION afrolang.reserver_place(p_rencontre UUID, p_utilisateur UUID)
RETURNS TEXT
LANGUAGE plpgsql AS $$
DECLARE
    r       afrolang.rencontre%ROWTYPE;
    pris    INT;
BEGIN
    SELECT * INTO r FROM afrolang.rencontre WHERE id = p_rencontre FOR UPDATE;
    IF NOT FOUND THEN
        RETURN 'introuvable';
    END IF;
    IF r.annulee_at IS NOT NULL OR r.debut_at + make_interval(mins => r.duree_minutes) <= NOW() THEN
        RETURN 'terminee';
    END IF;
    IF r.guide_id = p_utilisateur THEN
        RETURN 'guide';
    END IF;
    IF EXISTS (SELECT 1 FROM afrolang.reservation_rencontre
                WHERE rencontre_id = p_rencontre AND utilisateur_id = p_utilisateur) THEN
        RETURN 'deja';
    END IF;
    SELECT COUNT(*) INTO pris FROM afrolang.reservation_rencontre WHERE rencontre_id = p_rencontre;
    -- Le guide occupe une place.
    IF pris + 1 >= r.places THEN
        RETURN 'complet';
    END IF;
    INSERT INTO afrolang.reservation_rencontre (rencontre_id, utilisateur_id)
    VALUES (p_rencontre, p_utilisateur);
    RETURN 'ok';
END;
$$;


-- Tour de parole : une demande par personne et par séance ; `parole_a` dit qui
-- a la parole. La modération la donne, la refuse ou la reprend.
CREATE TABLE IF NOT EXISTS afrolang.demande_parole (
    session_id      UUID        NOT NULL REFERENCES afrolang.session(id) ON DELETE CASCADE,
    utilisateur_id  UUID        NOT NULL,
    demandee_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (session_id, utilisateur_id)
);

ALTER TABLE afrolang.session
    ADD COLUMN IF NOT EXISTS parole_a UUID,
    ADD COLUMN IF NOT EXISTS parole_depuis TIMESTAMPTZ;

COMMIT;
