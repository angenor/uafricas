-- ============================================================================
-- 105 : Librafrica, le classement (maquette librafrica-v2, étape 1)
-- ============================================================================
--
-- Deux rayons, 7 familles, 31 types, 12 domaines et « Autre », 8 métiers,
-- 89 territoires, une cote unique. Tout s'ajoute à `media_content.livre` : les
-- documents, leurs adresses et leur `type_document` ne changent pas.
--
-- MISE EN LIGNE : seul l'auteur met son travail en ligne, et proposer vaut
-- accord (décision du 2026-12-28). `ck_livre_accord_auteur` l'impose : un titre
-- relevé ou saisi par l'équipe ne peut pas être « publie » tant que
-- `auteur_accord_le` est vide. Les documents d'avant (`origine = 'ancien'`)
-- gardent leur état.
--
-- Additive et rejouable. À appliquer JUSTE AVANT le déploiement : l'ancien
-- serveur n'écrit pas l'accord, ses dépôts sont refusés dans l'intervalle.
-- Suppose 09 et 13.
-- ============================================================================

BEGIN;

-- ── Le classement ───────────────────────────────────────────────────────────

CREATE TABLE IF NOT EXISTS media_content.librafrica_rayon (
    cle     VARCHAR(20)  PRIMARY KEY,
    nom     VARCHAR(80)  NOT NULL,
    texte   TEXT         NOT NULL,
    ordre   SMALLINT     NOT NULL
);

CREATE TABLE IF NOT EXISTS media_content.librafrica_famille (
    cle     VARCHAR(20)  PRIMARY KEY,
    rayon   VARCHAR(20)  NOT NULL REFERENCES media_content.librafrica_rayon(cle),
    nom     VARCHAR(80)  NOT NULL,
    ordre   SMALLINT     NOT NULL
);

-- « designation » : le vrai nom d'une fiche (« Lire cette thèse »).
-- « numero » : numéro de sujet propre aux œuvres, à la place de celui du domaine.
CREATE TABLE IF NOT EXISTS media_content.librafrica_type (
    cle          VARCHAR(20)  PRIMARY KEY,
    nom          VARCHAR(80)  NOT NULL,
    famille      VARCHAR(20)  NOT NULL REFERENCES media_content.librafrica_famille(cle),
    designation  VARCHAR(60)  NOT NULL,
    feminin      BOOLEAN      NOT NULL,
    fond         CHAR(7)      NOT NULL,
    encre        CHAR(7)      NOT NULL,
    carte        CHAR(7)      NOT NULL,
    accent       CHAR(7)      NOT NULL,
    numero       CHAR(3),
    ordre        SMALLINT     NOT NULL
);

CREATE TABLE IF NOT EXISTS media_content.librafrica_domaine (
    cle     VARCHAR(20)  PRIMARY KEY,
    nom     VARCHAR(80)  NOT NULL,
    numero  CHAR(3)      NOT NULL,
    ordre   SMALLINT     NOT NULL
);

CREATE TABLE IF NOT EXISTS media_content.librafrica_metier (
    cle               VARCHAR(20)  PRIMARY KEY,
    nom               VARCHAR(80)  NOT NULL,
    precision_metier  VARCHAR(120) NOT NULL,
    ligne_par_defaut  TEXT,
    ordre             SMALLINT     NOT NULL
);

-- 54 pays d'Afrique, Haïti et 34 territoires de la diaspora. Certains
-- (Guadeloupe, Martinique, Porto Rico, Guyane, La Réunion) ne sont pas dans
-- `shared.pays` : `pays_id` reste vide, rien n'est ajouté pour le reste du site.
CREATE TABLE IF NOT EXISTS media_content.librafrica_territoire (
    code     CHAR(2)      PRIMARY KEY,
    nom      VARCHAR(80)  NOT NULL,
    region   VARCHAR(40)  NOT NULL,
    pays_id  UUID         REFERENCES shared.pays(id) ON DELETE SET NULL,
    ordre    SMALLINT     NOT NULL
);

INSERT INTO media_content.librafrica_rayon (cle, nom, texte, ordre) VALUES
    ('etude', 'Travaux et études', 'Ce qui a été étudié sur un pays, une région, une ville.', 0),
    ('oeuvre', 'Œuvres', 'Ce qui a été créé ou raconté : romans, contes, essais, récits de vie.', 1)
