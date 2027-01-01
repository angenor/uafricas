-- Afroconnect : une photo proposée par un membre pour une fiche « Sous le baobab ».
-- Additive et rejouable. Suppose la migration 122.
-- Une photo ne paraît que validée par l'équipe, avec son auteur et ses droits ;
-- une fiche n'en montre qu'une. Refusée : la ligne et les fichiers sont effacés.

CREATE TABLE IF NOT EXISTS retrouve_amis.baobab_photo (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    fiche_id     UUID         NOT NULL REFERENCES retrouve_amis.baobab_fiche(id) ON DELETE CASCADE,
    membre_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    url          VARCHAR(200) NOT NULL,
    vignette_url VARCHAR(200) NOT NULL,
    credit       VARCHAR(80)  NOT NULL CHECK (btrim(credit) <> ''),
    etat         VARCHAR(10)  NOT NULL DEFAULT 'en_attente' CHECK (etat IN ('en_attente', 'publie', 'retire')),
    decide_par   UUID REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    decide_le    TIMESTAMPTZ,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_baobab_photo_decidee CHECK (etat <> 'publie' OR decide_le IS NOT NULL)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_baobab_photo_publiee ON retrouve_amis.baobab_photo (fiche_id) WHERE etat = 'publie';
CREATE INDEX IF NOT EXISTS idx_baobab_photo_attente ON retrouve_amis.baobab_photo (created_at) WHERE etat = 'en_attente';

-- Les douze animaux du fil sur les fiches du baobab : le type s'ajoute à la liste de la 95.
ALTER TABLE social.reaction DROP CONSTRAINT IF EXISTS ck_reaction_type_objet;
ALTER TABLE social.reaction ADD CONSTRAINT ck_reaction_type_objet CHECK (type_objet IN (
    'codimoi', 'factcheck', 'ideaforces', 'goodhabits',
    'fiche_pays', 'site_touristique', 'recette_culinaire', 'personnalite_connue', 'secteur_developpement',
    'profil', 'video',
    'chaine_tv', 'station_radio', 'emission_tele', 'emission_radio', 'episode_tele', 'episode_radio',
    'salle_afrolang', 'mot_lexique', 'avis_recherche', 'annonce', 'programme_sabbatique',
    'evenement', 'decouverte', 'publication', 'africanite', 'offre_emploi', 'baobab_fiche'
));
