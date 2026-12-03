-- ════════════════════════════════════════════════════════════════════════════
-- 44 — « Pose le pays » et « Le Tour d'Afrique » (feature 020)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37, 38, 40, 42 et 43. Additive et idempotente : se rejoue sans
-- erreur ni doublon, et se joue en un seul temps au déploiement.
--
-- 1. Deux cadres de partie : `pose` (zone × indice) et `etape` (un pays du
--    Tour). Ils empruntent le moteur existant : horloge, correction, crédit.
-- 2. Le plateau du Tour n'est PAS stocké : il se calcule à la lecture depuis
--    le départ (`jeu.tour`), les étapes (`jeu.etape_tour`) et le voisinage.
-- 3. Aucun point d'engagement (H2) : une règle à 0 point porte trois badges.

BEGIN;

-- ── 1. Partie : zone et indice, deux cadres de plus ──────────────────────────
ALTER TABLE jeu.partie ADD COLUMN IF NOT EXISTS zone   VARCHAR(10);
ALTER TABLE jeu.partie ADD COLUMN IF NOT EXISTS indice VARCHAR(10);

ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_zone;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_zone
    CHECK (zone IS NULL OR zone IN ('afrique', 'nord', 'ouest', 'centre', 'est', 'australe'));
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_indice;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_indice
    CHECK (indice IS NULL OR indice IN ('nom', 'capitale', 'drapeau'));

ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_cadre;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre
    CHECK (cadre IN ('libre', 'entrainement', 'defi', 'duel', 'fil', 'pose', 'etape'));
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_pose;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_pose
    CHECK ((cadre = 'pose') = (zone IS NOT NULL AND indice IS NOT NULL));
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_etape;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_etape
    CHECK (cadre <> 'etape' OR pays_id IS NOT NULL);

-- La clôture de la partie ouverte d'un même cadre.
CREATE INDEX IF NOT EXISTS idx_partie_ouverte_cadre
    ON jeu.partie (utilisateur_id, cadre) WHERE etat = 'en_cours';

-- ── 2. Gain : la prime d'étoile ──────────────────────────────────────────────
ALTER TABLE jeu.gain DROP CONSTRAINT IF EXISTS ck_gain_origine;
ALTER TABLE jeu.gain ADD CONSTRAINT ck_gain_origine
    CHECK (origine IN ('partie', 'defi', 'duel', 'concours', 'quiz', 'tour'));

-- ── 3. Règles : prime d'étoile et départ par défaut ─────────────────────────
ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS prime_etoile_tour SMALLINT NOT NULL DEFAULT 5;
ALTER TABLE jeu.regles DROP CONSTRAINT IF EXISTS ck_regles_prime_etoile_tour;
ALTER TABLE jeu.regles ADD CONSTRAINT ck_regles_prime_etoile_tour
    CHECK (prime_etoile_tour BETWEEN 0 AND 100);
ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS pays_depart_tour_id UUID REFERENCES shared.pays(id);

UPDATE jeu.regles
   SET pays_depart_tour_id = (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'SN' LIMIT 1)
 WHERE pays_depart_tour_id IS NULL;

-- ── 4. Tour : départ, étapes ─────────────────────────────────────────────────
-- Écrit à la première lecture du Tour, jamais modifié ensuite (R5).
CREATE TABLE IF NOT EXISTS jeu.tour (
    utilisateur_id  UUID         PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    depart_pays_id  UUID         NOT NULL REFERENCES shared.pays(id),
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- L'unique source de la progression. Les états du plateau (voilé, ouvert,
-- bientôt, réussi) en sont DÉRIVÉS, jamais stockés (R4).
CREATE TABLE IF NOT EXISTS jeu.etape_tour (
    utilisateur_id        UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pays_id               UUID         NOT NULL REFERENCES shared.pays(id) ON DELETE CASCADE,
    etoiles               SMALLINT     NOT NULL DEFAULT 0,
    tentatives            SMALLINT     NOT NULL DEFAULT 0,
    premiere_reussite_at  TIMESTAMPTZ,
    updated_at            TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, pays_id),
    CONSTRAINT ck_etape_etoiles CHECK (etoiles BETWEEN 0 AND 3),
    CONSTRAINT ck_etape_reussite CHECK (etoiles = 0 OR premiere_reussite_at IS NOT NULL)
);

