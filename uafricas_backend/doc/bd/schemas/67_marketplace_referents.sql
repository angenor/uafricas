-- ============================================================================
-- 67 — AfroZMarket : lancement pays par pays, référents, revendication des
-- fiches publiques (étape 4 de la refonte, 2026-12-13). Additive, rejouable.
--
-- * lancement_pays : un pays « ouvert » a un annuaire tenu par un référent ;
--   un pays absent de la table est « bientôt ». Rien n'est bloqué par l'état :
--   il dit au visiteur si quelqu'un vérifie déjà les fiches sur place.
-- * referent_pays : membres nommés par l'équipe. Un référent publie, refuse
--   ou suspend les fiches NATIONALES de ses pays (les fiches continentales
--   restent à l'équipe), crée des fiches publiques sourcées et tranche les
--   revendications. Retrait daté, jamais effacé : l'audit garde qui a décidé.
-- * revendication_acteur : « C'est mon organisation » sur une fiche publique.
--   Acceptée, la fiche passe au demandeur (cree_par) et devient une fiche
--   d'inscription qu'il tient à jour.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS marketplace.lancement_pays (
    pays_id     UUID         PRIMARY KEY REFERENCES shared.pays(id),
    etat        VARCHAR(10)  NOT NULL DEFAULT 'ouvert',
    ouvert_at   TIMESTAMPTZ,
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_lancement_etat CHECK (etat IN ('ouvert', 'bientot')),
    CONSTRAINT ck_lancement_date CHECK (etat <> 'ouvert' OR ouvert_at IS NOT NULL)
);

CREATE TABLE IF NOT EXISTS marketplace.referent_pays (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    pays_id         UUID         NOT NULL REFERENCES shared.pays(id),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id),
    nomme_par       UUID         NOT NULL REFERENCES iam.utilisateur(id),
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    retire_at       TIMESTAMPTZ,
    retire_par      UUID         REFERENCES iam.utilisateur(id)
);
-- Un membre n'est référent actif qu'une fois par pays.
CREATE UNIQUE INDEX IF NOT EXISTS uq_referent_actif
    ON marketplace.referent_pays (pays_id, utilisateur_id) WHERE retire_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_referent_utilisateur
    ON marketplace.referent_pays (utilisateur_id) WHERE retire_at IS NULL;

CREATE TABLE IF NOT EXISTS marketplace.revendication_acteur (
    id            UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    acteur_id     UUID          NOT NULL REFERENCES marketplace.acteur_zlecaf(id) ON DELETE CASCADE,
    demandeur_id  UUID          NOT NULL REFERENCES iam.utilisateur(id),
    -- Fonction du demandeur dans l'organisation (« Directeur export »…)
    fonction      VARCHAR(120)  NOT NULL,
    -- Comment le vérifier : adresse professionnelle, numéro à rappeler…
    message       TEXT          NOT NULL,
    etat          VARCHAR(10)   NOT NULL DEFAULT 'en_attente',
    motif_refus   TEXT,
    decide_par    UUID          REFERENCES iam.utilisateur(id),
    decide_at     TIMESTAMPTZ,
    created_at    TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_revendication_etat CHECK (etat IN ('en_attente', 'acceptee', 'refusee')),
    CONSTRAINT ck_revendication_fonction CHECK (btrim(fonction) <> ''),
    CONSTRAINT ck_revendication_message CHECK (char_length(btrim(message)) BETWEEN 20 AND 2000),
    CONSTRAINT ck_revendication_refus CHECK (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> ''),
    CONSTRAINT ck_revendication_decision CHECK ((etat = 'en_attente') = (decide_at IS NULL))
);
-- Une seule demande en cours par membre et par fiche.
CREATE UNIQUE INDEX IF NOT EXISTS uq_revendication_en_cours
    ON marketplace.revendication_acteur (acteur_id, demandeur_id) WHERE etat = 'en_attente';
CREATE INDEX IF NOT EXISTS idx_revendication_etat
    ON marketplace.revendication_acteur (etat, created_at);

COMMIT;
