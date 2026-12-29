-- ════════════════════════════════════════════════════════════════════════════
-- 104 : « Engager sur le fil » : des questions qui mènent aux applications
--
-- Dossier `Bouillons/Engager sur le fil/` du 27/12/2026. Cinq formats :
-- inviter, vérifier, voter, illustrer, donner un mot. Le fil en pose une après
-- vingt publications, puis au moins vingt entre deux (décision du 28/12/2026 ;
-- le dossier disait dix) : `social.fil_reglage`, réglable sans redéployer.
--
-- Vie privée. Une réponse à une invitation ou à une vérification n'est JAMAIS
-- enregistrée : on note qu'il y a eu réponse, pas laquelle. Un vote garde le
-- choix pour compter les voix ; il n'est servi qu'en total. Le profil choisi
-- n'est lu que par son auteur. Additive et rejouable.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

ALTER TABLE social.fil_reglage
    ADD COLUMN IF NOT EXISTS question_premier SMALLINT NOT NULL DEFAULT 20 CHECK (question_premier BETWEEN 10 AND 200),
    ADD COLUMN IF NOT EXISTS question_pas     SMALLINT NOT NULL DEFAULT 20 CHECK (question_pas BETWEEN 10 AND 200);

CREATE TABLE IF NOT EXISTS social.question_fil (
    cle             VARCHAR(80) PRIMARY KEY,
    -- Identifiant d'application du menu (`utils/navigation-modules.ts`).
    application     VARCHAR(40) NOT NULL,
    format          VARCHAR(12) NOT NULL CHECK (format IN ('inviter', 'verifier', 'voter', 'illustrer', 'mot')),
    -- Le texte pour tous, ou une version par profil. Un `{compte}` est remplacé
    -- à la lecture par le chiffre du jour ; à zéro, la question ne sort pas.
    pour_tous       TEXT,
    continent       TEXT,
    diaspora        TEXT,
    afrodescendant  TEXT,
    -- [{ "choix": "Oui", "mot": "…" }] ; un vote n'a pas de « mot ».
    reponses        JSONB NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(reponses) = 'array'),
    bouton          VARCHAR(80) NOT NULL,
    lien            VARCHAR(200) NOT NULL CHECK (lien ~ '^/[a-z]'),
    -- Où chercher la réponse d'une question « Vérifier » (`services/fil_questions.rs`).
    recherche       VARCHAR(30),
    -- Images après lesquelles la question touche davantage (marche, famille…).
    sujets          TEXT[] NOT NULL DEFAULT '{}',
    -- « Les questions qui touchent juste » passent devant les autres.
    forte           BOOLEAN NOT NULL DEFAULT FALSE,
    -- Carte à la une : jour du mois de fil (1 à 28), ou date fixe « MM-JJ ».
    rang_mois       SMALLINT UNIQUE CHECK (rang_mois BETWEEN 1 AND 28),
    journee         CHAR(5) UNIQUE CHECK (journee ~ '^[0-1][0-9]-[0-3][0-9]$'),
    journee_nom     TEXT,
    actif           BOOLEAN NOT NULL DEFAULT TRUE,
    modifie_par     UUID REFERENCES iam.utilisateur(id),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_question_fil_texte CHECK (
        (pour_tous IS NOT NULL) <> (COALESCE(continent, diaspora, afrodescendant) IS NOT NULL))
);

-- Ce qu'un membre a vu : une question ne revient pas.
CREATE TABLE IF NOT EXISTS social.question_fil_vue (
    utilisateur_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    cle             VARCHAR(80) NOT NULL REFERENCES social.question_fil(cle) ON DELETE CASCADE ON UPDATE CASCADE,
    vue_le          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    repondue_le     TIMESTAMPTZ,
    ouverte_le      TIMESTAMPTZ,
    -- Rang du choix, pour un VOTE seulement.
    voix            SMALLINT CHECK (voix BETWEEN 0 AND 9),
    -- « Moins de questions comme celle-ci ».
    moins           BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (utilisateur_id, cle)
);
CREATE INDEX IF NOT EXISTS idx_question_fil_vue_cle ON social.question_fil_vue (cle);

-- Le profil choisi pour les questions. Liste vide = « ne rien dire » ;
-- nul = demandé (`demande_le`), pas encore répondu.
CREATE TABLE IF NOT EXISTS social.question_fil_profil (
    utilisateur_id  UUID PRIMARY KEY REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    profils         TEXT[]
                    CHECK (profils <@ ARRAY['continent', 'diaspora', 'afrodescendant']::TEXT[]),
    demande_le      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    modifie_le      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Ce qui est cherché et absent (une langue, un métier) : sans nom de membre.
CREATE TABLE IF NOT EXISTS social.question_fil_manque (
    recherche       VARCHAR(30) NOT NULL,
    terme_norme     VARCHAR(80) NOT NULL,
    terme           VARCHAR(80) NOT NULL,
    nombre          INTEGER NOT NULL DEFAULT 1,
    dernier_le      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (recherche, terme_norme)
);

-- Minuscules sans accents : « benin » tapé au téléphone trouve « Bénin ».
CREATE OR REPLACE FUNCTION social.norme_recherche(p_texte TEXT) RETURNS TEXT LANGUAGE sql IMMUTABLE PARALLEL SAFE AS $$
    SELECT lower(public.unaccent('public.unaccent'::regdictionary,
        regexp_replace(btrim(translate(normalize(p_texte, NFC), '’‘ʼ', '''''''')), '\s+', ' ', 'g')))
$$;

-- Listes tenues par les pages (expertises, sujets, défis, thèmes, fêtes…),
-- recopiées par le seed 034 pour que « Vérifier » y cherche.
CREATE TABLE IF NOT EXISTS social.question_fil_liste (
    recherche       VARCHAR(30) NOT NULL,
    libelle         TEXT NOT NULL,
    lien            VARCHAR(200) NOT NULL,
    norme           TEXT GENERATED ALWAYS AS (social.norme_recherche(libelle)) STORED,
    PRIMARY KEY (recherche, libelle)
);

COMMENT ON TABLE social.question_fil IS 'Questions d''engagement du fil (dossier « Engager sur le fil »).';
COMMENT ON TABLE social.question_fil_profil IS 'Choisi par le membre, montré à personne d''autre.';

COMMIT;
