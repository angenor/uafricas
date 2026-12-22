-- ════════════════════════════════════════════════════════════════════════════
-- 82 : les douze animaux, une table de réactions commune
--
-- Note « Le fil AfricanS v2 » du 21/12/2026, parties 7, 15 et 17, et décision
-- n° 2. Une réaction par membre et par contenu, désignée par un type d'objet et
-- un identifiant (pas de clé étrangère : les contenus vivent dans dix tables,
-- le serveur vérifie leur existence avant d'écrire). Sert au fil d'abord ; les
-- commentaires, les statuts et les messages la reprendront.
--
-- « J'aime pas » (`pasaime`) est enregistré comme les autres, mais n'est jamais
-- compté ni montré à un autre que son auteur : c'est le serveur qui l'écarte
-- (`services/reaction.rs`), aucune vue publique ne le lit.
--
-- Les tables like / dislike de chaque module RESTENT pour leurs pages. Leurs
-- réactions sont reprises une fois : like → jaime, dislike → pasaime (FactCheck :
-- pouce → jaime, cœur → jadore, rire → rire, jaime_pas → pasaime). Une réaction
-- déjà présente ici n'est jamais réécrite : rejouer la migration ne change rien
-- à ce qu'un membre a choisi dans le fil.
--
-- Rejouable, additive : rien n'est supprimé.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

CREATE TABLE IF NOT EXISTS social.reaction (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    type_objet  VARCHAR(40) NOT NULL,
    objet_id    UUID NOT NULL,
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    animal      VARCHAR(12) NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_reaction_membre UNIQUE (type_objet, objet_id, membre_id),
    CONSTRAINT ck_reaction_animal CHECK (animal IN (
        'jaime', 'jadore', 'fierte', 'rire', 'emerveille', 'tendresse', 'bravo',
        'bizarre', 'triste', 'pasaime', 'force', 'recueil'
    )),
    -- Les contenus qu'on peut réagir : la liste de `services/reaction.rs`.
    CONSTRAINT ck_reaction_type_objet CHECK (type_objet IN (
        'codimoi', 'factcheck', 'ideaforces', 'goodhabits',
        'fiche_pays', 'site_touristique', 'recette_culinaire', 'personnalite_connue', 'secteur_developpement',
        'profil', 'video',
        'chaine_tv', 'station_radio', 'emission_tele', 'emission_radio', 'episode_tele', 'episode_radio',
        'salle_afrolang', 'mot_lexique', 'avis_recherche', 'annonce', 'programme_sabbatique',
        'evenement', 'decouverte'
    ))
);

-- Résumé d'un contenu (les trois animaux les plus donnés, le nombre).
CREATE INDEX IF NOT EXISTS idx_reaction_objet ON social.reaction (type_objet, objet_id);
-- Réactions d'un membre (la sienne sur chaque carte d'une page).
CREATE INDEX IF NOT EXISTS idx_reaction_membre ON social.reaction (membre_id);

-- « Proposer un animal » : la proposition va à l'équipe. 5 par jour et par
-- membre, limite tenue par le serveur.
CREATE TABLE IF NOT EXISTS social.proposition_animal (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    sentiment   VARCHAR(40) NOT NULL CHECK (btrim(sentiment) <> ''),
    animal      VARCHAR(40),
    etat        VARCHAR(10) NOT NULL DEFAULT 'nouvelle' CHECK (etat IN ('nouvelle', 'retenue', 'ecartee')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_proposition_animal_membre ON social.proposition_animal (membre_id, created_at);

-- ── Reprise des anciennes réactions ─────────────────────────────────────────

INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT 'codimoi', codimoi_id, utilisateur_id,
       CASE type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, created_at, created_at
  FROM culture.codimoi_reaction
 WHERE type_reaction IN ('like', 'dislike')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT 'factcheck', factcheck_id, utilisateur_id,
       CASE type_reaction WHEN 'pouce' THEN 'jaime' WHEN 'coeur' THEN 'jadore'
                          WHEN 'rire' THEN 'rire' ELSE 'pasaime' END,
       created_at, created_at
  FROM governance.factcheck_reaction
 WHERE cible = 'general' AND type_reaction IN ('pouce', 'coeur', 'rire', 'jaime_pas')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT 'fiche_pays', fiche_pays_id, utilisateur_id,
       CASE type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, created_at, created_at
  FROM country_profile.reaction_fiche
 WHERE type_reaction IN ('like', 'dislike')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT type_objet::text, objet_id, utilisateur_id,
       CASE type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, created_at, created_at
  FROM country_profile.reaction_element
 WHERE type_reaction IN ('like', 'dislike')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT 'video', video_id, utilisateur_id,
       CASE type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, created_at, updated_at
  FROM media_content.video_reaction
 WHERE type_reaction IN ('like', 'dislike')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT type_media, media_id, utilisateur_id,
       CASE type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, created_at, updated_at
  FROM media_content.media_reaction
 WHERE type_reaction IN ('like', 'dislike')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

-- Bibliothèque humaine : la réaction vise le profil (`utilisateur_id`), posée par `auteur_id`.
INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal, created_at, updated_at)
SELECT 'profil', utilisateur_id, auteur_id,
       CASE type_reaction WHEN 'like' THEN 'jaime' ELSE 'pasaime' END, created_at, updated_at
  FROM iam.biblio_reaction
 WHERE type_reaction IN ('like', 'dislike')
ON CONFLICT (type_objet, objet_id, membre_id) DO NOTHING;

COMMIT;