-- ── 5. Record « Pose le pays » ───────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.record_pose (
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    zone            VARCHAR(10)  NOT NULL,
    indice          VARCHAR(10)  NOT NULL,
    bonnes          SMALLINT     NOT NULL,
    total           SMALLINT     NOT NULL,
    temps_ms        INT          NOT NULL,
    partie_id       UUID         REFERENCES jeu.partie(id) ON DELETE SET NULL,
    atteint_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, zone, indice),
    CONSTRAINT ck_record_zone   CHECK (zone IN ('afrique', 'nord', 'ouest', 'centre', 'est', 'australe')),
    CONSTRAINT ck_record_indice CHECK (indice IN ('nom', 'capitale', 'drapeau')),
    CONSTRAINT ck_record_bonnes CHECK (bonnes BETWEEN 0 AND total),
    CONSTRAINT ck_record_temps  CHECK (temps_ms >= 0)
);

-- ── 6. Voisinage : donnée de référence (R6) ──────────────────────────────────
-- Frontières terrestres (Natural Earth, domaine public) et rattachements des
-- îles. Saisi par paires ISO2, inséré dans les deux sens, résolu sur
-- `shared.pays.code_iso2` : aucun UUID en dur.
CREATE TABLE IF NOT EXISTS jeu.voisinage (
    pays_id    UUID  NOT NULL REFERENCES shared.pays(id) ON DELETE CASCADE,
    voisin_id  UUID  NOT NULL REFERENCES shared.pays(id) ON DELETE CASCADE,
    PRIMARY KEY (pays_id, voisin_id),
    CONSTRAINT ck_voisinage_distinct CHECK (pays_id <> voisin_id)
);

WITH paires(a, b) AS (VALUES
    -- Afrique du Nord
    ('ma', 'dz'), ('ma', 'eh'), ('eh', 'dz'), ('eh', 'mr'), ('dz', 'tn'), ('dz', 'ly'),
    ('dz', 'ne'), ('dz', 'ml'), ('dz', 'mr'), ('tn', 'ly'), ('ly', 'eg'), ('ly', 'sd'),
    ('ly', 'td'), ('ly', 'ne'), ('eg', 'sd'),
    -- Afrique de l'Ouest
    ('mr', 'sn'), ('mr', 'ml'), ('sn', 'gm'), ('sn', 'gw'), ('sn', 'gn'), ('sn', 'ml'),
    ('gw', 'gn'), ('gn', 'sl'), ('gn', 'lr'), ('gn', 'ci'), ('gn', 'ml'), ('sl', 'lr'),
    ('lr', 'ci'), ('ci', 'ml'), ('ci', 'bf'), ('ci', 'gh'), ('ml', 'bf'), ('ml', 'ne'),
    ('bf', 'ne'), ('bf', 'gh'), ('bf', 'tg'), ('bf', 'bj'), ('gh', 'tg'), ('tg', 'bj'),
    ('bj', 'ne'), ('bj', 'ng'), ('ne', 'ng'), ('ne', 'td'), ('ng', 'td'), ('ng', 'cm'),
    -- Afrique centrale
    ('cm', 'td'), ('cm', 'cf'), ('cm', 'cg'), ('cm', 'ga'), ('cm', 'gq'), ('gq', 'ga'),
    ('ga', 'cg'), ('td', 'cf'), ('td', 'sd'), ('cf', 'sd'), ('cf', 'ss'), ('cf', 'cd'),
    ('cf', 'cg'), ('cg', 'cd'), ('cg', 'ao'), ('cd', 'ao'), ('cd', 'zm'), ('cd', 'ss'),
    ('cd', 'ug'), ('cd', 'rw'), ('cd', 'bi'), ('cd', 'tz'),
    -- Afrique de l'Est
    ('sd', 'ss'), ('sd', 'er'), ('sd', 'et'), ('ss', 'et'), ('ss', 'ke'), ('ss', 'ug'),
    ('er', 'et'), ('er', 'dj'), ('dj', 'et'), ('dj', 'so'), ('et', 'so'), ('et', 'ke'),
    ('so', 'ke'), ('ke', 'ug'), ('ke', 'tz'), ('ug', 'rw'), ('ug', 'tz'), ('rw', 'bi'),
    ('rw', 'tz'), ('bi', 'tz'), ('tz', 'zm'), ('tz', 'mw'), ('tz', 'mz'),
    -- Afrique australe
    ('ao', 'zm'), ('ao', 'na'), ('zm', 'mw'), ('zm', 'mz'), ('zm', 'zw'), ('zm', 'bw'),
    ('zm', 'na'), ('mw', 'mz'), ('mz', 'zw'), ('mz', 'za'), ('mz', 'sz'), ('zw', 'bw'),
    ('zw', 'za'), ('bw', 'na'), ('bw', 'za'), ('na', 'za'), ('za', 'sz'), ('za', 'ls'),
    -- Îles : rattachements choisis (R6)
    ('cv', 'sn'), ('cv', 'mr'), ('st', 'ga'), ('st', 'gq'), ('mg', 'mz'), ('mg', 'km'),
    ('mg', 'mu'), ('mg', 'sc'), ('km', 'mz'), ('km', 'tz'), ('sc', 'ke')
),
deux_sens(a, b) AS (
    SELECT a, b FROM paires UNION SELECT b, a FROM paires
)
INSERT INTO jeu.voisinage (pays_id, voisin_id)
SELECT pa.id, pb.id
  FROM deux_sens d
  JOIN shared.pays pa ON LOWER(pa.code_iso2) = d.a
  JOIN shared.pays pb ON LOWER(pb.code_iso2) = d.b
