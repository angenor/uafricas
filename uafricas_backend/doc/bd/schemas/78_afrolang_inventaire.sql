-- ============================================================================
-- 78 : inventaire des langues d'AfroLang (maquette de l'équipe design, 18/12/2026)
-- ============================================================================
--
-- Étape 1 de la note « AfroLang : des langues que l'on entend » : une langue,
-- une page. Jusqu'ici, la seule liste de langues était `afrolang.salle.langue_cible`,
-- un libellé libre où peuples (« Blancs », « Bédouins »), lieux (« Zanzibar »),
-- groupes (« Dogon ») et doublons (« Hausa », « Haoussa ») se mêlaient aux langues.
--
--   langue              2 299 langues (Glottolog, CC BY 4.0 ; noms français CLDR),
--                       Afrique et diaspora des Amériques. Code = ISO 639-3, sinon
--                       glottocode : le même code que la page (`app/afrolang/inventaire.js`).
--   nom_langue          tous les noms qui mènent à une langue, anciens noms du site
--                       compris : « Hausa » reste trouvable après la fusion.
--   langue_pays         pays et territoires où la langue est parlée (ISO2, sans
--                       clé étrangère : la diaspora compte des territoires absents
--                       de `shared.pays`). Aucune carte ne trace de frontière.
--   correspondance_nom  la décision prise pour chacun des 312 noms du site.
--   salle.langue_inventaire / salle.inventaire_cas
--                       rattachement d'une salle existante à SA langue. Rien n'est
--                       supprimé : une salle « peuple » ou « lieu » garde son contenu,
--                       elle ne paraît simplement plus comme une langue.
--   espace_liste        langues suivies et perles du collier d'un membre.
--
-- Les lignes viennent du seed `seeds/028_afrolang_inventaire.sql` (GÉNÉRÉ), qui
-- applique aussi la correspondance aux salles (`rattacher_salles_inventaire`,
-- testée par `tests/afrolang_inventaire_test.sql`). Additive et rejouable.
-- À appliquer AVANT le déploiement, puis le seed 028.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS afrolang.langue (
    code               VARCHAR(12)  PRIMARY KEY,          -- ISO 639-3, sinon glottocode
    iso639_3           CHAR(3),
    glottocode         VARCHAR(12)  NOT NULL UNIQUE,
    nom                VARCHAR(160) NOT NULL,             -- nom français
    nom_international  VARCHAR(160) NOT NULL,
    famille            VARCHAR(80)  NOT NULL,
    zone               VARCHAR(10)  NOT NULL,
    latitude           NUMERIC(6,2),
    longitude          NUMERIC(6,2),
    -- 0 éteinte, 1 derniers locuteurs, 2 en recul, 3 fragile, 4 transmise ; NULL : à renseigner.
    transmission       SMALLINT,
    -- 0 liste de mots ou moins, 1 sons ou textes, 2 esquisse de grammaire, 3 grammaire.
    documentation      SMALLINT,
    langue_des_signes  BOOLEAN      NOT NULL DEFAULT FALSE,
    source_url         VARCHAR(300) NOT NULL,
    source_date        DATE         NOT NULL,
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_langue_zone          CHECK (zone IN ('afrique', 'diaspora')),
    CONSTRAINT ck_langue_transmission  CHECK (transmission BETWEEN 0 AND 4),
    CONSTRAINT ck_langue_documentation CHECK (documentation BETWEEN 0 AND 3),
    CONSTRAINT ck_langue_nom           CHECK (btrim(nom) <> '')
);

DROP TRIGGER IF EXISTS trg_langue_updated_at ON afrolang.langue;
CREATE TRIGGER trg_langue_updated_at BEFORE UPDATE ON afrolang.langue
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();

