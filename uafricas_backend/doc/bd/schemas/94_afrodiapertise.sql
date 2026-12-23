-- ============================================================================
-- 94 : Afrodiapertise (maquette de l'équipe design, `Bouillons/diapertise-a-envoyer.zip`)
-- ============================================================================
--
-- Une seule page, /afrodiapertise, réunit Diapertise (les experts), Sabbafrica
-- (les congés sabbatiques) et des offres d'emploi. Routes `/api/afrodiapertise`
-- (`handlers/afrodiapertise.rs`). Les tables actuelles restent la source :
--
--   iam.expertise          la fiche d'un expert (gagne les champs de la page)
--   exchange.programme     un congé sabbatique (gagne les champs de la page)
--
-- et la page ajoute :
--
--   exchange.pays_page          les 54 noms de pays de la page, par code ISO2
--   exchange.offre_emploi       une offre d'emploi, publiée après vérification
--   exchange.proposition        candidature à une annonce, ou message à un expert
--   exchange.commentaire_fiche  commentaires, quand l'auteur de la fiche les autorise
--   exchange.garde              annonces mises de côté
--   exchange.signalement_fiche  signalements vers la modération
--
-- Les « J'aime » vont dans `social.reaction` (migration 82), comme ceux du fil :
-- un expert y est le type `profil`, un congé `programme_sabbatique`, une offre
-- d'emploi le nouveau type `offre_emploi`.
--
-- Additive et rejouable. À appliquer AVANT le déploiement. Les trois `ADD VALUE`
-- sont hors de la transaction : une valeur ajoutée à un type énuméré ne peut
-- pas servir dans la transaction qui l'ajoute.
-- ============================================================================

-- Les 36 domaines de la page (les 9 actuels en font partie).
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'ia';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'pharmacie';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'recherche';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'energie';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'espace';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'mines';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'industrie';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'droit';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'climat';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'telecoms';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'eau';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'transport';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'villes';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'commerce';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'agroalimentaire';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'localites';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'dechets';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'peche';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'elevage';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'culture';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'formation';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'entreprises';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'mobilite';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'habitat';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'tourisme';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'textile';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'secours';
ALTER TYPE iam.domaine_expertise ADD VALUE IF NOT EXISTS 'paix';
-- « À la retraite », proposé par la page.
ALTER TYPE iam.situation_professionnelle ADD VALUE IF NOT EXISTS 'retraite';
-- « À corriger » : un congé renvoyé à son auteur par l'équipe.
ALTER TYPE exchange.etat_programme ADD VALUE IF NOT EXISTS 'refuse';

BEGIN;

-- ── Les noms de pays de la page ─────────────────────────────────────────────
-- La page écrit « Côte d’Ivoire », « RD Congo », « Centrafrique »… Le site écrit
-- autrement. Cette table traduit dans les deux sens, par le code ISO2.
CREATE TABLE IF NOT EXISTS exchange.pays_page (
    code_iso2 CHAR(2)     PRIMARY KEY,
    nom       VARCHAR(80) NOT NULL UNIQUE
);

INSERT INTO exchange.pays_page (code_iso2, nom) VALUES
    ('za', 'Afrique du Sud'), ('dz', 'Algérie'), ('ao', 'Angola'), ('bj', 'Bénin'), ('bw', 'Botswana'),
    ('bf', 'Burkina Faso'), ('bi', 'Burundi'), ('cm', 'Cameroun'), ('cv', 'Cap-Vert'), ('cf', 'Centrafrique'),
    ('km', 'Comores'), ('cg', 'Congo'), ('ci', 'Côte d’Ivoire'), ('dj', 'Djibouti'), ('eg', 'Égypte'),
    ('er', 'Érythrée'), ('sz', 'Eswatini'), ('et', 'Éthiopie'), ('ga', 'Gabon'), ('gm', 'Gambie'),
    ('gh', 'Ghana'), ('gn', 'Guinée'), ('gq', 'Guinée équatoriale'), ('gw', 'Guinée-Bissau'), ('ke', 'Kenya'),
    ('ls', 'Lesotho'), ('lr', 'Liberia'), ('ly', 'Libye'), ('mg', 'Madagascar'), ('mw', 'Malawi'),
    ('ml', 'Mali'), ('ma', 'Maroc'), ('mu', 'Maurice'), ('mr', 'Mauritanie'), ('mz', 'Mozambique'),
    ('na', 'Namibie'), ('ne', 'Niger'), ('ng', 'Nigeria'), ('ug', 'Ouganda'), ('cd', 'RD Congo'),
    ('rw', 'Rwanda'), ('st', 'Sao Tomé-et-Principe'), ('sn', 'Sénégal'), ('sc', 'Seychelles'), ('sl', 'Sierra Leone'),
    ('so', 'Somalie'), ('sd', 'Soudan'), ('ss', 'Soudan du Sud'), ('tz', 'Tanzanie'), ('td', 'Tchad'),
    ('tg', 'Togo'), ('tn', 'Tunisie'), ('zm', 'Zambie'), ('zw', 'Zimbabwe')
ON CONFLICT (code_iso2) DO UPDATE SET nom = EXCLUDED.nom;

-- Nom comparable : sans accents, sans casse, apostrophes et tirets confondus.
CREATE OR REPLACE FUNCTION exchange.cle_nom_pays(t TEXT) RETURNS TEXT
LANGUAGE sql IMMUTABLE AS $$
    SELECT lower(translate(btrim(coalesce(t, '')),
        '’''-ÀÁÂÃÄÅàáâãäåÇçÈÉÊËèéêëÌÍÎÏìíîïÑñÒÓÔÕÖòóôõöÙÚÛÜùúûüÝýÿ',
        '   AAAAAAaaaaaaCcEEEEeeeeIIIIiiiiNnOOOOOoooooUUUUuuuuYyy'))
$$;

-- Le pays du site qui porte ce nom (nom de la page ou nom du site), ou NULL.
CREATE OR REPLACE FUNCTION exchange.pays_id_de_nom(t TEXT) RETURNS UUID
LANGUAGE sql STABLE AS $$
    SELECT p.id FROM shared.pays p
     WHERE lower(p.code_iso2) = (SELECT pp.code_iso2 FROM exchange.pays_page pp
                                  WHERE exchange.cle_nom_pays(pp.nom) = exchange.cle_nom_pays(t))
        OR exchange.cle_nom_pays(p.nom) = exchange.cle_nom_pays(t)
     ORDER BY (lower(p.code_iso2) = (SELECT pp.code_iso2 FROM exchange.pays_page pp
                                      WHERE exchange.cle_nom_pays(pp.nom) = exchange.cle_nom_pays(t))) DESC NULLS LAST
     LIMIT 1
$$;

-- Le nom qu'affiche la page pour un pays du site.
CREATE OR REPLACE FUNCTION exchange.nom_pays_page(pays UUID) RETURNS TEXT
LANGUAGE sql STABLE AS $$
    SELECT COALESCE(pp.nom, p.nom) FROM shared.pays p
      LEFT JOIN exchange.pays_page pp ON pp.code_iso2 = lower(p.code_iso2)
     WHERE p.id = pays
$$;

-- ── La fiche d'un expert ────────────────────────────────────────────────────
-- Les pays de résidence, d'origine et de naissance sont gardés tels que la page
-- les écrit (une ville de Guadeloupe n'a pas de pays dans `shared.pays`) ; le
-- compte du membre reçoit en plus les identifiants quand ils existent.
ALTER TABLE iam.expertise
    ADD COLUMN IF NOT EXISTS metier             VARCHAR(120),
    ADD COLUMN IF NOT EXISTS lien               VARCHAR(20),
    ADD COLUMN IF NOT EXISTS residence          VARCHAR(80),
    ADD COLUMN IF NOT EXISTS ville              VARCHAR(120),
    ADD COLUMN IF NOT EXISTS origine            VARCHAR(80),
    ADD COLUMN IF NOT EXISTS naissance          VARCHAR(80),
    ADD COLUMN IF NOT EXISTS langues            TEXT[]  NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS temps              TEXT[]  NOT NULL DEFAULT '{}',
    -- Les pays d'Afrique où la personne veut aider (noms de la page).
    ADD COLUMN IF NOT EXISTS pays_aide          TEXT[]  NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS cadres             TEXT[]  NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS phrase             VARCHAR(240),
    -- Photo de la fiche (264 × 264, réencodée) ; sinon celle du compte.
    ADD COLUMN IF NOT EXISTS photo_url          VARCHAR(500),
    ADD COLUMN IF NOT EXISTS commentable        BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS charte_acceptee_at TIMESTAMPTZ;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_expertise_lien_page') THEN
        ALTER TABLE iam.expertise ADD CONSTRAINT ck_expertise_lien_page
            CHECK (lien IS NULL OR lien IN ('diaspora', 'afrodescendant', 'continent', 'ami'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_expertise_temps') THEN
        ALTER TABLE iam.expertise ADD CONSTRAINT ck_expertise_temps
            CHECK (temps <@ ARRAY['heure', 'jours', 'mois', 'long']::TEXT[]);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_expertise_cadres') THEN
        ALTER TABLE iam.expertise ADD CONSTRAINT ck_expertise_cadres
            CHECK (cadres <@ ARRAY['volontariat', 'mission', 'travail']::TEXT[]);
    END IF;
END $$;

-- ── Un congé sabbatique ─────────────────────────────────────────────────────
ALTER TABLE exchange.programme
    -- Code de la page (`ia`, `sante`…) : `domaine_id` vise un autre référentiel.
    ADD COLUMN IF NOT EXISTS domaine_code           VARCHAR(40),
    ADD COLUMN IF NOT EXISTS effet                  TEXT,
    ADD COLUMN IF NOT EXISTS structure              VARCHAR(200),
    ADD COLUMN IF NOT EXISTS langues                TEXT[]  NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS cadre                  VARCHAR(20),
    ADD COLUMN IF NOT EXISTS ouvert                 VARCHAR(20),
    ADD COLUMN IF NOT EXISTS urgent                 BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS commentable            BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS motif_refus            TEXT,
    ADD COLUMN IF NOT EXISTS charte_acceptee_at     TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS honnetete_certifiee_at TIMESTAMPTZ;

-- Dernier jour d'un congé : la date de fin si elle est connue, sinon le début
-- plus la durée (mêmes jours que `DUREES` de la page).
CREATE OR REPLACE FUNCTION exchange.fin_programme(debut DATE, fin DATE, duree TEXT) RETURNS DATE
LANGUAGE sql IMMUTABLE AS $$
    SELECT COALESCE(fin, debut + (CASE duree
        WHEN '1_semaine' THEN 7 WHEN '2_semaines' THEN 14 WHEN '3_semaines' THEN 21
        WHEN '1_mois' THEN 30 WHEN '6_semaines' THEN 42 WHEN '2_mois' THEN 61
        WHEN '3_mois' THEN 91 WHEN '6_mois' THEN 182 WHEN '1_an' THEN 365 ELSE 30 END) - 1)
$$;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_programme_ouvert') THEN
        ALTER TABLE exchange.programme ADD CONSTRAINT ck_programme_ouvert
            CHECK (ouvert IS NULL OR ouvert IN ('tous', 'interafricain', 'hors_afrique'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_programme_cadre') THEN
        ALTER TABLE exchange.programme ADD CONSTRAINT ck_programme_cadre
            CHECK (cadre IS NULL OR cadre IN ('volontariat', 'mission', 'travail'));
    END IF;
END $$;

-- ── Une offre d'emploi ──────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS exchange.offre_emploi (
    id                     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    titre                  VARCHAR(160) NOT NULL CHECK (char_length(btrim(titre)) >= 8),
    texte                  TEXT         NOT NULL CHECK (char_length(btrim(texte)) >= 20),
    effet                  TEXT,
    structure              VARCHAR(200) NOT NULL CHECK (btrim(structure) <> ''),
    type_structure         VARCHAR(20)  NOT NULL
                           CHECK (type_structure IN ('association', 'entreprise', 'service_public')),
    pays_id                UUID         NOT NULL REFERENCES shared.pays(id),
    ville                  VARCHAR(120) NOT NULL CHECK (btrim(ville) <> ''),
    domaine                VARCHAR(40)  NOT NULL,
    domaine_autre          VARCHAR(120),
    langues                TEXT[]       NOT NULL DEFAULT '{}',
    contrat                VARCHAR(20)  NOT NULL CHECK (contrat IN ('cdi', 'cdd', 'partiel', 'consultance')),
    niveau                 VARCHAR(20)  NOT NULL CHECK (niveau IN ('debutant', 'deux', 'cinq', 'dix')),
    lieu                   VARCHAR(20)  NOT NULL CHECK (lieu IN ('distance', 'place', 'mixte')),
    -- Déduits du contrat par le serveur (`CONTRATS` de la page).
    temps                  VARCHAR(10)  NOT NULL CHECK (temps IN ('jours', 'long')),
    cadre                  VARCHAR(20)  NOT NULL CHECK (cadre IN ('mission', 'travail')),
    salaire                VARCHAR(120) NOT NULL CHECK (btrim(salaire) <> ''),
    date_limite            DATE         NOT NULL,
    urgent                 BOOLEAN      NOT NULL DEFAULT FALSE,
    commentable            BOOLEAN      NOT NULL DEFAULT FALSE,
    statut                 VARCHAR(10)  NOT NULL DEFAULT 'attente'
                           CHECK (statut IN ('attente', 'publie', 'refuse')),
    motif_refus            TEXT,
    cree_par               UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    retenu_id              UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    retenu_at              TIMESTAMPTZ,
    valide_par             UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    valide_at              TIMESTAMPTZ,
    -- Trace de l'engagement anti-arnaque (« Je certifie… ») et de la charte.
    charte_acceptee_at     TIMESTAMPTZ  NOT NULL,
    honnetete_certifiee_at TIMESTAMPTZ  NOT NULL,
    created_at             TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at             TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at             TIMESTAMPTZ,
    CONSTRAINT ck_offre_domaine_autre CHECK (domaine <> 'autre' OR btrim(coalesce(domaine_autre, '')) <> '')
);

CREATE INDEX IF NOT EXISTS idx_offre_emploi_statut ON exchange.offre_emploi (statut) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_offre_emploi_auteur ON exchange.offre_emploi (cree_par) WHERE deleted_at IS NULL;

-- ── Candidatures et messages ────────────────────────────────────────────────
-- Une proposition vise UNE annonce (offre d'emploi ou congé) ou UN expert.
-- Son message ouvre aussi une conversation de la messagerie, pour qu'on puisse
-- se répondre. L'étape (envoyée, acceptée, en cours, terminée) se calcule à la
-- lecture : retenue, puis les dates du congé.
CREATE TABLE IF NOT EXISTS exchange.proposition (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    auteur_id       UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    offre_id        UUID         REFERENCES exchange.offre_emploi(id) ON DELETE CASCADE,
    programme_id    UUID         REFERENCES exchange.programme(id) ON DELETE CASCADE,
    expertise_id    UUID         REFERENCES iam.expertise(id) ON DELETE CASCADE,
    message         TEXT         NOT NULL CHECK (char_length(btrim(message)) BETWEEN 10 AND 2000),
    -- Congé seulement : la situation de la personne et là où elle vit.
    situation       VARCHAR(40),
    vit             VARCHAR(20)  CHECK (vit IS NULL OR vit IN ('interafricain', 'hors_afrique')),
    statut          VARCHAR(10)  NOT NULL DEFAULT 'envoyee'
                    CHECK (statut IN ('envoyee', 'retenue', 'ecartee')),
    retenue_at      TIMESTAMPTZ,
    bilan_fait      TEXT,
    bilan_reste     TEXT,
    bilan_at        TIMESTAMPTZ,
    conversation_id UUID,
    -- Candidature reprise de l'ancienne page Sabbafrica (une seule fois).
    candidature_id  UUID         UNIQUE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_proposition_une_cible CHECK (num_nonnulls(offre_id, programme_id, expertise_id) = 1)
);

-- Une seule proposition par membre et par fiche.
CREATE UNIQUE INDEX IF NOT EXISTS uq_proposition_offre
    ON exchange.proposition (auteur_id, offre_id) WHERE offre_id IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_proposition_programme
    ON exchange.proposition (auteur_id, programme_id) WHERE programme_id IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_proposition_expertise
    ON exchange.proposition (auteur_id, expertise_id) WHERE expertise_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_proposition_auteur ON exchange.proposition (auteur_id);

-- Les candidatures de l'ancienne page deviennent des propositions (rejouable).
INSERT INTO exchange.proposition
    (auteur_id, programme_id, message, statut, retenue_at, candidature_id, created_at, updated_at)
SELECT c.candidat_id, c.programme_id,
       LEFT(CASE WHEN char_length(btrim(coalesce(c.lettre_motivation, ''))) >= 10
                 THEN btrim(c.lettre_motivation)
                 ELSE 'Candidature envoyée depuis l’ancienne page Sabbafrica.' END, 2000),
       CASE c.statut::text WHEN 'acceptee' THEN 'retenue' WHEN 'refusee' THEN 'ecartee' ELSE 'envoyee' END,
       CASE WHEN c.statut::text = 'acceptee' THEN c.updated_at END,
       c.id, c.created_at, c.updated_at
  FROM exchange.candidature c
  JOIN iam.utilisateur u ON u.id = c.candidat_id
 WHERE c.statut::text <> 'retiree'
ON CONFLICT DO NOTHING;

-- ── Commentaires ────────────────────────────────────────────────────────────
-- `genre` : expert (fiche `iam.expertise`), emploi (`offre_emploi`), conge (`programme`).
CREATE TABLE IF NOT EXISTS exchange.commentaire_fiche (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    genre      VARCHAR(10)  NOT NULL CHECK (genre IN ('expert', 'emploi', 'conge')),
    fiche_id   UUID         NOT NULL,
    auteur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte      VARCHAR(240) NOT NULL CHECK (btrim(texte) <> ''),
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_commentaire_fiche ON exchange.commentaire_fiche (fiche_id) WHERE deleted_at IS NULL;

-- ── Annonces mises de côté ──────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS exchange.garde (
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    fiche_id   UUID        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, fiche_id)
);

-- ── Signalements ────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS exchange.signalement_fiche (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    genre      VARCHAR(12)  NOT NULL CHECK (genre IN ('besoin', 'expert', 'commentaire')),
    fiche_id   UUID         NOT NULL,
    auteur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    raison     VARCHAR(80)  NOT NULL CHECK (btrim(raison) <> ''),
    texte      VARCHAR(1000),
    etat       VARCHAR(10)  NOT NULL DEFAULT 'nouveau' CHECK (etat IN ('nouveau', 'traite')),
    created_at TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_signalement_fiche UNIQUE (genre, fiche_id, auteur_id)
);
CREATE INDEX IF NOT EXISTS idx_signalement_fiche_etat ON exchange.signalement_fiche (etat, created_at);

-- ── Les « J'aime » d'une offre d'emploi ─────────────────────────────────────
ALTER TABLE social.reaction DROP CONSTRAINT IF EXISTS ck_reaction_type_objet;
ALTER TABLE social.reaction ADD CONSTRAINT ck_reaction_type_objet CHECK (type_objet IN (
    'codimoi', 'factcheck', 'ideaforces', 'goodhabits',
    'fiche_pays', 'site_touristique', 'recette_culinaire', 'personnalite_connue', 'secteur_developpement',
    'profil', 'video',
    'chaine_tv', 'station_radio', 'emission_tele', 'emission_radio', 'episode_tele', 'episode_radio',
    'salle_afrolang', 'mot_lexique', 'avis_recherche', 'annonce', 'programme_sabbatique',
    'evenement', 'decouverte', 'publication', 'africanite', 'offre_emploi'
));

COMMIT;
