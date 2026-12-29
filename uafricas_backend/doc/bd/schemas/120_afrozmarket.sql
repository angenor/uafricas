-- ============================================================================
-- 120 : AfroZmarket v2 (Bouillons/afrozmarket-v2)
-- ----------------------------------------------------------------------------
-- Additive et rejouable. Rien n'est supprimé, aucune annonce ne change de type.
--   * annonces : la route (départ, arrivée), la quantité et le prix en mots ;
--   * comptes du marché : trois niveaux (gris, orange, vert), suspension à cinq
--     signalements, vérification par un tiers agréé dans le pays ;
--   * annuaire : neuf métiers de plus, trajets, zone de travail ;
--   * échange suivi, camions partagés, route du mois, prix relevés, données ;
--   * opérateurs de paiement validés, état des routes, desk, question du jour ;
--   * importations venues du reste du monde, à côté des africaines (64).
-- Suppose les migrations 05, 56, 62, 63, 64, 67 et 69.
-- ============================================================================

BEGIN;

-- ── Annonces ───────────────────────────────────────────────────────────────
ALTER TABLE marketplace.annonce
    ADD COLUMN IF NOT EXISTS pays_origine_id      UUID REFERENCES shared.pays(id),
    ADD COLUMN IF NOT EXISTS pays_destination_id  UUID REFERENCES shared.pays(id),
    ADD COLUMN IF NOT EXISTS quantite_texte       VARCHAR(60),
    ADD COLUMN IF NOT EXISTS prix_texte           VARCHAR(40),
    ADD COLUMN IF NOT EXISTS produit_libre        VARCHAR(40),
    ADD COLUMN IF NOT EXISTS nom_affiche          VARCHAR(80),
    -- Masquée par la suspension du compte : seules celles-là reviennent avec lui.
    ADD COLUMN IF NOT EXISTS suspendue_avec_compte BOOLEAN NOT NULL DEFAULT FALSE;

CREATE INDEX IF NOT EXISTS idx_annonce_route
    ON marketplace.annonce (pays_origine_id, pays_destination_id) WHERE deleted_at IS NULL;

-- Le genre d'une annonce pour les membres, déduit des colonnes d'origine : une
-- annonce d'avant garde donc son type.
CREATE OR REPLACE FUNCTION marketplace.genre_annonce(p_type TEXT, p_sens TEXT)
RETURNS TEXT LANGUAGE sql IMMUTABLE AS $$
    SELECT CASE
        WHEN p_type IN ('opportunite_investissement', 'opportunite', 'association') THEN 'investit'
        WHEN p_type = 'troc' THEN 'troc'
        WHEN p_type = 'don'  THEN 'don'
        WHEN p_sens = 'demande' THEN 'cherche'
        ELSE 'vend' END
$$;

