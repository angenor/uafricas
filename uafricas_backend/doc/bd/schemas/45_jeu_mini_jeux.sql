-- ════════════════════════════════════════════════════════════════════════════
-- 45 — Mini-jeux de carte : Silhouette, Pays mystère, Puzzle (feature 021)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37 à 44. Additive et idempotente.
--
-- 1. Silhouette : un indice de plus de « Pose le pays » (épreuves à choix
--    dont l'image est générée par le serveur).
-- 2. Pays mystère : cadre `mystere`, essais journalisés avant la réponse.
-- 3. Puzzle : un cycle à part, sans score par pièce (record + prime unique).

BEGIN;

-- ── 1. Partie : cadre `mystere`, indice `silhouette` ─────────────────────────
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_cadre;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre
    CHECK (cadre IN ('libre', 'entrainement', 'defi', 'duel', 'fil', 'pose', 'etape', 'mystere'));
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_indice;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_indice
    CHECK (indice IS NULL OR indice IN ('nom', 'capitale', 'drapeau', 'silhouette'));
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_mystere;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_mystere
    CHECK (cadre <> 'mystere' OR (zone IS NOT NULL AND indice IS NULL));

ALTER TABLE jeu.record_pose DROP CONSTRAINT IF EXISTS ck_record_indice;
ALTER TABLE jeu.record_pose ADD CONSTRAINT ck_record_indice
    CHECK (indice IN ('nom', 'capitale', 'drapeau', 'silhouette'));

-- Les indices progressifs du Pays mystère vivent dans `valeurs`, jusque-là
-- réservée à la justification d'un ordre. Jamais servis avant la réponse.
ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_valeurs;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_valeurs CHECK (
    valeurs IS NULL
    OR (type_reponse = 'ordre' AND cardinality(valeurs) = cardinality(propositions))
    OR (type_reponse = 'carte' AND forme = 'mystere'));

-- ── 2. Gain : la prime de puzzle ─────────────────────────────────────────────
ALTER TABLE jeu.gain DROP CONSTRAINT IF EXISTS ck_gain_origine;
ALTER TABLE jeu.gain ADD CONSTRAINT ck_gain_origine
    CHECK (origine IN ('partie', 'defi', 'duel', 'concours', 'quiz', 'tour', 'puzzle'));

-- ── 3. Pays mystère : les essais d'une manche ────────────────────────────────
-- Un essai FAUX non final. L'essai juste, ou le sixième, devient la réponse
-- ordinaire (`jeu.reponse`) : il est journalisé ici aussi, pour compter.
CREATE TABLE IF NOT EXISTS jeu.essai_mystere (
    partie_id    UUID         NOT NULL REFERENCES jeu.partie(id) ON DELETE CASCADE,
    rang         SMALLINT     NOT NULL,
    numero       SMALLINT     NOT NULL,
    pays_id      UUID         NOT NULL REFERENCES shared.pays(id),
    distance_km  INT          NOT NULL,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (partie_id, rang, numero),
    CONSTRAINT uq_essai_mystere_pays UNIQUE (partie_id, rang, pays_id),
    CONSTRAINT ck_essai_numero CHECK (numero BETWEEN 1 AND 6),
    CONSTRAINT ck_essai_distance CHECK (distance_km >= 0)
);

-- ── 4. Puzzle ────────────────────────────────────────────────────────────────
-- Le temps se mesure par le serveur, du lancement à la fin.
CREATE TABLE IF NOT EXISTS jeu.puzzle_partie (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    zone            VARCHAR(10)  NOT NULL,
    pieces          SMALLINT     NOT NULL,
    debut_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    fin_at          TIMESTAMPTZ,
    erreurs         SMALLINT,
    temps_ms        INT,
    -- en_cours, terminee, suspecte (trop rapide pour compter)
    etat            VARCHAR(10)  NOT NULL DEFAULT 'en_cours',
    CONSTRAINT ck_puzzle_zone CHECK (zone IN ('afrique', 'nord', 'ouest', 'centre', 'est', 'australe')),
    CONSTRAINT ck_puzzle_etat CHECK (etat IN ('en_cours', 'terminee', 'suspecte')),
    CONSTRAINT ck_puzzle_fin CHECK ((etat = 'en_cours') = (fin_at IS NULL)),
    CONSTRAINT ck_puzzle_erreurs CHECK (erreurs IS NULL OR erreurs >= 0)
);
CREATE INDEX IF NOT EXISTS idx_puzzle_partie_membre ON jeu.puzzle_partie (utilisateur_id, debut_at DESC);

CREATE TABLE IF NOT EXISTS jeu.record_puzzle (
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    zone            VARCHAR(10)  NOT NULL,
    temps_ms        INT          NOT NULL,
    erreurs         SMALLINT     NOT NULL,
    partie_id       UUID         REFERENCES jeu.puzzle_partie(id) ON DELETE SET NULL,
    atteint_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, zone),
    CONSTRAINT ck_record_puzzle_zone CHECK (zone IN ('afrique', 'nord', 'ouest', 'centre', 'est', 'australe'))
);

