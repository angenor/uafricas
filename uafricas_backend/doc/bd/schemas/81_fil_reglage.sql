-- ════════════════════════════════════════════════════════════════════════════
-- 81 : le fil d'actualité composé par le serveur, réglages des cadences
--
-- Note « Le fil AfricanS v2 » du 21/12/2026, partie 6, et décision n° 1 :
-- les cadences de la maquette v2 par défaut, réglables ensuite par l'équipe.
-- Une seule ligne (`id` booléen vrai), lue par `services/fil.rs` à chaque
-- composition : changer une valeur ne demande aucun redéploiement.
--
-- Les rangs comptent les publications du fil, cartes ajoutées non comprises :
-- « après la 3ᵉ, puis toutes les 8 » = après les publications 3, 11, 19…
-- Rejouable ; une valeur déjà réglée n'est jamais réécrite.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

CREATE TABLE IF NOT EXISTS social.fil_reglage (
    id                   BOOLEAN PRIMARY KEY DEFAULT TRUE CHECK (id),
    -- Carte de jeu : après la 3ᵉ publication, puis toutes les 8.
    jeu_premier          SMALLINT NOT NULL DEFAULT 3  CHECK (jeu_premier BETWEEN 1 AND 50),
    jeu_pas              SMALLINT NOT NULL DEFAULT 8  CHECK (jeu_pas BETWEEN 2 AND 50),
    -- Présentation d'une application AfricanS : après la 7ᵉ, puis toutes les 10.
    application_premier  SMALLINT NOT NULL DEFAULT 7  CHECK (application_premier BETWEEN 1 AND 50),
    application_pas      SMALLINT NOT NULL DEFAULT 10 CHECK (application_pas BETWEEN 2 AND 50),
    -- À découvrir (site, plat, personnalité, Découverte) : rangs 4, 10, 16…
    decouvrir_premier    SMALLINT NOT NULL DEFAULT 4  CHECK (decouvrir_premier BETWEEN 1 AND 50),
    decouvrir_pas        SMALLINT NOT NULL DEFAULT 6  CHECK (decouvrir_pas BETWEEN 2 AND 50),
    -- Partenaire : jamais avant la 9ᵉ, puis au moins 14 cartes d'écart.
    partenaire_premier   SMALLINT NOT NULL DEFAULT 9  CHECK (partenaire_premier BETWEEN 5 AND 50),
    partenaire_ecart     SMALLINT NOT NULL DEFAULT 14 CHECK (partenaire_ecart BETWEEN 12 AND 100),
    -- « Bienvenue chez vous » : une seule fois, en 5ᵉ position.
    bienvenue_rang       SMALLINT NOT NULL DEFAULT 5  CHECK (bienvenue_rang BETWEEN 1 AND 50),
    -- « Compléter mon profil » : après la 6ᵉ, puis toutes les 16 (montrée à l'étape 9).
    profil_premier       SMALLINT NOT NULL DEFAULT 6  CHECK (profil_premier BETWEEN 1 AND 50),
    profil_pas           SMALLINT NOT NULL DEFAULT 16 CHECK (profil_pas BETWEEN 2 AND 100),
    -- « S'engager » : chaque fois que 8 éléments sont posés (montrée à l'étape 10).
    engager_pas          SMALLINT NOT NULL DEFAULT 8  CHECK (engager_pas BETWEEN 2 AND 50),
    modifie_le           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    modifie_par          UUID REFERENCES iam.utilisateur(id)
);

COMMENT ON TABLE social.fil_reglage IS
    'Cadences des cartes ajoutées au fil (note du fil v2, partie 6). Une seule ligne.';

INSERT INTO social.fil_reglage (id) VALUES (TRUE) ON CONFLICT (id) DO NOTHING;

COMMIT;