ON CONFLICT DO NOTHING;

-- Garde bloquante : chaque pays de la carte a un voisin, et le graphe est
-- connexe (un parcours depuis le Sénégal atteint les 55).
DO $$
DECLARE
    carte TEXT[] := ARRAY['ao','bf','bi','bj','bw','cd','cf','cg','ci','cm',
                          'cv','dj','dz','eg','eh','er','et','ga','gh','gm',
                          'gn','gq','gw','ke','km','lr','ls','ly','ma','mg',
                          'ml','mr','mu','mw','mz','na','ne','ng','rw','sc',
                          'sd','sl','sn','so','ss','st','sz','td','tg','tn',
                          'tz','ug','za','zm','zw'];
    isoles TEXT;
    atteints INT;
BEGIN
    SELECT string_agg(c, ', ') INTO isoles
      FROM unnest(carte) c
     WHERE NOT EXISTS (SELECT 1 FROM jeu.voisinage v
                         JOIN shared.pays p ON p.id = v.pays_id
                        WHERE LOWER(p.code_iso2) = c);
    IF isoles IS NOT NULL THEN
        RAISE EXCEPTION 'Voisinage : pays sans voisin : %', isoles;
    END IF;

    WITH RECURSIVE parcours(id) AS (
        SELECT id FROM shared.pays WHERE LOWER(code_iso2) = 'sn'
        UNION
        SELECT v.voisin_id FROM jeu.voisinage v JOIN parcours p ON p.id = v.pays_id
    )
    SELECT COUNT(*) INTO atteints
      FROM parcours pa JOIN shared.pays p ON p.id = pa.id
     WHERE LOWER(p.code_iso2) = ANY(carte);
    IF atteints <> cardinality(carte) THEN
        RAISE EXCEPTION 'Voisinage : graphe non connexe (% pays atteints sur %)', atteints, cardinality(carte);
    END IF;
END $$;

-- ── 7. Distinctions (0 point : H2) ───────────────────────────────────────────
INSERT INTO engagement.regle_points
    (type_action, libelle, points, reputation_delta, plafond_journalier,
     plafond_mensuel, seuil_declencheur, categorie_id, actif)
SELECT 'jeu_tour_pays_reussi', 'Pays réussi au Tour d''Afrique', 0, 0, NULL, NULL, NULL,
       (SELECT id FROM engagement.categorie_points WHERE code = 'jeux'), TRUE
ON CONFLICT (type_action) DO NOTHING;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel, type_condition, parametre_action, seuil)
VALUES ('jeu_tour_10', 'Voyageur', 'Avoir réussi 10 pays du Tour d''Afrique.',
        'amber', 'map-location-dot', 32, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_tour_pays_reussi', 10),
       ('jeu_tour_27', 'Grand voyageur', 'Avoir réussi 27 pays du Tour d''Afrique.',
        'orange', 'route', 33, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_tour_pays_reussi', 27),
       ('jeu_tour_complet', 'Griot du continent', 'Avoir réussi les 55 pays du Tour d''Afrique.',
        'emerald', 'earth-africa', 34, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_tour_pays_reussi', 55)
ON CONFLICT (code) DO NOTHING;

COMMIT;