ON CONFLICT (cle) DO NOTHING;

INSERT INTO media_content.librafrica_famille (cle, rayon, nom, ordre) VALUES
    ('diplome', 'etude', 'Mémoires et thèses', 0),
    ('commande', 'etude', 'Études commandées', 1),
    ('recherche', 'etude', 'Recherche publiée', 2),
    ('terrain', 'etude', 'Travail de terrain', 3),
    ('donnees', 'etude', 'Données et cartes', 4),
    ('litt', 'oeuvre', 'Romans, contes, poésie', 5),
    ('livre', 'oeuvre', 'Essais, récits, archives', 6)
ON CONFLICT (cle) DO NOTHING;

INSERT INTO media_content.librafrica_type
    (cle, nom, famille, designation, feminin, fond, encre, carte, accent, numero, ordre) VALUES
    ('licence', 'Mémoire de licence', 'diplome', 'ce mémoire', FALSE, '#C1622A', '#FFFFFF', '#FFF1D6', '#FFE3A0', NULL, 0),
    ('maitrise', 'Mémoire de maîtrise', 'diplome', 'ce mémoire', FALSE, '#B5541C', '#FFFFFF', '#FFF1D6', '#FFE3A0', NULL, 1),
    ('fin', 'Autre mémoire de fin d’études', 'diplome', 'ce mémoire', FALSE, '#B5541C', '#FFFFFF', '#FFF1D6', '#FFE3A0', NULL, 2),
    ('master', 'Mémoire de master', 'diplome', 'ce mémoire', FALSE, '#A74916', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 3),
    ('doctorat', 'Thèse de doctorat', 'diplome', 'cette thèse', TRUE, '#8A3A0F', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 4),
    ('exercice', 'Thèse de médecine ou de pharmacie', 'diplome', 'cette thèse', TRUE, '#8A3A0F', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 5),
    ('faisabilite', 'Étude de faisabilité', 'commande', 'cette étude', TRUE, '#FFC24B', '#5A2A0C', '#8A3A0F', '#8A3A0F', NULL, 6),
    ('impact', 'Étude d’impact', 'commande', 'cette étude', TRUE, '#FFC24B', '#5A2A0C', '#8A3A0F', '#8A3A0F', NULL, 7),
    ('directeur', 'Plan directeur', 'commande', 'ce plan', FALSE, '#FFC24B', '#5A2A0C', '#8A3A0F', '#8A3A0F', NULL, 8),
    ('technique', 'Étude technique', 'commande', 'cette étude', TRUE, '#FFC24B', '#5A2A0C', '#8A3A0F', '#8A3A0F', NULL, 9),
    ('article', 'Article de revue', 'recherche', 'cet article', FALSE, '#187A18', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 10),
    ('communication', 'Communication', 'recherche', 'cette communication', TRUE, '#187A18', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 11),
    ('chapitre', 'Chapitre d’ouvrage', 'recherche', 'ce chapitre', FALSE, '#187A18', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 12),
    ('ouvrage', 'Ouvrage de recherche', 'recherche', 'cet ouvrage', FALSE, '#187A18', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 13),
    ('rapport', 'Rapport d’étude', 'terrain', 'ce rapport', FALSE, '#FF8746', '#5A2A0C', '#FFF1D6', '#8A3A0F', NULL, 14),
    ('evaluation', 'Évaluation de projet', 'terrain', 'cette évaluation', TRUE, '#FF8746', '#5A2A0C', '#FFF1D6', '#8A3A0F', NULL, 15),
    ('diagnostic', 'Diagnostic local', 'terrain', 'ce diagnostic', FALSE, '#FF8746', '#5A2A0C', '#FFF1D6', '#8A3A0F', NULL, 16),
    ('stage', 'Rapport de stage', 'terrain', 'ce rapport', FALSE, '#FF8746', '#5A2A0C', '#FFF1D6', '#8A3A0F', NULL, 17),
    ('enquete', 'Enquête', 'donnees', 'cette enquête', TRUE, '#FFF1D6', '#8A3A0F', '#A74916', '#187A18', NULL, 18),
    ('donnees', 'Jeu de données', 'donnees', 'ce jeu de données', FALSE, '#FFF1D6', '#8A3A0F', '#A74916', '#187A18', NULL, 19),
    ('carte', 'Carte ou atlas', 'donnees', 'cette carte', TRUE, '#FFF1D6', '#8A3A0F', '#A74916', '#187A18', NULL, 20),
    ('roman', 'Roman', 'litt', 'ce roman', FALSE, '#2B2D6E', '#FFFFFF', '#FFF1D6', '#FFC24B', '843', 21),
    ('conte', 'Conte ou légende', 'litt', 'ce conte', FALSE, '#2B2D6E', '#FFFFFF', '#FFF1D6', '#FFC24B', '398', 22),
    ('poesie', 'Poésie', 'litt', 'ce recueil', FALSE, '#2B2D6E', '#FFFFFF', '#FFF1D6', '#FFC24B', '841', 23),
    ('theatre', 'Théâtre', 'litt', 'cette pièce', TRUE, '#2B2D6E', '#FFFFFF', '#FFF1D6', '#FFC24B', '842', 24),
    ('essai', 'Essai', 'livre', 'cet essai', FALSE, '#474A9C', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 25),
    ('livre', 'Livre', 'livre', 'ce livre', FALSE, '#474A9C', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 26),
    ('recit', 'Récit de vie', 'livre', 'ce récit', FALSE, '#474A9C', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 27),
    ('oral', 'Parole recueillie', 'livre', 'cette parole', TRUE, '#474A9C', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 28),
    ('archive', 'Archive', 'livre', 'cette archive', TRUE, '#474A9C', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 29),
    ('autre', 'Autre', 'livre', 'ce document', FALSE, '#474A9C', '#FFFFFF', '#FFF1D6', '#FFC24B', NULL, 30)
