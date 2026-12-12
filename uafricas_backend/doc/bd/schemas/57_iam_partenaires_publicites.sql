-- ════════════════════════════════════════════════════════════════════════════
-- 57 — Partenaires et bailleurs : demandes validées, publicités dans le fil
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et idempotente : se joue AVANT le déploiement. Suppose 04 (iam).
--
-- Demande d'Issa du 2026-12-03 (priorités 2 et 3) : une page où les partenaires
-- s'inscrivent et demandent de la visibilité, et un moyen de publier des
-- publicités dans le fil d'actualité.
--
-- • `iam.partenariat` gagne un STATUT de demande. Jusqu'ici seul le
--   back-office créait des partenariats (le formulaire « Devenir partenaire »
--   visait une route qui n'existait pas) ; une demande de membre naît
--   `en_attente` et ne paraît qu'une fois acceptée. Les lignes existantes,
--   créées par l'équipe, restent `actif` (ou `termine` si elles étaient
--   désactivées). La colonne `actif` est conservée : le back-office existant
--   la lit et l'écrit.
-- • `iam.publicite` : un partenaire accepté dépose une publicité, l'équipe la
--   relit et la programme. Gratuite tant que le paiement réel n'est pas
--   branché ; ciblable par pays de résidence.

BEGIN;

ALTER TABLE iam.partenariat
    ADD COLUMN IF NOT EXISTS statut        VARCHAR(12),
    ADD COLUMN IF NOT EXISTS motif_refus   TEXT,
    ADD COLUMN IF NOT EXISTS demandeur_id  UUID REFERENCES iam.utilisateur(id),
    ADD COLUMN IF NOT EXISTS decide_at     TIMESTAMPTZ;

UPDATE iam.partenariat
   SET statut = CASE WHEN actif THEN 'actif' ELSE 'termine' END
 WHERE statut IS NULL;

ALTER TABLE iam.partenariat ALTER COLUMN statut SET DEFAULT 'actif';
ALTER TABLE iam.partenariat ALTER COLUMN statut SET NOT NULL;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_partenariat_statut') THEN
        ALTER TABLE iam.partenariat ADD CONSTRAINT ck_partenariat_statut
            CHECK (statut IN ('en_attente', 'actif', 'refuse', 'termine'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_partenariat_refus') THEN
        ALTER TABLE iam.partenariat ADD CONSTRAINT ck_partenariat_refus
            CHECK (statut <> 'refuse' OR btrim(coalesce(motif_refus, '')) <> '');
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_partenariat_statut ON iam.partenariat(statut);
CREATE INDEX IF NOT EXISTS idx_partenariat_demandeur ON iam.partenariat(demandeur_id);

-- ── Publicités ──────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS iam.publicite (
    id               UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    partenariat_id   UUID          NOT NULL REFERENCES iam.partenariat(id) ON DELETE CASCADE,
    titre            VARCHAR(90)   NOT NULL,
    texte            VARCHAR(280)  NOT NULL,
    image_url        VARCHAR(500),
    lien_url         VARCHAR(500)  NOT NULL,
    libelle_bouton   VARCHAR(30)   NOT NULL DEFAULT 'En savoir plus',
    date_debut       DATE          NOT NULL,
    date_fin         DATE          NOT NULL,
    -- Vrai : toute l'Afrique (et les visiteurs sans compte). Faux : les pays
    -- de `publicite_pays`, selon le pays de résidence du membre.
    toute_afrique    BOOLEAN       NOT NULL DEFAULT TRUE,
    etat             VARCHAR(12)   NOT NULL DEFAULT 'en_attente',
    motif_refus      TEXT,
    nb_affichages    BIGINT        NOT NULL DEFAULT 0,
    nb_clics         BIGINT        NOT NULL DEFAULT 0,
    cree_par         UUID          NOT NULL REFERENCES iam.utilisateur(id),
    valide_par       UUID          REFERENCES iam.utilisateur(id),
    valide_at        TIMESTAMPTZ,
    created_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at       TIMESTAMPTZ,
    CONSTRAINT ck_publicite_dates  CHECK (date_fin >= date_debut AND date_fin - date_debut <= 90),
    CONSTRAINT ck_publicite_etat   CHECK (etat IN ('en_attente', 'approuvee', 'refusee', 'suspendue', 'retiree')),
    CONSTRAINT ck_publicite_refus  CHECK (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_publicite_titre  CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_publicite_lien   CHECK (lien_url ~* '^https?://')
);
CREATE INDEX IF NOT EXISTS idx_publicite_diffusion ON iam.publicite(date_debut, date_fin)
    WHERE etat = 'approuvee' AND deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_publicite_etat ON iam.publicite(etat) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_publicite_partenariat ON iam.publicite(partenariat_id);

CREATE TABLE IF NOT EXISTS iam.publicite_pays (
    publicite_id  UUID NOT NULL REFERENCES iam.publicite(id) ON DELETE CASCADE,
    pays_id       UUID NOT NULL REFERENCES shared.pays(id),
    PRIMARY KEY (publicite_id, pays_id)
);
CREATE INDEX IF NOT EXISTS idx_publicite_pays_pays ON iam.publicite_pays(pays_id);

COMMIT;
