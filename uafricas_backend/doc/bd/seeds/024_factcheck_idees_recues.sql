-- ============================================================================
--  CONTENU — FactCheck : 12 idées reçues sur l'Afrique, tranchées
-- ============================================================================
--
--  Repris du seed local 95 pour la production : sans FactCheck publié, la
--  dérivation du module « factcheck » ne produit rien et l'activité reste
--  fermée. Six verdicts « vrai », six « faux » : un joueur qui répondrait
--  toujours « Faux » ne gagnerait pas tout. Seuls ces deux verdicts donnent
--  une épreuve « vrai ou faux ».
--
--  Auteur : le plus ancien administrateur. Aucune migration.
--  Idempotent : une idée reçue au texte identique n'est pas recréée.
--  Ensuite : /admin/activites/revue, bloc FactCheck, « Proposer », puis relire.
-- ============================================================================

BEGIN;

CREATE TEMP TABLE auteur ON COMMIT DROP AS
SELECT u.id FROM iam.utilisateur u
  JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
  JOIN iam.role r ON r.id = ur.role_id
 WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
 ORDER BY u.created_at LIMIT 1;

DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM auteur) THEN
    RAISE EXCEPTION 'Aucun administrateur : impossible d''attribuer les FactCheck';
  END IF;
END $$;

INSERT INTO governance.factcheck (contenu, prejuge_titre, prejuge_description, realite_titre, realite_description, couleur_fond, verdict, etat, cree_par)
SELECT v.pt, v.pt, v.pd, v.rt, v.rd, '#1E3A5F', v.verdict, 'publie', u.id
  FROM (VALUES
    ('L''Afrique est un pays', 'Le raccourci est fréquent dans le langage courant.', 'C''est un continent de 55 États', 'L''Union africaine compte 55 États membres, aux langues, monnaies et institutions distinctes.', 'faux'),
    ('Le Sahara couvre la majeure partie de l''Afrique', 'L''image du désert domine les représentations.', 'Il en couvre environ un tiers', 'Le Sahara s''étend sur un peu plus de 9 millions de km², pour un continent de 30 millions.', 'faux'),
    ('Le Nil coule du sud vers le nord', 'Beaucoup pensent qu''un fleuve descend « vers le bas de la carte ».', 'Oui, il se jette dans la Méditerranée', 'Né dans la région des Grands Lacs, le Nil traverse le Soudan et l''Égypte jusqu''à la Méditerranée.', 'vrai'),
    ('Le swahili n''est parlé qu''au Kenya', 'On l''associe souvent à un seul pays.', 'C''est une langue de plus de dix pays', 'Le swahili est parlé en Tanzanie, au Kenya, en Ouganda, en RDC, au Rwanda, au Burundi et au-delà.', 'faux'),
    ('L''Éthiopie n''a jamais été colonisée durablement', 'On suppose que tout le continent l''a été.', 'Exact, hormis une occupation italienne de cinq ans', 'Victorieuse à Adoua en 1896, l''Éthiopie n''a connu qu''une occupation italienne de 1936 à 1941.', 'vrai'),
    ('Le Nigeria est le pays le plus peuplé d''Afrique', 'L''ordre de grandeur est souvent ignoré.', 'Oui, avec plus de 200 millions d''habitants', 'Le Nigeria devance largement l''Éthiopie et l''Égypte.', 'vrai'),
    ('On ne trouve pas de neige en Afrique', 'Le continent est associé à la chaleur.', 'Il neige sur plusieurs massifs', 'Le Kilimandjaro, le mont Kenya, le Rwenzori et l''Atlas marocain connaissent la neige.', 'faux'),
    ('L''Afrique compte plus de 2 000 langues', 'Le chiffre paraît exagéré.', 'Oui, c''est le continent le plus divers linguistiquement', 'Les inventaires recensent plus de 2 000 langues, soit près d''un tiers des langues du monde.', 'vrai'),
    ('Tombouctou est une ville légendaire qui n''existe pas', 'Son nom sert d''image pour « le bout du monde ».', 'C''est une ville du Mali, inscrite au patrimoine mondial', 'Tombouctou fut un centre savant majeur ; ses manuscrits se comptent en centaines de milliers.', 'faux'),
    ('Le lac Victoria est le plus grand lac d''Afrique', 'On hésite souvent avec le Tanganyika.', 'Oui, par sa superficie', 'Avec près de 69 000 km², le lac Victoria est le plus étendu ; le Tanganyika est le plus profond.', 'vrai'),
    ('L''Afrique est le continent le plus jeune par sa population', 'L''idée est parfois contestée.', 'Oui, l''âge médian y est d''environ 19 ans', 'Plus de la moitié des Africains ont moins de vingt ans.', 'vrai'),
    ('Les pyramides n''existent qu''en Égypte', 'Celles de Gizeh éclipsent les autres.', 'Le Soudan en compte davantage', 'Le royaume de Koush a laissé plus de 200 pyramides à Méroé et Nuri, plus que l''Égypte.', 'faux')
  ) AS v(pt, pd, rt, rd, verdict)
  CROSS JOIN auteur u
 WHERE NOT EXISTS (SELECT 1 FROM governance.factcheck f WHERE f.contenu = v.pt AND f.deleted_at IS NULL);

COMMIT;
