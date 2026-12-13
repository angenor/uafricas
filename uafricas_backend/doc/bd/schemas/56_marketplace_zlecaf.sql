-- ════════════════════════════════════════════════════════════════════════════
-- 56 — AfroZMarket : filières par pays et annuaire des acteurs de la ZLECAf
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et idempotente : se joue AVANT le déploiement. Suppose 05 (schéma
-- marketplace) et 03 (shared.pays).
--
-- Le marché d'annonces reste tel quel. AfroZMarket y ajoute ce qui manque pour
-- commercer d'un pays d'Afrique à l'autre (Zone de libre-échange continentale
-- africaine) :
--   • les FILIÈRES de chaque pays (5 à 10 : cacao, or, gaz, anacarde…), tenues
--     par le back-office ;
--   • un ANNUAIRE des acteurs : autorités du commerce, chambres de commerce,
--     organismes de filière, normes et contrôles, vendeurs, transporteurs et
--     transitaires. Chacun s'inscrit lui-même ; rien n'est publié avant la
--     vérification d'un administrateur (un faux « ministère » ou un transporteur
--     malhonnête ferait plus de tort qu'un annuaire vide).

BEGIN;

-- ── Filières (référentiel) ──────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.filiere (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug         VARCHAR(60)   NOT NULL UNIQUE,
    nom          VARCHAR(100)  NOT NULL,
    -- agriculture, mines, energie, peche_elevage, industrie, services
    famille      VARCHAR(20)   NOT NULL,
    icone        VARCHAR(40),            -- nom FontAwesome sans préfixe
    description  TEXT,
    created_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_filiere_slug    CHECK (slug ~ '^[a-z0-9-]+$'),
    CONSTRAINT ck_filiere_famille CHECK (famille IN
        ('agriculture', 'mines', 'energie', 'peche_elevage', 'industrie', 'services'))
);

-- ── Filières d'un pays (5 à 10, ordonnées) ──────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.filiere_pays (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    pays_id      UUID          NOT NULL REFERENCES shared.pays(id),
    filiere_id   UUID          NOT NULL REFERENCES marketplace.filiere(id) ON DELETE CASCADE,
    rang         SMALLINT      NOT NULL,
    -- Ce que le pays produit ou exporte dans cette filière (texte court).
    precision    VARCHAR(300),
    updated_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_filiere_pays UNIQUE (pays_id, filiere_id),
    CONSTRAINT ck_filiere_pays_rang CHECK (rang BETWEEN 1 AND 10)
);
CREATE INDEX IF NOT EXISTS idx_filiere_pays_pays ON marketplace.filiere_pays(pays_id, rang);

-- ── Annuaire des acteurs ────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS marketplace.acteur_zlecaf (
    id                 UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    -- autorite_commerce, chambre_commerce, organisme_filiere, normes_controle,
    -- vendeur, transporteur, transitaire
    type_acteur        VARCHAR(20)   NOT NULL,
    nom                VARCHAR(200)  NOT NULL,
    description        TEXT          NOT NULL,
    -- national : rattaché à un pays ; continental : opère dans toute l'Afrique
    portee             VARCHAR(12)   NOT NULL DEFAULT 'national',
    pays_id            UUID          REFERENCES shared.pays(id),
    ville              VARCHAR(200),
    adresse            VARCHAR(300),
    telephone          VARCHAR(40),
    email              VARCHAR(254),
    site_web           VARCHAR(500),
    logo_url           VARCHAR(500),
    etat               VARCHAR(12)   NOT NULL DEFAULT 'en_attente',
    motif_refus        TEXT,
    cree_par           UUID          NOT NULL REFERENCES iam.utilisateur(id),
    valide_par         UUID          REFERENCES iam.utilisateur(id),
    valide_at          TIMESTAMPTZ,
    created_at         TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at         TIMESTAMPTZ,
    CONSTRAINT ck_acteur_type CHECK (type_acteur IN
        ('autorite_commerce', 'chambre_commerce', 'organisme_filiere', 'normes_controle',
         'vendeur', 'transporteur', 'transitaire')),
    CONSTRAINT ck_acteur_portee CHECK (portee IN ('national', 'continental')),
    -- Un acteur national a un pays ; un acteur continental n'en a pas.
    CONSTRAINT ck_acteur_pays CHECK ((portee = 'national') = (pays_id IS NOT NULL)),
    -- Seuls les vendeurs, transporteurs et transitaires opèrent à l'échelle du
    -- continent : une autorité ou une chambre de commerce est toujours nationale.
    CONSTRAINT ck_acteur_portee_type CHECK (portee = 'national'
        OR type_acteur IN ('vendeur', 'transporteur', 'transitaire')),
    CONSTRAINT ck_acteur_etat CHECK (etat IN ('en_attente', 'publie', 'refuse', 'suspendu')),
    CONSTRAINT ck_acteur_refus CHECK (etat <> 'refuse' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_acteur_nom CHECK (btrim(nom) <> ''),
    CONSTRAINT ck_acteur_contact CHECK (coalesce(telephone, email, site_web) IS NOT NULL)
);
CREATE INDEX IF NOT EXISTS idx_acteur_zlecaf_pays ON marketplace.acteur_zlecaf(pays_id, type_acteur)
    WHERE deleted_at IS NULL AND etat = 'publie';
CREATE INDEX IF NOT EXISTS idx_acteur_zlecaf_etat ON marketplace.acteur_zlecaf(etat) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_acteur_zlecaf_auteur ON marketplace.acteur_zlecaf(cree_par);

-- Filières dans lesquelles l'acteur intervient (vendeur de cacao, organisme du
-- café-cacao, transporteur spécialisé…). Facultatif pour une autorité générale.
CREATE TABLE IF NOT EXISTS marketplace.acteur_filiere (
    acteur_id    UUID NOT NULL REFERENCES marketplace.acteur_zlecaf(id) ON DELETE CASCADE,
    filiere_id   UUID NOT NULL REFERENCES marketplace.filiere(id) ON DELETE CASCADE,
    PRIMARY KEY (acteur_id, filiere_id)
);
CREATE INDEX IF NOT EXISTS idx_acteur_filiere_filiere ON marketplace.acteur_filiere(filiere_id);

COMMIT;