-- ── Comptes du marché ──────────────────────────────────────────────────────
-- Un seul compte AfricanS : cette table ne porte que ce qui est propre au marché.
CREATE TABLE IF NOT EXISTS marketplace.reglage (
    id            BOOLEAN      PRIMARY KEY DEFAULT TRUE CHECK (id),
    -- Vrai quand une passerelle SMS est branchée (posé au démarrage du serveur).
    sms_actif     BOOLEAN      NOT NULL DEFAULT FALSE,
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
INSERT INTO marketplace.reglage (id) VALUES (TRUE) ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS marketplace.compte_membre (
    utilisateur_id       UUID         PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    type_compte          VARCHAR(4)   NOT NULL DEFAULT 'part',
    nom_affiche          VARCHAR(80),
    -- Le numéro confirmé par code : s'il change dans le profil, il est à refaire.
    telephone_confirme   VARCHAR(20),
    telephone_confirme_le TIMESTAMPTZ,
    etat                 VARCHAR(8)   NOT NULL DEFAULT 'actif',
    suspendu_le          TIMESTAMPTZ,
    reponse              TEXT,
    decide_par           UUID         REFERENCES iam.utilisateur(id),
    decide_le            TIMESTAMPTZ,
    son                  BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_compte_type CHECK (type_compte IN ('part', 'com', 'adm', 'ass')),
    CONSTRAINT ck_compte_etat CHECK (etat IN ('actif', 'suspendu', 'exclu')),
    CONSTRAINT ck_compte_suspendu CHECK ((etat = 'actif') OR suspendu_le IS NOT NULL)
);

CREATE TABLE IF NOT EXISTS marketplace.code_telephone (
    utilisateur_id  UUID         PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    telephone       VARCHAR(20)  NOT NULL,
    code_hache      VARCHAR(64)  NOT NULL,
    expire_le       TIMESTAMPTZ  NOT NULL,
    essais          SMALLINT     NOT NULL DEFAULT 0,
    envois          SMALLINT     NOT NULL DEFAULT 1,
    jour            DATE         NOT NULL DEFAULT CURRENT_DATE
);

-- Les tiers agréés, pays par pays : chambre, mairie, police, modérateur.
CREATE TABLE IF NOT EXISTS marketplace.verificateur (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id),
    pays_id         UUID         NOT NULL REFERENCES shared.pays(id),
    genre           VARCHAR(4)   NOT NULL,
    organisme       VARCHAR(120) NOT NULL,
    agree_par       UUID         NOT NULL REFERENCES iam.utilisateur(id),
    agree_le        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    retire_le       TIMESTAMPTZ,
    CONSTRAINT ck_verificateur_genre CHECK (genre IN ('cham', 'mair', 'poli', 'mode')),
    CONSTRAINT ck_verificateur_organisme CHECK (btrim(organisme) <> '')
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_verificateur_actif
    ON marketplace.verificateur (utilisateur_id, pays_id) WHERE retire_le IS NULL;

-- Un dossier : AUCUNE copie de pièce, seulement sa nature et quatre caractères.
CREATE SEQUENCE IF NOT EXISTS marketplace.verification_numero START 1001;
CREATE TABLE IF NOT EXISTS marketplace.verification (
    id               UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    numero           VARCHAR(16)  NOT NULL UNIQUE,
    utilisateur_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    type_compte      VARCHAR(4)   NOT NULL,
    nom              VARCHAR(160) NOT NULL,
    pays_id          UUID         NOT NULL REFERENCES shared.pays(id),
    verificateur_id  UUID         NOT NULL REFERENCES marketplace.verificateur(id),
    etat             VARCHAR(9)   NOT NULL DEFAULT 'demandee',
    piece            VARCHAR(60),
    quatre           VARCHAR(4),
    mode             VARCHAR(8),
    sans_lien        BOOLEAN      NOT NULL DEFAULT FALSE,
    signe_le         TIMESTAMPTZ,
    valide_jusque    TIMESTAMPTZ,
    motif_refus      VARCHAR(300),
    -- Un dossier sur vingt est relu par une deuxième personne.
    second_requis    BOOLEAN      NOT NULL DEFAULT FALSE,
    second_par       UUID         REFERENCES iam.utilisateur(id),
    second_le        TIMESTAMPTZ,
    second_avis      VARCHAR(8),
    created_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_verification_type CHECK (type_compte IN ('part', 'com', 'adm', 'ass')),
    CONSTRAINT ck_verification_etat CHECK (etat IN ('demandee', 'acceptee', 'refusee', 'annulee', 'retiree')),
    CONSTRAINT ck_verification_quatre CHECK (quatre IS NULL OR quatre ~ '^[A-Z0-9]{4}$'),
    CONSTRAINT ck_verification_mode CHECK (mode IS NULL OR mode IN ('personne', 'visio')),
    CONSTRAINT ck_verification_preuve CHECK (etat <> 'acceptee' OR
        (piece IS NOT NULL AND quatre IS NOT NULL AND mode IS NOT NULL AND sans_lien
         AND signe_le IS NOT NULL AND valide_jusque IS NOT NULL)),
    CONSTRAINT ck_verification_refus CHECK (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_verification_second CHECK (second_avis IS NULL OR
        (second_avis IN ('conforme', 'a_revoir') AND second_par IS NOT NULL AND second_le IS NOT NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_verification_en_cours
    ON marketplace.verification (utilisateur_id) WHERE etat = 'demandee';
CREATE INDEX IF NOT EXISTS idx_verification_membre ON marketplace.verification (utilisateur_id, etat);
CREATE INDEX IF NOT EXISTS idx_verification_tiers ON marketplace.verification (verificateur_id, etat);

-- LA règle du niveau : 0 gris, 1 orange (courriel et téléphone), 2 vert (vu avec
-- ses papiers, ou pièce d'identité contrôlée par l'équipe, migration 69).
-- Sans passerelle SMS, le téléphone est seulement déclaré.
CREATE OR REPLACE FUNCTION marketplace.niveau_compte(p_membre UUID)
RETURNS SMALLINT LANGUAGE sql STABLE AS $$
    SELECT CASE
        WHEN EXISTS (SELECT 1 FROM marketplace.compte_membre c WHERE c.utilisateur_id = p_membre AND c.etat <> 'actif') THEN 0
        WHEN u.documents_verifie OR EXISTS (
            SELECT 1 FROM marketplace.verification v
             WHERE v.utilisateur_id = u.id AND v.etat = 'acceptee' AND v.valide_jusque > NOW()) THEN 2
        WHEN u.email_verifie AND CASE WHEN (SELECT r.sms_actif FROM marketplace.reglage r)
            THEN EXISTS (SELECT 1 FROM marketplace.compte_membre c
                          WHERE c.utilisateur_id = u.id
                            AND c.telephone_confirme = regexp_replace(coalesce(u.telephone, ''), '\D', '', 'g'))
            ELSE length(regexp_replace(coalesce(u.telephone, ''), '\D', '', 'g')) BETWEEN 8 AND 15 END THEN 1
        ELSE 0 END::SMALLINT
      FROM iam.utilisateur u WHERE u.id = p_membre
$$;

-- Ce qui a été vérifié : le type du dossier en cours de validité, sinon l'identité.
CREATE OR REPLACE FUNCTION marketplace.type_verifie(p_membre UUID)
RETURNS TEXT LANGUAGE sql STABLE AS $$
    SELECT COALESCE((SELECT v.type_compte FROM marketplace.verification v
                      WHERE v.utilisateur_id = p_membre AND v.etat = 'acceptee' AND v.valide_jusque > NOW()
                      ORDER BY v.signe_le DESC LIMIT 1), 'part')
$$;

-- Administration vérifiée du pays : sa parole suffit pour une route ou une donnée.
CREATE OR REPLACE FUNCTION marketplace.est_officiel(p_membre UUID, p_pays UUID[])
RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT marketplace.niveau_compte(p_membre) = 2 AND EXISTS (
        SELECT 1 FROM marketplace.verification v
         WHERE v.utilisateur_id = p_membre AND v.type_compte = 'adm' AND v.etat = 'acceptee'
           AND v.valide_jusque > NOW() AND v.pays_id = ANY(p_pays))
$$;

CREATE TABLE IF NOT EXISTS marketplace.signalement_membre (
    signaleur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    signale_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif         VARCHAR(12)  NOT NULL,
    annonce_id    UUID         REFERENCES marketplace.annonce(id) ON DELETE SET NULL,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    -- Écarté par l'équipe quand elle rétablit le compte : il ne compte plus.
    ecarte_le     TIMESTAMPTZ,
    PRIMARY KEY (signaleur_id, signale_id),
    CONSTRAINT ck_signalement_soi CHECK (signaleur_id <> signale_id),
    CONSTRAINT ck_signalement_motif CHECK (motif IN ('arnaque', 'faux_profil', 'imposteur', 'interdit', 'blessant', 'autre'))
);
CREATE INDEX IF NOT EXISTS idx_signalement_membre ON marketplace.signalement_membre (signale_id) WHERE ecarte_le IS NULL;

-- ── Annuaire ───────────────────────────────────────────────────────────────
ALTER TABLE marketplace.acteur_zlecaf
    ADD COLUMN IF NOT EXISTS metier_libre    VARCHAR(40),
    ADD COLUMN IF NOT EXISTS licence         VARCHAR(40),
    ADD COLUMN IF NOT EXISTS zone            VARCHAR(8)  NOT NULL DEFAULT 'pays',
    ADD COLUMN IF NOT EXISTS union_code      VARCHAR(8),
    ADD COLUMN IF NOT EXISTS modes           TEXT[]      NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS produits_libres TEXT[]      NOT NULL DEFAULT '{}';

-- Une fiche relevée par l'équipe peut n'avoir que sa source officielle.
ALTER TABLE marketplace.acteur_zlecaf DROP CONSTRAINT IF EXISTS ck_acteur_contact;
ALTER TABLE marketplace.acteur_zlecaf ADD CONSTRAINT ck_acteur_contact
    CHECK (telephone IS NOT NULL OR email IS NOT NULL OR site_web IS NOT NULL OR (origine = 'publique' AND source_url IS NOT NULL));
ALTER TABLE marketplace.acteur_zlecaf DROP CONSTRAINT IF EXISTS ck_acteur_type;
ALTER TABLE marketplace.acteur_zlecaf ADD CONSTRAINT ck_acteur_type CHECK (type_acteur IN
    ('autorite_commerce', 'chambre_commerce', 'organisme_filiere', 'normes_controle',
     'vendeur', 'transporteur', 'transitaire',
     'douane', 'sante_vegetale', 'promotion_export', 'paiement_assurance', 'juriste_interprete',
     'acheteur', 'entrepot', 'port_chargeur', 'autre_metier'));
ALTER TABLE marketplace.acteur_zlecaf DROP CONSTRAINT IF EXISTS ck_acteur_zone;
ALTER TABLE marketplace.acteur_zlecaf ADD CONSTRAINT ck_acteur_zone CHECK (
    zone IN ('pays', 'region', 'afrique') AND ((zone = 'region') = (union_code IS NOT NULL))
    AND (union_code IS NULL OR union_code IN ('CEDEAO', 'UEMOA', 'CEMAC', 'EAC', 'SADC', 'COMESA', 'SACU')));
ALTER TABLE marketplace.acteur_zlecaf DROP CONSTRAINT IF EXISTS ck_acteur_modes;
ALTER TABLE marketplace.acteur_zlecaf ADD CONSTRAINT ck_acteur_modes CHECK (
    modes <@ ARRAY['route', 'mer', 'air', 'froid']::TEXT[]);
ALTER TABLE marketplace.acteur_zlecaf DROP CONSTRAINT IF EXISTS ck_acteur_metier;
ALTER TABLE marketplace.acteur_zlecaf ADD CONSTRAINT ck_acteur_metier CHECK (
    type_acteur <> 'autre_metier' OR btrim(coalesce(metier_libre, '')) <> '');

CREATE TABLE IF NOT EXISTS marketplace.acteur_route (
    acteur_id  UUID NOT NULL REFERENCES marketplace.acteur_zlecaf(id) ON DELETE CASCADE,
    de_id      UUID NOT NULL REFERENCES shared.pays(id),
    vers_id    UUID NOT NULL REFERENCES shared.pays(id),
    PRIMARY KEY (acteur_id, de_id, vers_id),
    CONSTRAINT ck_acteur_route CHECK (de_id <> vers_id)
);
CREATE INDEX IF NOT EXISTS idx_acteur_route ON marketplace.acteur_route (de_id, vers_id);

-- ── Routes : suivies, et leur état ─────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.suivi_route (
    utilisateur_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    de_id           UUID        NOT NULL REFERENCES shared.pays(id),
    vers_id         UUID        NOT NULL REFERENCES shared.pays(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, de_id, vers_id),
    CONSTRAINT ck_suivi_route CHECK (de_id <> vers_id)
);
CREATE INDEX IF NOT EXISTS idx_suivi_route ON marketplace.suivi_route (de_id, vers_id);

-- `cle` : les deux ISO2 en minuscules, dans l'ordre alphabétique (« dz-ma »).
CREATE TABLE IF NOT EXISTS marketplace.route_presse (
    cle         VARCHAR(5)    PRIMARY KEY CHECK (cle ~ '^[a-z]{2}-[a-z]{2}$' AND left(cle, 2) < right(cle, 2)),
    etat        VARCHAR(8)    NOT NULL CHECK (etat IN ('ouverte', 'lente', 'fermee')),
    texte       VARCHAR(200)  NOT NULL,
    source_url  VARCHAR(500)  NOT NULL CHECK (source_url ~ '^https?://'),
    releve_le   DATE          NOT NULL
);
CREATE TABLE IF NOT EXISTS marketplace.avis_route (
    cle             VARCHAR(5)    NOT NULL CHECK (cle ~ '^[a-z]{2}-[a-z]{2}$' AND left(cle, 2) < right(cle, 2)),
    utilisateur_id  UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    etat            VARCHAR(8)    NOT NULL CHECK (etat IN ('ouverte', 'lente', 'fermee')),
    texte           VARCHAR(160),
    source_url      VARCHAR(300)  CHECK (source_url ~ '^https?://'),
    officiel        BOOLEAN       NOT NULL DEFAULT FALSE,
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    PRIMARY KEY (cle, utilisateur_id)
);

-- ── Mener un échange, à deux ───────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.echange (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    annonce_id     UUID         REFERENCES marketplace.annonce(id) ON DELETE SET NULL,
    filiere_id     UUID         REFERENCES marketplace.filiere(id) ON DELETE SET NULL,
    produit        VARCHAR(100) NOT NULL,
    de_id          UUID         REFERENCES shared.pays(id),
    vers_id        UUID         REFERENCES shared.pays(id),
    vendeur_id     UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    acheteur_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    -- 1 message, 2 échantillon, 3 accord écrit, 4 départ, 5 arrivée.
    etape          SMALLINT     NOT NULL DEFAULT 1,
    accord         VARCHAR(400),
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    termine_le     TIMESTAMPTZ,
    retire_par     UUID         REFERENCES iam.utilisateur(id),
    retire_le      TIMESTAMPTZ,
    CONSTRAINT ck_echange_deux CHECK (vendeur_id <> acheteur_id),
    CONSTRAINT ck_echange_etape CHECK (etape BETWEEN 1 AND 5),
    CONSTRAINT ck_echange_fin CHECK ((etape = 5) = (termine_le IS NOT NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_echange_annonce
    ON marketplace.echange (annonce_id, vendeur_id, acheteur_id) WHERE annonce_id IS NOT NULL AND retire_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_echange_vendeur  ON marketplace.echange (vendeur_id);
CREATE INDEX IF NOT EXISTS idx_echange_acheteur ON marketplace.echange (acheteur_id);

-- Une étape n'est faite que quand LES DEUX l'ont dit.
CREATE TABLE IF NOT EXISTS marketplace.echange_accord (
    echange_id      UUID        NOT NULL REFERENCES marketplace.echange(id) ON DELETE CASCADE,
    etape           SMALLINT    NOT NULL CHECK (etape BETWEEN 2 AND 5),
    utilisateur_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (echange_id, etape, utilisateur_id)
);

-- ── Remplir un camion ──────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.groupe (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    filiere_id   UUID          REFERENCES marketplace.filiere(id) ON DELETE SET NULL,
    produit      VARCHAR(100)  NOT NULL,
    de_id        UUID          NOT NULL REFERENCES shared.pays(id),
    vers_id      UUID          NOT NULL REFERENCES shared.pays(id),
    ville        VARCHAR(80)   NOT NULL,
    capacite     NUMERIC(6,1)  NOT NULL CHECK (capacite BETWEEN 1 AND 1000),
    depart       DATE,
    cree_par     UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    ferme_le     TIMESTAMPTZ,
    created_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS marketplace.groupe_part (
    groupe_id       UUID          NOT NULL REFERENCES marketplace.groupe(id) ON DELETE CASCADE,
    utilisateur_id  UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    tonnes          NUMERIC(6,1)  NOT NULL CHECK (tonnes > 0),
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    PRIMARY KEY (groupe_id, utilisateur_id)
);

-- ── La route du mois ───────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.route_mois (
    mois           DATE          PRIMARY KEY CHECK (extract(day FROM mois) = 1),
    de_id          UUID          NOT NULL REFERENCES shared.pays(id),
    vers_id        UUID          NOT NULL REFERENCES shared.pays(id),
    filiere_id     UUID          NOT NULL REFERENCES marketplace.filiere(id)
);
CREATE TABLE IF NOT EXISTS marketplace.route_mois_role (
    mois            DATE         NOT NULL REFERENCES marketplace.route_mois(mois) ON DELETE CASCADE,
    role            VARCHAR(4)   NOT NULL CHECK (role IN ('vend', 'ach', 'tra', 'tri', 'lan')),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (mois, role),
    UNIQUE (mois, utilisateur_id)
);

-- ── Prix au kilo, et données partagées ─────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.prix_releve (
    id             UUID           PRIMARY KEY DEFAULT uuid_generate_v4(),
    filiere_id     UUID           NOT NULL REFERENCES marketplace.filiere(id) ON DELETE CASCADE,
    pays_id        UUID           NOT NULL REFERENCES shared.pays(id),
    ville          VARCHAR(80)    NOT NULL CHECK (btrim(ville) <> ''),
    montant        NUMERIC(12,2)  NOT NULL CHECK (montant > 0),
    devise         VARCHAR(3)     NOT NULL CHECK (devise ~ '^[A-Z]{3}$'),
    auteur_id      UUID           NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    retire_le      TIMESTAMPTZ,
    created_at     TIMESTAMPTZ    NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_prix_releve ON marketplace.prix_releve (filiere_id, created_at DESC) WHERE retire_le IS NULL;
CREATE TABLE IF NOT EXISTS marketplace.prix_confirmation (
    prix_id         UUID        NOT NULL REFERENCES marketplace.prix_releve(id) ON DELETE CASCADE,
    utilisateur_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (prix_id, utilisateur_id)
);

CREATE TABLE IF NOT EXISTS marketplace.donnee (
    id             UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    genre          VARCHAR(12)   NOT NULL,
    texte          VARCHAR(400)  NOT NULL CHECK (char_length(btrim(texte)) >= 5),
    source         VARCHAR(300)  NOT NULL DEFAULT '',
    filiere_id     UUID          REFERENCES marketplace.filiere(id) ON DELETE SET NULL,
    de_id          UUID          REFERENCES shared.pays(id),
    vers_id        UUID          REFERENCES shared.pays(id),
    auteur_id      UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    montrer_nom    BOOLEAN       NOT NULL DEFAULT FALSE,
    etat           VARCHAR(10)   NOT NULL DEFAULT 'en_attente',
    relue_par      UUID          REFERENCES iam.utilisateur(id),
    relue_le       TIMESTAMPTZ,
    publiee_le     TIMESTAMPTZ,
    motif_refus    VARCHAR(300),
    created_at     TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_donnee_genre CHECK (genre IN ('quantite', 'prix', 'transport', 'regle', 'autre', 'correction')),
    CONSTRAINT ck_donnee_etat CHECK (etat IN ('en_attente', 'relue', 'publiee', 'refusee')),
    CONSTRAINT ck_donnee_relue CHECK (etat = 'en_attente' OR relue_le IS NOT NULL),
    CONSTRAINT ck_donnee_refus CHECK (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_donnee_publiee CHECK ((etat = 'publiee') = (publiee_le IS NOT NULL))
);
CREATE INDEX IF NOT EXISTS idx_donnee_etat ON marketplace.donnee (etat, created_at);
CREATE TABLE IF NOT EXISTS marketplace.donnee_confirmation (
    donnee_id       UUID        NOT NULL REFERENCES marketplace.donnee(id) ON DELETE CASCADE,
    utilisateur_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (donnee_id, utilisateur_id)
);

-- ── Opérateurs de paiement ─────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.operateur (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    nom          VARCHAR(40)   NOT NULL UNIQUE CHECK (btrim(nom) <> ''),
    genre        VARCHAR(3)    NOT NULL DEFAULT 'lig' CHECK (genre IN ('mob', 'ban', 'lig')),
    pays         TEXT[]        NOT NULL DEFAULT '{}',
    nb_pays      SMALLINT,
    source_url   VARCHAR(500)  NOT NULL CHECK (source_url ~ '^https://'),
    retire_le    TIMESTAMPTZ,
    created_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
-- Quatre critères, pays par pays, un an.
CREATE TABLE IF NOT EXISTS marketplace.operateur_validation (
    operateur_id  UUID         NOT NULL REFERENCES marketplace.operateur(id) ON DELETE CASCADE,
    pays_id       UUID         NOT NULL REFERENCES shared.pays(id),
    criteres      SMALLINT     NOT NULL CHECK (criteres = 4),
    valide_par    UUID         NOT NULL REFERENCES iam.utilisateur(id),
    valide_le     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    expire_le     TIMESTAMPTZ  NOT NULL DEFAULT NOW() + INTERVAL '1 year',
    retire_le     TIMESTAMPTZ,
    PRIMARY KEY (operateur_id, pays_id)
);

-- ── Le desk ────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.desk_question (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    auteur_id    UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte        VARCHAR(1500) NOT NULL CHECK (char_length(btrim(texte)) >= 5),
    -- Un message privé n'est lu que par son auteur et par le desk.
    prive        BOOLEAN       NOT NULL DEFAULT FALSE,
    masque_le    TIMESTAMPTZ,
    created_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_desk_question ON marketplace.desk_question (prive, created_at DESC);
CREATE TABLE IF NOT EXISTS marketplace.desk_reponse (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    question_id  UUID          NOT NULL REFERENCES marketplace.desk_question(id) ON DELETE CASCADE,
    auteur_id    UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte        VARCHAR(1500) NOT NULL CHECK (btrim(texte) <> ''),
    du_desk      BOOLEAN       NOT NULL DEFAULT FALSE,
    masque_le    TIMESTAMPTZ,
    created_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_desk_reponse ON marketplace.desk_reponse (question_id, created_at);

-- ── La question du jour ────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.quiz_reponse (
    utilisateur_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    filiere_id      UUID        NOT NULL REFERENCES marketplace.filiere(id) ON DELETE CASCADE,
    jour            DATE        NOT NULL DEFAULT CURRENT_DATE,
    juste           BOOLEAN     NOT NULL,
    PRIMARY KEY (utilisateur_id, filiere_id, jour)
);

-- ── Ce qui vient du reste du monde ─────────────────────────────────────────
-- Même source et mêmes années que `importation_pays` ; `part_afrique` est la
-- part des achats de la filière faits en Afrique.
CREATE TABLE IF NOT EXISTS marketplace.importation_monde (
    pays_id       UUID           NOT NULL REFERENCES shared.pays(id),
    filiere_id    UUID           NOT NULL REFERENCES marketplace.filiere(id) ON DELETE CASCADE,
    valeur_musd   NUMERIC(12,1)  NOT NULL CHECK (valeur_musd >= 0),
    part_afrique  NUMERIC(4,1)   NOT NULL CHECK (part_afrique BETWEEN 0 AND 100),
    periode       VARCHAR(20)    NOT NULL,
    fournisseurs  JSONB          NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(fournisseurs) = 'array'),
    PRIMARY KEY (pays_id, filiere_id)
);


-- ── Alertes au desk ────────────────────────────────────────────────────────
-- Écrites par la vérification hebdomadaire des ratifications quand la source a
-- changé de forme (exploitation/ratifications-hebdo.sh).
CREATE TABLE IF NOT EXISTS marketplace.alerte_desk (
    id          UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    texte       TEXT         NOT NULL CHECK (btrim(texte) <> ''),
    traitee_le  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

COMMIT;