ON CONFLICT (cle) DO NOTHING;

INSERT INTO media_content.librafrica_domaine (cle, nom, numero, ordre) VALUES
    ('vie', 'Décentralisation et vie publique', '352', 0),
    ('terre', 'Terre et droits', '333', 1),
    ('champs', 'Agriculture et élevage', '630', 2),
    ('eau', 'Eau, climat, nature', '363', 3),
    ('sante', 'Santé', '610', 4),
    ('ecole', 'École et formation', '370', 5),
    ('ville', 'Villes et habitat', '711', 6),
    ('eco', 'Économie et métiers', '330', 7),
    ('patri', 'Langues, arts, patrimoine', '390', 8),
    ('hist', 'Histoire et mémoire', '960', 9),
    ('migr', 'Migrations et diasporas', '304', 10),
    ('num', 'Énergie et numérique', '621', 11),
    ('autre', 'Autre domaine', '000', 12)
ON CONFLICT (cle) DO NOTHING;

INSERT INTO media_content.librafrica_metier (cle, nom, precision_metier, ligne_par_defaut, ordre) VALUES
    ('mairie', 'Mairie', 'Élus, secrétaires, agents municipaux', NULL, 0),
    ('admin', 'Administration', 'Ministères, services de l’État', NULL, 1),
    ('dev', 'Développement', 'Projets, ONG, coopération', NULL, 2),
    ('prof', 'Enseignant', 'Universités et écoles du pays', 'Le faire lire en cours, et le comparer à votre propre terrain.', 3),
    ('etu', 'Étudiant', 'Mémoire, thèse, exposé', 'Partir de sa limite : c’est là que commence votre sujet.', 4),
    ('asso', 'Association', 'Quartiers, villages, diaspora', NULL, 5),
    ('entre', 'Entreprise', 'Artisans, coopératives, start-up', NULL, 6),
    ('presse', 'Journaliste', 'Presse, radio, créateurs', 'Appeler l’auteur et lui demander ce qui a changé depuis.', 7)
ON CONFLICT (cle) DO NOTHING;

