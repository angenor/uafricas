-- ════════════════════════════════════════════════════════════════════════════
-- 53 — Les Découvertes : l'atelier des inventeurs (feature 028)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37 et 47. Additive et idempotente : se joue AVANT le déploiement.
-- Indépendante de la 52 (Contes du terroir, feature 027) : voir § 4.
--
-- Une découverte est un objet, un savoir ou une technique, expliqué pas à pas
-- sur un schéma à états (SVG statique du dépôt), puis vérifié par une courte
-- partie d'épreuves sur le moteur commun (cadre `decouverte`).
--
-- Rien de déduit n'est stocké : « épreuves jouables » et « comprise » se lisent
-- à la demande (SERVABLE_SQL et réponses du membre).

BEGIN;

-- ── 1. Module ────────────────────────────────────────────────────────────────
INSERT INTO jeu.module (code, libelle, route, icone, ordre) VALUES
    ('decouvertes', 'Les Découvertes', '/activites/decouvertes', 'flask', 6)
ON CONFLICT (code) DO NOTHING;

-- ── 2. Découverte ────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.decouverte (
    id               UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug             VARCHAR(80)   NOT NULL UNIQUE,
    -- L'OBJET (« L'os qui compte ») : le nom de l'auteur n'est révélé qu'à la
    -- dernière étape (FR-005).
    titre            VARCHAR(160)  NOT NULL,
    objet            VARCHAR(200)  NOT NULL,
    accroche         TEXT          NOT NULL,
    domaine          VARCHAR(20)   NOT NULL,
    epoque           VARCHAR(80)   NOT NULL,
    -- Négative avant notre ère : l'ordre de la frise.
    annee_tri        INT           NOT NULL,
    pays_id          UUID          NOT NULL REFERENCES shared.pays(id),
    auteur           VARCHAR(160)  NOT NULL,
    personnalite_id  UUID          REFERENCES country_profile.personnalite_connue(id) ON DELETE SET NULL,
    revelation       TEXT          NOT NULL,
    schema_url       VARCHAR(200)  NOT NULL,
    schema_alt       TEXT          NOT NULL,
    sources_titres   TEXT[]        NOT NULL,
    sources_urls     TEXT[]        NOT NULL,
    etat             VARCHAR(10)   NOT NULL DEFAULT 'brouillon',
    created_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_decouverte_slug    CHECK (slug ~ '^[a-z0-9-]+$'),
    CONSTRAINT ck_decouverte_domaine CHECK (domaine IN ('mathematiques', 'metallurgie', 'architecture',
                                                        'savoir', 'medecine', 'chimie', 'energie', 'datation')),
    CONSTRAINT ck_decouverte_etat    CHECK (etat IN ('brouillon', 'publiee', 'retiree')),
    -- Le schéma est un fichier du dépôt, jamais une adresse saisie.
    CONSTRAINT ck_decouverte_schema  CHECK (schema_url LIKE '/images/jeu/decouvertes/%.svg'),
    -- Au moins une source, titres et adresses alignés (FR-015, SC-002).
    CONSTRAINT ck_decouverte_sources CHECK (cardinality(sources_urls) >= 1
                                            AND cardinality(sources_titres) = cardinality(sources_urls))
);

-- ── 3. Étapes ────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.etape_decouverte (
    id                  UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    decouverte_id       UUID          NOT NULL REFERENCES jeu.decouverte(id) ON DELETE CASCADE,
    ordre               SMALLINT      NOT NULL,
    titre               VARCHAR(120)  NOT NULL,
    texte               TEXT          NOT NULL,
    -- Ce que montre le schéma à cette étape, pour un lecteur d'écran (FR-008).
    description_schema  TEXT          NOT NULL,

    CONSTRAINT uq_etape_decouverte UNIQUE (decouverte_id, ordre),
    CONSTRAINT ck_etape_ordre      CHECK (ordre BETWEEN 1 AND 6)
);

-- ── Rattachement des épreuves ────────────────────────────────────────────────
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS decouverte_id UUID
    REFERENCES jeu.decouverte(id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS idx_epreuve_decouverte
    ON jeu.epreuve (decouverte_id) WHERE decouverte_id IS NOT NULL;

-- ── 4. Cadre de partie `decouverte` ──────────────────────────────────────────
-- La liste des cadres est redéfinie par plusieurs migrations (44, 47, et la 52
-- des Contes, écrite en parallèle). Plutôt que d'écrire une liste fermée qui
-- perdrait la valeur d'une migration jouée après ou avant, on relit la
-- contrainte en place et on y AJOUTE `decouverte` si elle n'y est pas.
DO $$
DECLARE
    def     text;
    valeurs text[];
BEGIN
    SELECT pg_get_constraintdef(oid) INTO def
      FROM pg_constraint
     WHERE conname = 'ck_partie_cadre' AND conrelid = 'jeu.partie'::regclass;
    IF def IS NULL OR position('''decouverte''' IN def) > 0 THEN
        RETURN;
    END IF;
    SELECT array_agg(m[1]) INTO valeurs FROM regexp_matches(def, '''([a-z_]+)''', 'g') AS m;
    valeurs := valeurs || 'decouverte'::text;
    EXECUTE 'ALTER TABLE jeu.partie DROP CONSTRAINT ck_partie_cadre';
    EXECUTE format('ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre CHECK (cadre IN (%s))',
                   (SELECT string_agg(quote_literal(v), ', ') FROM unnest(valeurs) v));
END $$;

COMMIT;
