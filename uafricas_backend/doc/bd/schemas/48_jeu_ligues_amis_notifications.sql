-- ════════════════════════════════════════════════════════════════════════════
-- 48 — Ligues entre amis, notifications du jeu, tournois en vidéo (feature 024)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 41 (ligues, tournois) et 43 (format vidéo). Additive et idempotente.

BEGIN;

-- ── 1. Ligues privées ────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.ligue_privee (
    id           UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    nom          VARCHAR(40)  NOT NULL,
    -- 6 caractères sans ambiguïté (ni 0, O, 1, I).
    code         CHAR(6)      NOT NULL,
    createur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_ligue_privee_nom  CHECK (char_length(btrim(nom)) BETWEEN 3 AND 40),
    CONSTRAINT ck_ligue_privee_code CHECK (code ~ '^[A-HJ-NP-Z2-9]{6}$')
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_ligue_privee_code ON jeu.ligue_privee (code);

CREATE TABLE IF NOT EXISTS jeu.membre_ligue_privee (
    ligue_id        UUID         NOT NULL REFERENCES jeu.ligue_privee(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    rejoint_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (ligue_id, utilisateur_id)
);
CREATE INDEX IF NOT EXISTS idx_membre_ligue_privee_membre ON jeu.membre_ligue_privee (utilisateur_id);

-- ── 2. Notifications du jeu ──────────────────────────────────────────────────
-- Préférence : les e-mails du jeu, coupables sans connexion par un jeton.
CREATE TABLE IF NOT EXISTS jeu.preference_notification (
    utilisateur_id        UUID         PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    emails_jeu            BOOLEAN      NOT NULL DEFAULT TRUE,
    jeton_desabonnement   UUID         NOT NULL DEFAULT gen_random_uuid(),
    updated_at            TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_preference_jeton ON jeu.preference_notification (jeton_desabonnement);

-- Journal : une clé = une notification, envoyée une fois quoi qu'il arrive
-- (plusieurs tournées, plusieurs instances). Écrit AVANT tout envoi.
CREATE TABLE IF NOT EXISTS jeu.envoi_notification (
    cle             VARCHAR(200) PRIMARY KEY,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    type            VARCHAR(30)  NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    -- NULL : pas d'e-mail (désabonné, compte non vérifié) ou pas encore tenté.
    email_at        TIMESTAMPTZ,
    email_erreur    TEXT,
    CONSTRAINT ck_envoi_type CHECK (type IN ('jeu_ligue', 'jeu_serie', 'jeu_tournoi'))
);
CREATE INDEX IF NOT EXISTS idx_envoi_notification_membre ON jeu.envoi_notification (utilisateur_id, created_at DESC);

-- ── 3. Tournois en vidéo : l'ouverture d'un match par un votant ─────────────
-- Le délai minimal de visionnage se mesure depuis la PREMIÈRE ouverture du
-- match par ce votant, écrite par le serveur.
CREATE TABLE IF NOT EXISTS jeu.vue_match (
    match_id        UUID         NOT NULL REFERENCES jeu.match_tournoi(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    vue_at          TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (match_id, utilisateur_id)
);

COMMIT;