INSERT INTO media_content.librafrica_territoire (code, nom, region, ordre) VALUES
    ('AO', 'Angola', 'Afrique australe', 0),
    ('BF', 'Burkina Faso', 'Afrique de l’Ouest', 1),
    ('BI', 'Burundi', 'Afrique de l’Est', 2),
    ('BJ', 'Bénin', 'Afrique de l’Ouest', 3),
    ('BW', 'Botswana', 'Afrique australe', 4),
    ('CD', 'RD Congo', 'Afrique centrale', 5),
    ('CF', 'Centrafrique', 'Afrique centrale', 6),
    ('CG', 'Congo', 'Afrique centrale', 7),
    ('CI', 'Côte d’Ivoire', 'Afrique de l’Ouest', 8),
    ('CM', 'Cameroun', 'Afrique centrale', 9),
    ('CV', 'Cap-Vert', 'Afrique de l’Ouest', 10),
    ('DJ', 'Djibouti', 'Afrique de l’Est', 11),
    ('DZ', 'Algérie', 'Afrique du Nord', 12),
    ('EG', 'Égypte', 'Afrique du Nord', 13),
    ('ER', 'Érythrée', 'Afrique de l’Est', 14),
    ('ET', 'Éthiopie', 'Afrique de l’Est', 15),
    ('GA', 'Gabon', 'Afrique centrale', 16),
    ('GH', 'Ghana', 'Afrique de l’Ouest', 17),
    ('GM', 'Gambie', 'Afrique de l’Ouest', 18),
    ('GN', 'Guinée', 'Afrique de l’Ouest', 19),
    ('GQ', 'Guinée équatoriale', 'Afrique centrale', 20),
    ('GW', 'Guinée-Bissau', 'Afrique de l’Ouest', 21),
    ('KE', 'Kenya', 'Afrique de l’Est', 22),
    ('KM', 'Comores', 'Afrique de l’Est', 23),
    ('LR', 'Liberia', 'Afrique de l’Ouest', 24),
    ('LS', 'Lesotho', 'Afrique australe', 25),
    ('LY', 'Libye', 'Afrique du Nord', 26),
    ('MA', 'Maroc', 'Afrique du Nord', 27),
    ('MG', 'Madagascar', 'Afrique de l’Est', 28),
    ('ML', 'Mali', 'Afrique de l’Ouest', 29),
    ('MR', 'Mauritanie', 'Afrique de l’Ouest', 30),
    ('MU', 'Maurice', 'Afrique de l’Est', 31),
    ('MW', 'Malawi', 'Afrique australe', 32),
    ('MZ', 'Mozambique', 'Afrique australe', 33),
    ('NA', 'Namibie', 'Afrique australe', 34),
    ('NE', 'Niger', 'Afrique de l’Ouest', 35),
    ('NG', 'Nigeria', 'Afrique de l’Ouest', 36),
    ('RW', 'Rwanda', 'Afrique de l’Est', 37),
    ('SC', 'Seychelles', 'Afrique de l’Est', 38),
    ('SD', 'Soudan', 'Afrique de l’Est', 39),
    ('SL', 'Sierra Leone', 'Afrique de l’Ouest', 40),
    ('SN', 'Sénégal', 'Afrique de l’Ouest', 41),
    ('SO', 'Somalie', 'Afrique de l’Est', 42),
    ('SS', 'Soudan du Sud', 'Afrique de l’Est', 43),
    ('ST', 'Sao Tomé-et-Principe', 'Afrique centrale', 44),
    ('SZ', 'Eswatini', 'Afrique australe', 45),
    ('TD', 'Tchad', 'Afrique centrale', 46),
    ('TG', 'Togo', 'Afrique de l’Ouest', 47),
    ('TN', 'Tunisie', 'Afrique du Nord', 48),
    ('TZ', 'Tanzanie', 'Afrique de l’Est', 49),
    ('UG', 'Ouganda', 'Afrique de l’Est', 50),
    ('ZA', 'Afrique du Sud', 'Afrique australe', 51),
    ('ZM', 'Zambie', 'Afrique australe', 52),
    ('ZW', 'Zimbabwe', 'Afrique australe', 53),
    ('HT', 'Haïti', 'Caraïbes', 54),
    ('AG', 'Antigua-et-Barbuda', 'Caraïbes', 55),
    ('BS', 'Bahamas', 'Caraïbes', 56),
    ('BB', 'Barbade', 'Caraïbes', 57),
    ('CU', 'Cuba', 'Caraïbes', 58),
    ('DM', 'Dominique', 'Caraïbes', 59),
    ('GD', 'Grenade', 'Caraïbes', 60),
    ('GP', 'Guadeloupe', 'Caraïbes', 61),
    ('JM', 'Jamaïque', 'Caraïbes', 62),
    ('MQ', 'Martinique', 'Caraïbes', 63),
    ('PR', 'Porto Rico', 'Caraïbes', 64),
    ('DO', 'République dominicaine', 'Caraïbes', 65),
    ('LC', 'Sainte-Lucie', 'Caraïbes', 66),
    ('VC', 'Saint-Vincent-et-les-Grenadines', 'Caraïbes', 67),
    ('TT', 'Trinité-et-Tobago', 'Caraïbes', 68),
    ('BZ', 'Belize', 'Amériques', 69),
    ('BR', 'Brésil', 'Amériques', 70),
    ('CA', 'Canada', 'Amériques', 71),
    ('CO', 'Colombie', 'Amériques', 72),
    ('CR', 'Costa Rica', 'Amériques', 73),
    ('EC', 'Équateur', 'Amériques', 74),
    ('US', 'États-Unis', 'Amériques', 75),
    ('GY', 'Guyana', 'Amériques', 76),
    ('GF', 'Guyane', 'Amériques', 77),
    ('HN', 'Honduras', 'Amériques', 78),
    ('MX', 'Mexique', 'Amériques', 79),
    ('NI', 'Nicaragua', 'Amériques', 80),
    ('PA', 'Panama', 'Amériques', 81),
    ('PE', 'Pérou', 'Amériques', 82),
    ('SR', 'Suriname', 'Amériques', 83),
    ('UY', 'Uruguay', 'Amériques', 84),
    ('VE', 'Venezuela', 'Amériques', 85),
    ('FR', 'France', 'Europe et océan Indien', 86),
    ('GB', 'Royaume-Uni', 'Europe et océan Indien', 87),
    ('RE', 'La Réunion', 'Europe et océan Indien', 88)
