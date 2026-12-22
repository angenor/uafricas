-- ============================================================================
-- 83 — Fil v2, étape 3 : la publication libre
-- ----------------------------------------------------------------------------
-- Note « Le fil AfricanS v2 », parties 5, 15 et 17 ; décisions du 21/12 et de
-- l'étape 3 :
--   * un texte (600), jusqu'à 4 photos OU une vidéo OU un lien vidéo, une
--     humeur (un des douze animaux), un pays ;
--   * qui voit : public, mes amis, moi seul, ou un choix de cercles et de
--     personnes. « Mes amis » est relu à chaque lecture (un ancien ami ne lit
--     plus) ; pour un choix, la liste des lecteurs est COPIÉE au moment de
--     publier (`publication_lecteur`) : modifier un cercle ensuite ne change
--     pas les anciennes publications ;
--   * parution immédiate, sauf les 3 premières publications d'un membre,
--     relues avant de paraître (décision n° 6) ; suspension au-delà de 10
--     signalements ;
--   * les fichiers vivent hors de /uploads (servis par une route qui vérifie
--     l'audience) : seul leur nom est ici.
-- Additive et rejouable.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS social.publication (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    auteur_id            UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte                VARCHAR(600) NOT NULL DEFAULT '',
    humeur               VARCHAR(12),
    pays_id              UUID REFERENCES shared.pays(id),
    audience             VARCHAR(8) NOT NULL,
    etat                 VARCHAR(10) NOT NULL DEFAULT 'publiee',
    motif_refus          TEXT,
    nombre_signalements  INTEGER NOT NULL DEFAULT 0,
    decide_par           UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_at            TIMESTAMPTZ,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at           TIMESTAMPTZ,
    CONSTRAINT ck_publication_audience CHECK (audience IN ('public', 'amis', 'moi', 'choix')),
    CONSTRAINT ck_publication_etat CHECK (etat IN ('relecture', 'publiee', 'refusee', 'suspendue')),
    CONSTRAINT ck_publication_humeur CHECK (humeur IS NULL OR humeur IN (
        'jaime', 'jadore', 'fierte', 'rire', 'emerveille', 'tendresse', 'bravo',
        'bizarre', 'triste', 'pasaime', 'force', 'recueil'
    )),
    CONSTRAINT ck_publication_refus_motive CHECK (etat <> 'refusee' OR btrim(coalesce(motif_refus, '')) <> '')
);
CREATE INDEX IF NOT EXISTS idx_publication_auteur ON social.publication (auteur_id, created_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_publication_parues ON social.publication (created_at DESC) WHERE deleted_at IS NULL AND etat = 'publiee';
CREATE INDEX IF NOT EXISTS idx_publication_a_relire ON social.publication (created_at) WHERE deleted_at IS NULL AND etat IN ('relecture', 'suspendue');

-- Médias : 1 à 4 photos, ou une vidéo, ou un lien vidéo (le serveur l'impose).
CREATE TABLE IF NOT EXISTS social.publication_media (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    publication_id  UUID NOT NULL REFERENCES social.publication(id) ON DELETE CASCADE,
    rang            SMALLINT NOT NULL,
    sorte           VARCHAR(5) NOT NULL,
    -- Photo et vidéo : nom opaque du fichier sous `COFFRE_DIR/fil/`.
    fichier         VARCHAR(80),
    vignette        VARCHAR(80),
    texte_alt       VARCHAR(140),
    largeur         INTEGER,
    hauteur         INTEGER,
    duree_ms        INTEGER,
    -- Vidéo : `conversion` tant que le serveur la prépare.
    traitement      VARCHAR(10),
    -- Lien vidéo : adresse d'origine et ce qu'en a reconnu le serveur.
    lien_url        VARCHAR(500),
    lien_reseau     VARCHAR(12),
    lien_id         VARCHAR(120),
    lien_vertical   BOOLEAN NOT NULL DEFAULT FALSE,
    CONSTRAINT uq_publication_media_rang UNIQUE (publication_id, rang),
    CONSTRAINT ck_publication_media_rang CHECK (rang BETWEEN 0 AND 3),
    CONSTRAINT ck_publication_media_sorte CHECK (sorte IN ('photo', 'video', 'lien')),
    CONSTRAINT ck_publication_media_traitement CHECK (traitement IS NULL OR traitement IN ('conversion', 'prete')),
    CONSTRAINT ck_publication_media_lien CHECK (sorte <> 'lien' OR (lien_url IS NOT NULL AND lien_reseau IS NOT NULL)),
    CONSTRAINT ck_publication_media_fichier CHECK (sorte = 'lien' OR traitement = 'conversion' OR fichier IS NOT NULL)
);

-- Audience « choix » : les lecteurs, copiés à la publication.
CREATE TABLE IF NOT EXISTS social.publication_lecteur (
    publication_id  UUID NOT NULL REFERENCES social.publication(id) ON DELETE CASCADE,
    membre_id       UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    PRIMARY KEY (publication_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_publication_lecteur_membre ON social.publication_lecteur (membre_id);

-- Cercles : nom et composition visibles de leur seul créateur.
CREATE TABLE IF NOT EXISTS social.cercle (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    createur_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    nom          VARCHAR(30) NOT NULL CHECK (btrim(nom) <> ''),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_cercle_createur ON social.cercle (createur_id);

CREATE TABLE IF NOT EXISTS social.cercle_membre (
    cercle_id  UUID NOT NULL REFERENCES social.cercle(id) ON DELETE CASCADE,
    membre_id  UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    PRIMARY KEY (cercle_id, membre_id)
);

-- Identifications : un ami (notifié) ou une application. `jeton` est le texte
-- inséré après « @ », pour retrouver l'étiquette dans le texte.
CREATE TABLE IF NOT EXISTS social.mention (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    publication_id  UUID NOT NULL REFERENCES social.publication(id) ON DELETE CASCADE,
    membre_id       UUID REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    application     VARCHAR(40),
    jeton           VARCHAR(80) NOT NULL,
    CONSTRAINT ck_mention_cible CHECK ((membre_id IS NULL) <> (application IS NULL))
);
CREATE INDEX IF NOT EXISTS idx_mention_publication ON social.mention (publication_id);
CREATE INDEX IF NOT EXISTS idx_mention_membre ON social.mention (membre_id) WHERE membre_id IS NOT NULL;

-- Mots-clés, sur le modèle de `culture.codimoi_tag` : `tag` normalisé
-- (minuscules, sans accents) pour chercher, `libelle` tel qu'écrit.
CREATE TABLE IF NOT EXISTS social.publication_tag (
    publication_id  UUID NOT NULL REFERENCES social.publication(id) ON DELETE CASCADE,
    tag             VARCHAR(60) NOT NULL,
    libelle         VARCHAR(60) NOT NULL,
    PRIMARY KEY (publication_id, tag)
);
CREATE INDEX IF NOT EXISTS idx_publication_tag ON social.publication_tag (tag);

-- Un membre ne signale qu'une fois une publication.
CREATE TABLE IF NOT EXISTS social.signalement_publication (
    publication_id  UUID NOT NULL REFERENCES social.publication(id) ON DELETE CASCADE,
    membre_id       UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif           VARCHAR(300),
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (publication_id, membre_id)
);

-- Les publications reçoivent les douze animaux (migration 82).
ALTER TABLE social.reaction DROP CONSTRAINT IF EXISTS ck_reaction_type_objet;
ALTER TABLE social.reaction ADD CONSTRAINT ck_reaction_type_objet CHECK (type_objet IN (
    'codimoi', 'factcheck', 'ideaforces', 'goodhabits',
    'fiche_pays', 'site_touristique', 'recette_culinaire', 'personnalite_connue', 'secteur_developpement',
    'profil', 'video',
    'chaine_tv', 'station_radio', 'emission_tele', 'emission_radio', 'episode_tele', 'episode_radio',
    'salle_afrolang', 'mot_lexique', 'avis_recherche', 'annonce', 'programme_sabbatique',
    'evenement', 'decouverte', 'publication'
));

-- Relire les publications du fil : les rôles généraux, comme dans 68.
INSERT INTO iam.permission (nom, slug, type_ressource, action, description) VALUES
    ('Modérer les publications du fil', 'publication.moderer', 'publication', 'moderer',
     'Relire les trois premières publications d''un membre, rétablir ou refuser une publication signalée')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM iam.role r, iam.permission p
 WHERE r.slug IN ('admin', 'moderateur')
   AND p.slug = 'publication.moderer'
ON CONFLICT DO NOTHING;

COMMIT;