-- `normaliser_terme` (migration 70) : casse, espaces, apostrophes ; les accents
-- comptent (« Bété » et « Béti » sont deux groupes distincts).
CREATE TABLE IF NOT EXISTS afrolang.nom_langue (
    id        UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    code      VARCHAR(12)  NOT NULL REFERENCES afrolang.langue(code) ON DELETE CASCADE,
    nom       VARCHAR(160) NOT NULL,
    origine   VARCHAR(14)  NOT NULL,
    nom_norm  TEXT GENERATED ALWAYS AS (afrolang.normaliser_terme(nom)) STORED,
    CONSTRAINT ck_nom_langue_origine CHECK (origine IN ('francais', 'international', 'autre', 'ancien_site')),
    CONSTRAINT ck_nom_langue_nom     CHECK (btrim(nom) <> '')
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_nom_langue ON afrolang.nom_langue (code, nom_norm);
CREATE INDEX IF NOT EXISTS idx_nom_langue_norm ON afrolang.nom_langue (nom_norm);

CREATE TABLE IF NOT EXISTS afrolang.langue_pays (
    code       VARCHAR(12) NOT NULL REFERENCES afrolang.langue(code) ON DELETE CASCADE,
    pays_iso2  CHAR(2)     NOT NULL,
    source     VARCHAR(30) NOT NULL DEFAULT 'glottolog',
    PRIMARY KEY (code, pays_iso2),
    CONSTRAINT ck_langue_pays_iso2 CHECK (pays_iso2 ~ '^[A-Z]{2}$')
);
CREATE INDEX IF NOT EXISTS idx_langue_pays_pays ON afrolang.langue_pays (pays_iso2);

-- Les 312 noms du site au 18/12/2026 et leur décision (`correspondance-noms.csv`).
--   ok         la langue elle-même                 → salle rattachée
--   doublon    autre écriture d'une langue          → salle rattachée (un seul code),
--                                                     sinon traitée comme un groupe
--   variante   parler ou usage d'une langue         → salle rattachée à sa langue
--   groupe     groupe de langues (Dogon, Bamiléké)  → page famille, plus tard
--   plusieurs  plusieurs langues dans une salle     → à séparer
--   ambigu     plusieurs langues portent ce nom     → pays à préciser
--   peuple, lieu, famille                           → ce n'est pas une langue
CREATE TABLE IF NOT EXISTS afrolang.correspondance_nom (
    nom        VARCHAR(160)  PRIMARY KEY,
    nom_norm   TEXT GENERATED ALWAYS AS (afrolang.normaliser_terme(nom)) STORED,
    cas        VARCHAR(10)   NOT NULL,
    decision   TEXT          NOT NULL,
    codes      VARCHAR(12)[] NOT NULL DEFAULT '{}',
    remarque   TEXT,
    CONSTRAINT ck_correspondance_cas CHECK (cas IN
        ('ok', 'doublon', 'variante', 'groupe', 'plusieurs', 'ambigu', 'peuple', 'lieu', 'famille'))
);
CREATE INDEX IF NOT EXISTS idx_correspondance_norm ON afrolang.correspondance_nom (nom_norm);

ALTER TABLE afrolang.salle
    ADD COLUMN IF NOT EXISTS langue_inventaire VARCHAR(12) REFERENCES afrolang.langue(code) ON DELETE SET NULL,
    ADD COLUMN IF NOT EXISTS inventaire_cas    VARCHAR(10);
CREATE INDEX IF NOT EXISTS idx_salle_langue_inventaire
    ON afrolang.salle (langue_inventaire) WHERE deleted_at IS NULL;

-- Rattache à leur langue les salles qui ne le sont pas encore ; rend le nombre de
-- salles traitées. Rien n'est supprimé ni désactivé, et une salle déjà traitée
-- (à la main ou par un passage précédent) n'est pas touchée : rejouer ne change rien.
--   1. le libellé de langue de la salle, cherché dans la correspondance des 312 noms ;
--   2. sinon son titre ;
--   3. sinon (salle ouverte après le relevé du 18/12) tout nom de l'inventaire qui
--      ne désigne qu'UNE langue.
-- Seuls `ok`, `doublon` et `variante` à un seul code donnent une langue ; les
-- autres cas sont notés dans `inventaire_cas`, la salle restant ce qu'elle était.
-- Appelée par le seed 028 et par `tests/afrolang_inventaire_test.sql`.
CREATE OR REPLACE FUNCTION afrolang.rattacher_salles_inventaire()
RETURNS INTEGER LANGUAGE plpgsql AS $$
DECLARE
    v_total INTEGER := 0;
    v_n     INTEGER;
BEGIN
    UPDATE afrolang.salle s
       SET inventaire_cas = c.cas,
           langue_inventaire = CASE WHEN c.cas IN ('ok', 'doublon', 'variante') AND cardinality(c.codes) = 1
                                    THEN c.codes[1] END
      FROM afrolang.correspondance_nom c
     WHERE s.inventaire_cas IS NULL AND s.deleted_at IS NULL
       AND c.nom_norm = afrolang.normaliser_terme(s.langue_cible);
    GET DIAGNOSTICS v_n = ROW_COUNT;
    v_total := v_total + v_n;

    UPDATE afrolang.salle s
       SET inventaire_cas = c.cas,
           langue_inventaire = CASE WHEN c.cas IN ('ok', 'doublon', 'variante') AND cardinality(c.codes) = 1
                                    THEN c.codes[1] END
      FROM afrolang.correspondance_nom c
     WHERE s.inventaire_cas IS NULL AND s.deleted_at IS NULL
       AND c.nom_norm = afrolang.normaliser_terme(s.titre);
    GET DIAGNOSTICS v_n = ROW_COUNT;
    v_total := v_total + v_n;

    UPDATE afrolang.salle s
       SET inventaire_cas = 'ok', langue_inventaire = u.code
      FROM (SELECT nom_norm, MIN(code) AS code FROM afrolang.nom_langue
             GROUP BY nom_norm HAVING COUNT(DISTINCT code) = 1) u
     WHERE s.inventaire_cas IS NULL AND s.deleted_at IS NULL
       AND u.nom_norm IN (afrolang.normaliser_terme(s.langue_cible), afrolang.normaliser_terme(s.titre));
    GET DIAGNOSTICS v_n = ROW_COUNT;
    RETURN v_total + v_n;
END $$;

-- Ce qu'un membre garde de la page : langues suivies, perles de son collier.
-- Les autres listes de la maquette (réservations, aides, mentorats) attendent
-- l'étape 2 : une réservation doit tenir compte des places.
CREATE TABLE IF NOT EXISTS afrolang.espace_liste (
    utilisateur_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    liste           VARCHAR(12) NOT NULL,
    code            VARCHAR(12) NOT NULL REFERENCES afrolang.langue(code) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, liste, code),
    CONSTRAINT ck_espace_liste CHECK (liste IN ('suivis', 'perles'))
);

COMMIT;