ON CONFLICT (code) DO NOTHING;

UPDATE media_content.librafrica_territoire t
   SET pays_id = p.id
  FROM shared.pays p
 WHERE UPPER(p.code_iso2) = t.code AND t.pays_id IS NULL;

-- ── Le titre ────────────────────────────────────────────────────────────────

-- Un titre peut n'avoir qu'un lien, ou être seulement sur papier.
ALTER TABLE media_content.livre ALTER COLUMN document_pdf_url DROP NOT NULL;

-- L'ajout remplit les lignes existantes avec 'ancien' ; ensuite, sans précision,
-- un titre est réputé saisi par l'équipe. Au rejeu, la colonne existe : rien ne bouge.
ALTER TABLE media_content.livre
    ADD COLUMN IF NOT EXISTS origine VARCHAR(10) NOT NULL DEFAULT 'ancien';
ALTER TABLE media_content.livre ALTER COLUMN origine SET DEFAULT 'equipe';

ALTER TABLE media_content.livre
    ADD COLUMN IF NOT EXISTS auteur_accord_le  TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS cle_import        VARCHAR(60),
    ADD COLUMN IF NOT EXISTS titre_court       VARCHAR(120),
    ADD COLUMN IF NOT EXISTS auteurs           VARCHAR(300),
    ADD COLUMN IF NOT EXISTS annee             SMALLINT,
    ADD COLUMN IF NOT EXISTS famille_cle       VARCHAR(20) REFERENCES media_content.librafrica_famille(cle),
    ADD COLUMN IF NOT EXISTS type_cle          VARCHAR(20) REFERENCES media_content.librafrica_type(cle),
    ADD COLUMN IF NOT EXISTS domaine_cle       VARCHAR(20) REFERENCES media_content.librafrica_domaine(cle),
    ADD COLUMN IF NOT EXISTS domaine_libre     VARCHAR(80),
    ADD COLUMN IF NOT EXISTS cote              VARCHAR(20),
    ADD COLUMN IF NOT EXISTS forme             VARCHAR(10),
    ADD COLUMN IF NOT EXISTS echelle           VARCHAR(10),
    ADD COLUMN IF NOT EXISTS lieu              VARCHAR(120),
    ADD COLUMN IF NOT EXISTS carte_x           REAL,
    ADD COLUMN IF NOT EXISTS carte_y           REAL,
    ADD COLUMN IF NOT EXISTS garde_a           VARCHAR(120),
    ADD COLUMN IF NOT EXISTS depot             VARCHAR(200),
    ADD COLUMN IF NOT EXISTS lien              VARCHAR(500),
    ADD COLUMN IF NOT EXISTS editeur           VARCHAR(200),
    ADD COLUMN IF NOT EXISTS commandee_par     VARCHAR(200),
    ADD COLUMN IF NOT EXISTS projet            VARCHAR(20),
    ADD COLUMN IF NOT EXISTS a_reprendre       TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS a_refaire         TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS probleme          VARCHAR(260),
    ADD COLUMN IF NOT EXISTS trouve            VARCHAR(260),
    ADD COLUMN IF NOT EXISTS en_faire          VARCHAR(260),
    ADD COLUMN IF NOT EXISTS limite            VARCHAR(260),
    ADD COLUMN IF NOT EXISTS minute_relue      BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS deviner           JSONB;