-- ── 5. Coordonnées des capitales (distances du Pays mystère) ────────────────
-- `shared.pays.latitude/longitude` portent ici la position de la CAPITALE
-- (les distances du jeu se mesurent de capitale à capitale). Écrites
-- seulement là où elles manquent : une valeur déjà saisie n'est pas écrasée.
UPDATE shared.pays p
   SET latitude = c.lat, longitude = c.lon
  FROM (VALUES
    ('dz', 36.75, 3.06), ('ao', -8.84, 13.23), ('bj', 6.50, 2.60), ('bw', -24.65, 25.91),
    ('bf', 12.37, -1.52), ('bi', -3.43, 29.93), ('cv', 14.93, -23.51), ('cm', 3.87, 11.52),
    ('cf', 4.39, 18.56), ('td', 12.13, 15.06), ('km', -11.70, 43.26), ('cg', -4.27, 15.28),
    ('cd', -4.32, 15.31), ('ci', 6.82, -5.28), ('dj', 11.59, 43.15), ('eg', 30.04, 31.24),
    ('gq', 3.75, 8.78), ('er', 15.32, 38.93), ('sz', -26.31, 31.14), ('et', 9.03, 38.74),
    ('ga', 0.42, 9.47), ('gm', 13.45, -16.58), ('gh', 5.60, -0.19), ('gn', 9.64, -13.58),
    ('gw', 11.86, -15.60), ('ke', -1.29, 36.82), ('ls', -29.31, 27.48), ('lr', 6.30, -10.80),
    ('ly', 32.89, 13.19), ('mg', -18.88, 47.51), ('mw', -13.96, 33.79), ('ml', 12.64, -8.00),
    ('mr', 18.08, -15.98), ('mu', -20.16, 57.50), ('ma', 34.02, -6.83), ('mz', -25.97, 32.57),
    ('na', -22.56, 17.08), ('ne', 13.51, 2.11), ('ng', 9.08, 7.40), ('rw', -1.94, 30.06),
    ('st', 0.34, 6.73), ('sn', 14.69, -17.45), ('sc', -4.62, 55.45), ('sl', 8.47, -13.23),
    ('so', 2.05, 45.32), ('za', -25.75, 28.19), ('ss', 4.85, 31.58), ('sd', 15.50, 32.56),
    ('tz', -6.16, 35.75), ('tg', 6.13, 1.22), ('tn', 36.81, 10.18), ('ug', 0.35, 32.58),
    ('zm', -15.39, 28.32), ('zw', -17.83, 31.05), ('eh', 27.15, -13.20)
  ) AS c(iso, lat, lon)
 WHERE LOWER(p.code_iso2) = c.iso
   AND (p.latitude IS NULL OR p.longitude IS NULL);

DO $$
DECLARE manquants INT;
BEGIN
    SELECT COUNT(*) INTO manquants FROM shared.pays
     WHERE LOWER(code_iso2) IN ('ao','bf','bi','bj','bw','cd','cf','cg','ci','cm','cv','dj','dz','eg','eh',
                                'er','et','ga','gh','gm','gn','gq','gw','ke','km','lr','ls','ly','ma','mg',
                                'ml','mr','mu','mw','mz','na','ne','ng','rw','sc','sd','sl','sn','so','ss',
                                'st','sz','td','tg','tn','tz','ug','za','zm','zw')
       AND (latitude IS NULL OR longitude IS NULL);
    IF manquants > 0 THEN
        RAISE EXCEPTION 'Pays mystère : % pays de la carte sans coordonnées', manquants;
    END IF;
END $$;

COMMIT;