COMMENT ON COLUMN media_content.livre.auteur_accord_le IS
    'Date où l''auteur a proposé lui-même ce titre. Vide = jamais publiable.';
COMMENT ON COLUMN media_content.livre.carte_x IS
    'Position du lieu sur la carte de Librafrica (repère de carte.js), pas une longitude.';

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_livre_accord_auteur') THEN
        ALTER TABLE media_content.livre
            ADD CONSTRAINT ck_livre_accord_auteur
                CHECK (etat <> 'publie' OR origine = 'ancien' OR auteur_accord_le IS NOT NULL),
            ADD CONSTRAINT ck_livre_origine
                CHECK (origine IN ('ancien', 'auteur', 'equipe', 'releve')),
            ADD CONSTRAINT ck_livre_forme
                CHECK (forme IN ('pdf', 'html', 'word', 'epub', 'photo', 'son', 'papier')),
            ADD CONSTRAINT ck_livre_echelle
                CHECK (echelle IN ('plusieurs', 'pays', 'region', 'ville')),
            ADD CONSTRAINT ck_livre_domaine_libre
                CHECK (domaine_cle IS DISTINCT FROM 'autre' OR btrim(COALESCE(domaine_libre, '')) <> ''),
            ADD CONSTRAINT ck_livre_lien
                CHECK (lien IS NULL OR lien ~ '^https://');
    END IF;
END $$;

CREATE UNIQUE INDEX IF NOT EXISTS uq_livre_cle_import ON media_content.livre (cle_import);
-- Une cote n'est jamais redonnée, même après un retrait : elle est imprimée.
CREATE UNIQUE INDEX IF NOT EXISTS uq_livre_cote ON media_content.livre (cote);

CREATE TABLE IF NOT EXISTS media_content.livre_territoire (
    livre_id  UUID      NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    code      CHAR(2)   NOT NULL REFERENCES media_content.librafrica_territoire(code),
    rang      SMALLINT  NOT NULL DEFAULT 0,   -- 0 = le pays de la cote
    PRIMARY KEY (livre_id, code)
);
CREATE INDEX IF NOT EXISTS idx_livre_territoire_code ON media_content.livre_territoire (code);

-- « Ce que vous pouvez en faire », une ligne par métier.
CREATE TABLE IF NOT EXISTS media_content.livre_ligne_metier (
    livre_id     UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    metier       VARCHAR(20)  NOT NULL REFERENCES media_content.librafrica_metier(cle),
    texte        VARCHAR(260) NOT NULL CHECK (btrim(texte) <> ''),
    ecrite_par   UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,  -- vide = l'équipe
    acceptee_le  TIMESTAMPTZ,                                                     -- accord de l'auteur
    PRIMARY KEY (livre_id, metier)
);

-- ── Les anciens types ───────────────────────────────────────────────────────
--
-- `type_document` reste tel quel. « Mémoire » et « Thèse » ne disent pas
-- lesquels : la famille est connue, le type reste vide, « à préciser par
-- l'auteur ». Une valeur inconnue laisse les deux vides.

CREATE OR REPLACE FUNCTION media_content.librafrica_type_ancien(p_ancien TEXT, OUT famille TEXT, OUT type TEXT)
LANGUAGE sql IMMUTABLE AS $$
    SELECT CASE v WHEN 'livre' THEN 'livre' WHEN 'roman' THEN 'litt' WHEN 'rapport' THEN 'terrain'
                  WHEN 'article de revue' THEN 'recherche' WHEN 'article' THEN 'recherche' WHEN 'revue' THEN 'recherche'
                  WHEN 'mémoire' THEN 'diplome' WHEN 'memoire' THEN 'diplome'
                  WHEN 'thèse' THEN 'diplome' WHEN 'these' THEN 'diplome'
                  WHEN 'autre' THEN 'livre' END,
           CASE v WHEN 'livre' THEN 'livre' WHEN 'roman' THEN 'roman' WHEN 'rapport' THEN 'rapport'
                  WHEN 'article de revue' THEN 'article' WHEN 'article' THEN 'article'
                  WHEN 'autre' THEN 'autre' END
      FROM (SELECT LOWER(btrim(p_ancien))) AS t(v)
$$;

-- Un type précis donne sa famille ; sinon l'ancien type donne ce qu'il peut.
CREATE OR REPLACE FUNCTION media_content.classer_livre() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE
    a RECORD;
BEGIN
    IF TG_OP = 'UPDATE' AND NEW.type_document IS DISTINCT FROM OLD.type_document
       AND NEW.type_cle IS NOT DISTINCT FROM OLD.type_cle THEN
        NEW.type_cle := NULL;
        NEW.famille_cle := NULL;
    END IF;
    IF NEW.type_cle IS NULL AND NEW.famille_cle IS NULL THEN
        SELECT * INTO a FROM media_content.librafrica_type_ancien(NEW.type_document);
        NEW.type_cle := a.type;
        NEW.famille_cle := a.famille;
    ELSIF NEW.type_cle IS NOT NULL THEN
        SELECT t.famille INTO NEW.famille_cle FROM media_content.librafrica_type t WHERE t.cle = NEW.type_cle;
    END IF;
    RETURN NEW;
END $$;

DROP TRIGGER IF EXISTS trg_classer_livre ON media_content.livre;
CREATE TRIGGER trg_classer_livre
    BEFORE INSERT OR UPDATE OF type_document, type_cle, famille_cle ON media_content.livre
    FOR EACH ROW EXECUTE FUNCTION media_content.classer_livre();

-- Passe par le déclencheur ; un titre déjà classé n'est pas touché.
UPDATE media_content.livre SET famille_cle = NULL WHERE famille_cle IS NULL AND type_cle IS NULL;

-- ── La cote : pays, sujet, auteur, année ────────────────────────────────────

-- « Y. S. David Zombré et deux co-auteurs » → ZOM. Le premier auteur, son dernier mot.
CREATE OR REPLACE FUNCTION media_content.librafrica_lettres_auteur(p_auteurs TEXT) RETURNS TEXT
LANGUAGE sql IMMUTABLE AS $$
    SELECT COALESCE(NULLIF(UPPER(LEFT(regexp_replace(LOWER(
             regexp_replace(normalize((regexp_match(btrim(regexp_replace(regexp_replace(COALESCE(p_auteurs, ''), '( et|,) .*$', ''), '[’'']', ' ', 'g')), '(\S+)$'))[1], NFD),
                            '[\u0300-\u036f]', '', 'g')), '[^a-z]', '', 'g'), 3)), ''), 'XXX')
$$;

-- Unique : en cas d'égalité, « a », « b »… Le verrou évite que deux dépôts
-- simultanés reçoivent la même.
CREATE OR REPLACE FUNCTION media_content.librafrica_cote(
    p_pays TEXT, p_type TEXT, p_domaine TEXT, p_auteurs TEXT, p_annee INTEGER
) RETURNS TEXT LANGUAGE plpgsql AS $$
DECLARE
    v_sujet TEXT;
    v_base  TEXT;
    v_cote  TEXT;
    i       INTEGER := 0;
BEGIN
    SELECT COALESCE((SELECT numero FROM media_content.librafrica_type WHERE cle = p_type),
                    (SELECT numero FROM media_content.librafrica_domaine WHERE cle = p_domaine))
      INTO v_sujet;
    IF v_sujet IS NULL OR p_annee IS NULL
       OR NOT EXISTS (SELECT 1 FROM media_content.librafrica_territoire WHERE code = UPPER(p_pays)) THEN
        RAISE EXCEPTION 'Cote impossible : pays, sujet ou année inconnus (%, %, %)', p_pays, p_domaine, p_annee;
    END IF;
    v_base := concat_ws(' ', UPPER(p_pays), v_sujet, media_content.librafrica_lettres_auteur(p_auteurs), p_annee);
    PERFORM pg_advisory_xact_lock(hashtext('librafrica_cote'), hashtext(v_base));
    v_cote := v_base;
    WHILE EXISTS (SELECT 1 FROM media_content.livre WHERE cote = v_cote) LOOP
        IF i = 26 THEN
            RAISE EXCEPTION 'Plus de cote libre pour %', v_base;
        END IF;
        v_cote := v_base || chr(97 + i);
        i := i + 1;
    END LOOP;
    RETURN v_cote;
END $$;

COMMIT;
