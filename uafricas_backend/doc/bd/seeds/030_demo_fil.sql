-- ════════════════════════════════════════════════════════════════════
-- 030_demo_fil.sql — Les données de la maquette du fil v2, pour voir le fil vivre
-- ════════════════════════════════════════════════════════════════════
--
--  Demande du 2026-12-22 : « mettre sans préciser exemples. Nous les
--  enlèverons plus tard. » Rien n'est marqué « exemple » à l'écran ; tout ce
--  que ce fichier crée est noté dans demo_fil.ligne, et
--  030_demo_fil_retirer.sql l'efface d'un coup (puis supprime le schéma).
--
--  Repris de Bouillons/africans-fil-v2/Maquette-fil-AfricanS-v2.html :
--  PERSONNES et MG_AMIS (six amis et l'équipe), STATUTS_AMIS (Africanité),
--  MG.fils (discussions), FICHES (cartes du fil), PARTENAIRES, DUEL_RECU,
--  la liste des notifications, les réactions « gens » des cartes.
--
--  « Vous » de la maquette = chaque compte administrateur (admin, super_admin) :
--  il devient ami des six, reçoit leurs messages, le duel de Kofi et les
--  notifications. Les visiteurs et les autres membres voient les cartes
--  publiques et les annonces des partenaires.
--
--  Rejouable : les identifiants sont fixes (demo_fil.id), un rejeu remet les
--  heures à jour (statuts de 24 h, direct de Kofi, messages non lus). Le
--  relancer chaque jour garde la démonstration vivante (cron du VPS).
--
--  Photos : seeds/demo-fil/*.jpg, crédits dans la maquette (Commons, CC BY,
--  CC BY-SA, CC0, domaine public). Les copier AVANT d'appliquer ce fichier :
--  seeds/030_demo_fil.sh <conteneur du backend>.
--
--  Les comptes n'ont aucun mot de passe connu (empreinte bcrypt tirée au
--  hasard) : personne ne peut s'y connecter.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

CREATE SCHEMA IF NOT EXISTS demo_fil;
CREATE TABLE IF NOT EXISTS demo_fil.ligne (
  table_cible TEXT NOT NULL,
  id          UUID NOT NULL,
  PRIMARY KEY (table_cible, id)
);
CREATE OR REPLACE FUNCTION demo_fil.id(cle TEXT) RETURNS UUID
  LANGUAGE sql IMMUTABLE AS $$ SELECT md5('demo-fil:' || cle)::uuid $$;
CREATE OR REPLACE FUNCTION demo_fil.noter(t TEXT, i UUID) RETURNS VOID
  LANGUAGE sql AS $$ INSERT INTO demo_fil.ligne VALUES (t, i) ON CONFLICT DO NOTHING $$;
CREATE OR REPLACE FUNCTION demo_fil.pays(iso TEXT) RETURNS UUID
  LANGUAGE sql STABLE AS $$ SELECT id FROM shared.pays WHERE code_iso2 = iso LIMIT 1 $$;

-- ── Les personnes ────────────────────────────────────────────────────
CREATE TEMP TABLE demo_gens (cle TEXT PRIMARY KEY, prenom TEXT, nom TEXT, ville TEXT, iso TEXT, lien TEXT, genre TEXT) ON COMMIT DROP;
INSERT INTO demo_gens VALUES
  ('awa',    'Awa',        'Sow',      'Dakar',          'SN', 'resident_afrique', 'femme'),
  ('kofi',   'Kofi',       'Mensah',   'Accra',          'GH', 'resident_afrique', 'homme'),
  ('rose',   'Rose-Laure', 'Joseph',   'Port-au-Prince', 'HT', 'afrodescendant',   'femme'),
  ('sadio',  'Sadio',      'Ndiaye',   'Saint-Louis',    'SN', 'resident_afrique', 'homme'),
  ('nadia',  'Nadia',      'Benali',   'Alger',          'DZ', 'resident_afrique', 'femme'),
  ('themba', 'Themba',     'Khumalo',  'Durban',         'ZA', 'resident_afrique', 'homme'),
  ('equipe', 'L’équipe',   'AfricanS', NULL,             NULL, NULL,               'non_precise');

INSERT INTO iam.utilisateur (id, nom, prenom, email, mot_de_passe_hash, genre, ville, pays_residence_id, pays_origine_id,
                             pays_naissance_id, lien_afrique, etat, email_verifie, est_trouvable, langue_preferee)
SELECT demo_fil.id('membre:' || g.cle), g.nom, g.prenom, g.cle || '@demo.africans-world.org',
       '$2b$12$Qm8rT1vXy3ZpL0aKcN5eJ.w7HdUfGsBiRo4Vt6Ye9Ex2Mn1Pq8Lk.',
       g.genre::iam.genre, g.ville, demo_fil.pays(g.iso), demo_fil.pays(g.iso),
       CASE WHEN g.lien = 'afrodescendant' THEN demo_fil.pays(g.iso) END, g.lien,
       'actif', TRUE, g.cle <> 'equipe', 'fr'
  FROM demo_gens g
ON CONFLICT (id) DO NOTHING;
SELECT demo_fil.noter('iam.utilisateur', demo_fil.id('membre:' || cle)) FROM demo_gens;

INSERT INTO iam.utilisateur_role (utilisateur_id, role_id)
SELECT demo_fil.id('membre:' || g.cle), r.id FROM demo_gens g, iam.role r WHERE r.slug = 'utilisateur'
ON CONFLICT DO NOTHING;

-- « Vous » : les comptes administrateurs réels.
CREATE TEMP TABLE demo_vous ON COMMIT DROP AS
SELECT DISTINCT u.id
  FROM iam.utilisateur u
  JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
  JOIN iam.role r ON r.id = ur.role_id
 WHERE r.slug IN ('admin', 'super_admin') AND u.deleted_at IS NULL
   AND u.email NOT LIKE '%@demo.africans-world.org';

CREATE OR REPLACE FUNCTION pg_temp.m(cle TEXT) RETURNS UUID LANGUAGE sql IMMUTABLE AS $$ SELECT demo_fil.id('membre:' || cle) $$;

-- ── Amitiés : les six entre eux, et chacun avec « vous » ──────────────
WITH six AS (SELECT pg_temp.m(c) AS id FROM unnest(ARRAY['awa','kofi','rose','sadio','nadia','themba']) c),
paires AS (
  SELECT a.id AS x, b.id AS y FROM six a JOIN six b ON a.id < b.id
  UNION SELECT s.id, v.id FROM six s, demo_vous v
)
INSERT INTO social.amitie (id, utilisateur_a_id, utilisateur_b_id, created_at)
SELECT demo_fil.id('amitie:' || LEAST(x, y) || ':' || GREATEST(x, y)), LEAST(x, y), GREATEST(x, y), NOW() - INTERVAL '40 days'
  FROM paires
ON CONFLICT DO NOTHING;
INSERT INTO demo_fil.ligne SELECT 'social.amitie', a.id FROM social.amitie a
 WHERE a.utilisateur_a_id IN (SELECT pg_temp.m(c) FROM unnest(ARRAY['awa','kofi','rose','sadio','nadia','themba']) c)
    OR a.utilisateur_b_id IN (SELECT pg_temp.m(c) FROM unnest(ARRAY['awa','kofi','rose','sadio','nadia','themba']) c)
ON CONFLICT DO NOTHING;

-- ── Discussions (MG.fils) : avec chaque « vous » ──────────────────────
CREATE TEMP TABLE demo_msg (ami TEXT, rang INT, de_moi BOOLEAN, texte TEXT, minutes INT, non_lu BOOLEAN, reac TEXT) ON COMMIT DROP;
INSERT INTO demo_msg VALUES
  ('awa', 1, FALSE, 'Salaam aleekum, sama xarit ! (Bonjour, mon amie !)', 49, FALSE, NULL),
  ('awa', 2, FALSE, 'Tu as vu le défi du jour ?', 48, FALSE, NULL),
  ('awa', 3, TRUE,  'Oui, « Mode afro »… je cherche encore ma tenue.', 45, FALSE, 'rire'),
  ('awa', 4, FALSE, 'La recette de ma grand-mère est dans le fil ! Thiéboudienne, sur Afripulse.', 6, TRUE, NULL),
  ('awa', 5, FALSE, 'On cuisine ensemble samedi ?', 5, TRUE, NULL),
  ('kofi', 1, TRUE,  'Ton duel de culture générale était serré !', 200, FALSE, NULL),
  ('kofi', 2, FALSE, 'Revanche demain ? Je prépare mes questions sur le Ghana.', 23, TRUE, NULL),
  ('rose', 1, FALSE, 'Je t’envoie les photos de Jacmel ce soir.', 90, FALSE, NULL),
  ('rose', 2, TRUE,  'Super, j’ai hâte !', 88, FALSE, 'jadore'),
  ('sadio', 1, TRUE,  'Merci pour la leçon de wolof !', 1440, FALSE, NULL),
  ('sadio', 2, FALSE, 'Avec plaisir. Jamm rekk !', 1430, FALSE, NULL),
  ('nadia', 1, FALSE, 'هل قرأت مقالي عن تيبازة؟ (As-tu lu mon article sur Tipaza ?)', 2900, FALSE, NULL),
  ('themba', 1, FALSE, 'Sawubona, mngane wami ! (Bonjour, mon ami !)', 4401, FALSE, NULL),
  ('themba', 2, FALSE, 'Prêt pour le duel de jeudi ?', 4400, FALSE, NULL);

INSERT INTO social.conversation (id, utilisateur_a_id, utilisateur_b_id, created_at, dernier_message_at)
SELECT demo_fil.id('conv:' || a.ami || ':' || v.id), LEAST(pg_temp.m(a.ami), v.id), GREATEST(pg_temp.m(a.ami), v.id),
       NOW() - INTERVAL '30 days', NOW() - make_interval(mins => a.dernier)
  FROM (SELECT ami, MIN(minutes) AS dernier FROM demo_msg GROUP BY ami) a, demo_vous v
ON CONFLICT (id) DO UPDATE SET dernier_message_at = EXCLUDED.dernier_message_at;
SELECT demo_fil.noter('social.conversation', demo_fil.id('conv:' || a.ami || ':' || v.id))
  FROM (SELECT DISTINCT ami FROM demo_msg) a, demo_vous v;

INSERT INTO social.message (id, conversation_id, expediteur_id, contenu, created_at, lu_at)
SELECT demo_fil.id('msg:' || d.ami || ':' || d.rang || ':' || v.id), demo_fil.id('conv:' || d.ami || ':' || v.id),
       CASE WHEN d.de_moi THEN v.id ELSE pg_temp.m(d.ami) END, d.texte,
       NOW() - make_interval(mins => d.minutes),
       CASE WHEN d.non_lu THEN NULL ELSE NOW() - make_interval(mins => GREATEST(d.minutes - 1, 0)) END
  FROM demo_msg d, demo_vous v
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at, lu_at = EXCLUDED.lu_at;
SELECT demo_fil.noter('social.message', demo_fil.id('msg:' || d.ami || ':' || d.rang || ':' || v.id)) FROM demo_msg d, demo_vous v;

INSERT INTO social.message_reaction (message_id, membre_id, animal)
SELECT demo_fil.id('msg:' || d.ami || ':' || d.rang || ':' || v.id), pg_temp.m(d.ami), d.reac
  FROM demo_msg d, demo_vous v WHERE d.reac IS NOT NULL
ON CONFLICT DO NOTHING;

-- ── Africanité : les statuts des amis (STATUTS_AMIS), 24 h ─────────────
CREATE TEMP TABLE demo_statut (n INT, de TEXT, img TEXT, legende TEXT, heures INT, defi TEXT) ON COMMIT DROP;
INSERT INTO demo_statut VALUES
  (0, 'awa',    'indigo',     'Le bleu de Kayes, teint ce matin.',               2, 'mode'),
  (1, 'awa',    'metier',     'Le métier de ma tante.',                          1, NULL),
  (2, 'kofi',   'thieb',      'Le plat du dimanche, chez ma mère, au village.',  5, 'village'),
  (3, 'sadio',  'balafon',    'Répétition ce soir, venez !',                     3, NULL),
  (4, 'rose',   'kente',      'Le kente de ma grand-mère, Akosua.',              8, 'ancetre'),
  (5, 'nadia',  'djenne',     'Bientôt la fête du crépissage.',                 10, NULL),
  (6, 'nadia',  'crepissage', NULL,                                              9, NULL),
  (7, 'themba', 'marche',     'Samedi au marché du village.',                   12, 'village');
INSERT INTO social.africanite (id, auteur_id, forme, media_url, legende, defi, traitement, created_at, expire_at)
SELECT demo_fil.id('statut:' || s.n), pg_temp.m(s.de), 'image', '/uploads/demo-fil/' || s.img || '.jpg', s.legende, s.defi, 'prete',
       NOW() - make_interval(hours => s.heures), NOW() - make_interval(hours => s.heures) + INTERVAL '24 hours'
  FROM demo_statut s
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at, expire_at = EXCLUDED.expire_at, media_detruit_at = NULL, deleted_at = NULL;
SELECT demo_fil.noter('social.africanite', demo_fil.id('statut:' || n)) FROM demo_statut;

-- Le duel que Kofi vous lance (DUEL_RECU) : « Au village », dimanche 10 h.
INSERT INTO social.duel_defi (id, defi, lanceur_id, adversaire_id, quand, propose_par, etat, created_at)
SELECT demo_fil.id('duel:' || v.id), 'village', pg_temp.m('kofi'), v.id,
       date_trunc('day', NOW()) + make_interval(days => 7 - EXTRACT(DOW FROM NOW())::int) + INTERVAL '10 hours',
       pg_temp.m('kofi'), 'attente', NOW() - INTERVAL '3 hours'
  FROM demo_vous v
ON CONFLICT (id) DO UPDATE SET quand = EXCLUDED.quand, etat = 'attente', created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('social.duel_defi', demo_fil.id('duel:' || id)) FROM demo_vous;

-- ── Cartes du fil (FICHES) ────────────────────────────────────────────

-- Publications libres : m1 (Nadia), mv1 (Awa).
INSERT INTO social.publication (id, auteur_id, texte, pays_id, audience, etat, created_at, updated_at)
VALUES
  (demo_fil.id('pub:m1'), pg_temp.m('nadia'), 'Jour de marché avec @Awa. On est venu pour trois oignons, on repart avec des nouvelles de toute la ville. #Teranga #Solidarité', demo_fil.pays('ML'), 'public', 'publiee', NOW() - INTERVAL '7 hours', NOW()),
  (demo_fil.id('pub:mv1'), pg_temp.m('awa'), 'Quarante ans que ma tante tisse. Regardez ses mains : on dirait qu’elles parlent. #Savoirfaire', demo_fil.pays('SN'), 'public', 'publiee', NOW() - INTERVAL '9 hours', NOW())
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('social.publication', demo_fil.id(k)) FROM unnest(ARRAY['pub:m1','pub:mv1']) k;
INSERT INTO social.publication_media (id, publication_id, rang, sorte, fichier, texte_alt, largeur, hauteur, traitement)
VALUES
  (demo_fil.id('pubmedia:m1'), demo_fil.id('pub:m1'), 0, 'photo', 'de000000-0000-4000-8000-00000000f002.jpg', 'Charrettes et étals sous un arbre, devant une mosquée en terre', 900, 598, 'prete'),
  (demo_fil.id('pubmedia:mv1'), demo_fil.id('pub:mv1'), 0, 'photo', 'de000000-0000-4000-8000-00000000f001.jpg', 'Les mains d’une tisserande sur un métier à tisser', 900, 1202, 'prete')
ON CONFLICT (id) DO NOTHING;
INSERT INTO social.mention (id, publication_id, membre_id, jeton)
VALUES (demo_fil.id('mention:m1'), demo_fil.id('pub:m1'), pg_temp.m('awa'), 'Awa') ON CONFLICT DO NOTHING;
INSERT INTO social.publication_tag (publication_id, tag, libelle) VALUES
  (demo_fil.id('pub:m1'), 'teranga', 'Teranga'), (demo_fil.id('pub:m1'), 'solidarite', 'Solidarité'),
  (demo_fil.id('pub:mv1'), 'savoirfaire', 'Savoirfaire')
ON CONFLICT DO NOTHING;

-- Lexique d'AfroLang : « merci » (mot1, mot2) et « hospitalité » (le mot du jour).
INSERT INTO afrolang.mot_lexique (id, auteur_id, signification, langue, mot, exemple, etat, decide_at, created_at)
VALUES
  (demo_fil.id('mot:jerejef'), pg_temp.m('sadio'), 'merci', 'Wolof', 'Jërëjëf', NULL, 'valide', NOW() - INTERVAL '5 hours', NOW() - INTERVAL '5 hours'),
  (demo_fil.id('mot:mesi'),    pg_temp.m('rose'),  'merci', 'Créole haïtien', 'Mèsi', NULL, 'valide', NOW() - INTERVAL '5 hours', NOW() - INTERVAL '6 hours'),
  (demo_fil.id('mot:inice'),   pg_temp.m('awa'),   'merci', 'Bambara', 'I ni cé', NULL, 'valide', NOW() - INTERVAL '5 hours', NOW() - INTERVAL '6 hours'),
  (demo_fil.id('mot:teranga'), pg_temp.m('sadio'), 'l’hospitalité : l’art de recevoir l’autre comme un des siens', 'Wolof', 'Teranga',
   'Dans cette maison, la teranga n’est pas un mot, c’est une habitude.', 'valide', NOW() - INTERVAL '20 hours', NOW() - INTERVAL '20 hours')
ON CONFLICT (id) DO UPDATE SET decide_at = EXCLUDED.decide_at, created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('afrolang.mot_lexique', demo_fil.id(k)) FROM unnest(ARRAY['mot:jerejef','mot:mesi','mot:inice','mot:teranga']) k;

-- Codimoi : proverbes p1, p2, le proverbe de la colonne, et le manuscrit (o1).
INSERT INTO culture.codimoi (id, type, contenu, explication, pays_id, groupe_ethnique, image_couverture_url, etat, cree_par, created_at)
VALUES
  (demo_fil.id('codimoi:p1'), 'proverbe_adage', 'Toute calebasse a son couvercle.', 'Chacun finit par rencontrer la personne qui lui correspond.', demo_fil.pays('SN'), 'Wolof', NULL, 'publie', pg_temp.m('awa'), NOW() - INTERVAL '50 hours'),
  (demo_fil.id('codimoi:p2'), 'proverbe_adage', 'La vache bouscule son veau, mais ne le hait pas.', 'Les parents punissent leurs enfants sans jamais cesser de les aimer.', demo_fil.pays('GN'), 'Peul', NULL, 'publie', pg_temp.m('kofi'), NOW() - INTERVAL '75 hours'),
  (demo_fil.id('codimoi:seul'), 'proverbe_adage', 'Seul, on va plus vite ; ensemble, on va plus loin.', 'Proverbe africain', NULL, NULL, NULL, 'publie', pg_temp.m('equipe'), NOW() - INTERVAL '6 days'),
  (demo_fil.id('codimoi:o1'), 'ressource_historique', 'Tables d’astronomie de Tombouctou : un manuscrit où l’on calculait déjà la course des astres.', 'Photo : Elias Altmimi, domaine public.', demo_fil.pays('ML'), NULL, '/uploads/demo-fil/manuscrit.jpg', 'publie', pg_temp.m('equipe'), NOW() - INTERVAL '130 hours')
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('culture.codimoi', demo_fil.id(k)) FROM unnest(ARRAY['codimoi:p1','codimoi:p2','codimoi:seul','codimoi:o1']) k;

-- FactCheck : v1, v2 et le vrai ou faux de la colonne.
INSERT INTO governance.factcheck (id, contenu, pays_id, source_originale, verdict, etat, cree_par, prejuge_titre, realite_titre, realite_description, type_publication, created_at)
VALUES
  (demo_fil.id('fc:v1'), 'Le Soudan en compte davantage : plus de 200, surtout autour de Méroé, contre environ 120 en Égypte.', demo_fil.pays('SD'),
   'UNESCO, Sites archéologiques de l’île de Méroé', 'faux', 'publie', pg_temp.m('equipe'),
   'Les pyramides n’existent qu’en Égypte.', 'Le Soudan en compte davantage.',
   'Le Soudan en compte davantage : plus de 200, surtout autour de Méroé, contre environ 120 en Égypte.', 'on_dit', NOW() - INTERVAL '20 hours'),
  (demo_fil.id('fc:v2'), 'Le swahili est une langue de plus de dix pays : Kenya, Tanzanie, Ouganda, RD Congo, Rwanda, Burundi…', demo_fil.pays('KE'),
   NULL, 'faux', 'publie', pg_temp.m('equipe'),
   'Le swahili n’est parlé qu’au Kenya.', 'C’est une langue de plus de dix pays.',
   'C’est une langue de plus de dix pays, de la Tanzanie à la RD Congo.', 'on_dit', NOW() - INTERVAL '33 hours'),
  (demo_fil.id('fc:nil'), 'Du Burundi à l’Égypte, onze pays partagent les eaux du bassin du Nil.', NULL,
   NULL, 'vrai', 'publie', pg_temp.m('equipe'),
   'Le bassin du Nil s’étend sur onze pays.', 'Onze pays partagent ses eaux.',
   'Du Burundi à l’Égypte, onze pays partagent ses eaux.', 'on_dit', NOW() - INTERVAL '3 days')
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('governance.factcheck', demo_fil.id(k)) FROM unnest(ARRAY['fc:v1','fc:v2','fc:nil']) k;

-- IdeaForces : l'idée de Rose (i1).
INSERT INTO governance.idea_force (id, titre, pays_id, description_generale, details_proposition, categorie_proposition, etat, nombre_soutiens, cree_par, created_at)
VALUES (demo_fil.id('idee:i1'), 'Une heure de langue maternelle par semaine dans chaque école', demo_fil.pays('SN'),
        'Les enfants apprennent mieux quand ils comprennent la langue du maître.',
        'Une heure par semaine, dans la langue de la maison : lire, chanter, raconter. Les maîtres sont formés par les associations de la ville.',
        'education_formation', 'publie', 42, pg_temp.m('rose'), NOW() - INTERVAL '15 hours')
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('governance.idea_force', demo_fil.id('idee:i1'));

-- Goodways : la bonne pratique de Nadia (b1).
INSERT INTO governance.bad_habit (id, titre, pays_id, ville_quartier_zone, description_generale, details_problematique, categorie_probleme, type_pratique, impact,
                                  preuves_photos, etat, cree_par, created_at)
VALUES (demo_fil.id('gw:b1'), 'Toute la ville au crépissage', demo_fil.pays('ML'), 'Djenné',
        'Une fois par an, chacun apporte sa part de terre. Le bâtiment tient parce que tout le monde s’en occupe.',
        'La fête du crépissage réunit toute la ville autour de la grande mosquée : les uns gâchent la terre, les autres la portent, les plus agiles la posent.',
        'solidarite', 'bonne', 'exemplaire', ARRAY['/uploads/demo-fil/crepissage.jpg'], 'publie', pg_temp.m('nadia'), NOW() - INTERVAL '80 hours')
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('governance.bad_habit', demo_fil.id('gw:b1'));

-- AfroZMarket : la demande de Kofi (a1).
INSERT INTO marketplace.annonce (id, titre, description, type_operation, sens, ville, type_contact, etat, cree_par, expire_at, created_at, type_annonceur)
VALUES (demo_fil.id('annonce:a1'), 'Je cherche 200 kg de beurre de karité', 'Non raffiné, livraison à Accra avant mars.', 'vente', 'demande', 'Accra',
        'messagerie_plateforme', 'publiee', pg_temp.m('kofi'), NOW() + INTERVAL '400 hours', NOW() - INTERVAL '14 hours', 'particulier')
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at, expire_at = EXCLUDED.expire_at;
SELECT demo_fil.noter('marketplace.annonce', demo_fil.id('annonce:a1'));

-- Africalive : la Nuit des langues (e1), l'atelier kente EN COURS (e2), la soirée contes et kora (cc1).
INSERT INTO media_content.evenement (id, titre, description, pays_id, ville, date_heure_debut, date_heure_fin, format, lien_en_ligne, etat, cree_par, suivi, image_couverture_url, created_at)
VALUES
  (demo_fil.id('ev:e1'), 'La Nuit des langues', 'Un mot dans votre langue, une perle qui s’allume. Proposition, date à confirmer.', NULL, NULL,
   '2027-02-21 13:00:00+00', '2027-02-21 23:00:00+00', 'en_ligne', NULL, 'publie', pg_temp.m('equipe'), 'africalive', NULL, NOW() - INTERVAL '36 hours'),
  (demo_fil.id('ev:e2'), 'Atelier kente, en direct du métier', 'Kofi montre comment on monte la chaîne. Questions bienvenues.', demo_fil.pays('GH'), 'Kumasi',
   NOW() - INTERVAL '25 minutes', NOW() + INTERVAL '95 minutes', 'en_ligne', NULL, 'publie', pg_temp.m('kofi'), 'africalive', '/uploads/demo-fil/kente.jpg', NOW() - INTERVAL '1 hour'),
  (demo_fil.id('ev:cc1'), 'Soirée contes et kora', 'Au centre culturel, samedi soir. Entrée libre.', demo_fil.pays('BF'), 'Ouagadougou',
   '2027-01-09 19:00:00+00', '2027-01-09 22:00:00+00', 'presentiel', 'https://www.africans-world.org/centres', 'publie', pg_temp.m('equipe'), 'page', NULL, NOW() - INTERVAL '22 hours')
ON CONFLICT (id) DO UPDATE SET date_heure_debut = EXCLUDED.date_heure_debut, date_heure_fin = EXCLUDED.date_heure_fin, created_at = EXCLUDED.created_at;
SELECT demo_fil.noter('media_content.evenement', demo_fil.id(k)) FROM unnest(ARRAY['ev:e1','ev:e2','ev:cc1']) k;

-- Afroconnect : Themba cherche Mariama (f1).
INSERT INTO retrouve_amis.avis_recherche (id, auteur_id, nom_recherche, ville, pays_id, periode_debut, periode_fin, description, etat, est_public,
                                         date_publication_publique, genre_recherche, type_relation, ecole_rencontre, ville_rencontre, created_at, slug)
VALUES (demo_fil.id('avis:f1'), pg_temp.m('themba'), 'Mariama', 'Abidjan', demo_fil.pays('CI'), 1998, 1998,
        'École primaire de Treichville, vers 1998. Elle dessinait sur tous ses cahiers.', 'actif', TRUE, NOW() - INTERVAL '55 hours',
        'femme', 'amis_ecole', 'École primaire de Treichville', 'Abidjan', NOW() - INTERVAL '55 hours', 'mariama-treichville')
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at, date_publication_publique = EXCLUDED.date_publication_publique, slug = COALESCE(retrouve_amis.avis_recherche.slug, EXCLUDED.slug);
SELECT demo_fil.noter('retrouve_amis.avis_recherche', demo_fil.id('avis:f1'));

-- Afripulse : Awa partage la thiéboudienne (plat1), l'équipe Djenné (l1) et Gorée (g1),
-- quand les fiches existent (seed 016).
INSERT INTO country_profile.partage_element (id, type_objet, objet_id, utilisateur_id, legende, created_at)
SELECT demo_fil.id('partage:' || x.cle), x.type::country_profile.type_objet_contribution, x.objet, pg_temp.m(x.qui), x.legende, NOW() - make_interval(hours => x.h)
  FROM (
    SELECT 'plat1' AS cle, 'recette_culinaire' AS type, (SELECT id FROM country_profile.recette_culinaire WHERE deleted_at IS NULL AND unaccent(lower(titre)) ~ '(thieb|ceeb)' LIMIT 1) AS objet,
           'awa' AS qui, 'La recette de ma grand-mère. Un peu de tamarin à la fin, et tout change.' AS legende, 30 AS h
    UNION ALL
    SELECT 'l1', 'site_touristique', (SELECT id FROM country_profile.site_touristique WHERE deleted_at IS NULL AND unaccent(lower(nom)) LIKE '%djenne%' LIMIT 1),
           'equipe', 'Chaque année, les habitants la recrépissent ensemble.', 40
    UNION ALL
    SELECT 'g1', 'site_touristique', (SELECT id FROM country_profile.site_touristique WHERE deleted_at IS NULL AND unaccent(lower(nom)) LIKE '%goree%' LIMIT 1),
           'equipe', 'Un lieu de mémoire de la traite des personnes mises en esclavage. On y vient pour se souvenir.', 120
  ) x
 WHERE x.objet IS NOT NULL
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at;
INSERT INTO demo_fil.ligne SELECT 'country_profile.partage_element', id FROM country_profile.partage_element
 WHERE id IN (demo_fil.id('partage:plat1'), demo_fil.id('partage:l1'), demo_fil.id('partage:g1')) ON CONFLICT DO NOTHING;

-- ── Les réactions des cartes (« gens ») ───────────────────────────────
INSERT INTO social.reaction (type_objet, objet_id, membre_id, animal)
SELECT r.t, r.o, pg_temp.m(r.qui), r.animal
  FROM (VALUES
    ('mot_lexique', demo_fil.id('mot:jerejef'), 'rose', 'jadore'), ('mot_lexique', demo_fil.id('mot:jerejef'), 'awa', 'jaime'),
    ('factcheck', demo_fil.id('fc:v1'), 'kofi', 'emerveille'),
    ('codimoi', demo_fil.id('codimoi:p1'), 'sadio', 'rire'), ('codimoi', demo_fil.id('codimoi:p2'), 'nadia', 'tendresse'),
    ('ideaforces', demo_fil.id('idee:i1'), 'themba', 'force'),
    ('publication', demo_fil.id('pub:m1'), 'awa', 'rire'), ('publication', demo_fil.id('pub:m1'), 'kofi', 'tendresse'),
    ('publication', demo_fil.id('pub:mv1'), 'rose', 'tendresse'),
    ('goodhabits', demo_fil.id('gw:b1'), 'sadio', 'force'), ('goodhabits', demo_fil.id('gw:b1'), 'awa', 'fierte')
  ) AS r(t, o, qui, animal)
ON CONFLICT DO NOTHING;

-- ── Les partenaires (PARTENAIRES) : trois annonces, toute l'Afrique ───
CREATE TEMP TABLE demo_part (cle TEXT, nom TEXT, accroche TEXT, texte TEXT, bouton TEXT) ON COMMIT DROP;
INSERT INTO demo_part VALUES
  ('pub1', 'Coopérative de l’arbre à karité', 'Un savon, trois villages.', 'Voyez qui le fabrique, et achetez-le directement aux femmes de la coopérative.', 'Voir la coopérative'),
  ('pub2', 'Fondation Lire au village', 'Mille livres pour vingt écoles.', 'Offrez un livre en langue nationale : il part avec le prochain camion.', 'Offrir un livre'),
  ('pub3', 'Transports du Sahel', 'Dakar – Bamako, deux fois par semaine.', 'Fret groupé pour les petites entreprises de la ZLECAf.', 'Demander un devis');
INSERT INTO iam.organisation (id, denomination, cree_par, created_at)
SELECT demo_fil.id('org:' || cle), nom, pg_temp.m('equipe'), NOW() - INTERVAL '20 days' FROM demo_part
ON CONFLICT (id) DO NOTHING;
INSERT INTO iam.partenariat (id, organisation_id, type_partenariat, description, actif, statut, demandeur_id, decide_at, created_at)
SELECT demo_fil.id('partenariat:' || cle), demo_fil.id('org:' || cle), 'partenaire', accroche, TRUE, 'actif', pg_temp.m('equipe'), NOW() - INTERVAL '19 days', NOW() - INTERVAL '20 days'
  FROM demo_part
ON CONFLICT (id) DO NOTHING;
INSERT INTO iam.publicite (id, partenariat_id, titre, texte, lien_url, libelle_bouton, date_debut, date_fin, toute_afrique, etat, cree_par, valide_at, created_at)
SELECT demo_fil.id('publicite:' || cle), demo_fil.id('partenariat:' || cle), nom || ' : ' || accroche, texte,
       'https://www.africans-world.org/a-propos/partenaires', bouton, CURRENT_DATE - 1, CURRENT_DATE + 88, TRUE, 'approuvee',
       pg_temp.m('equipe'), NOW() - INTERVAL '2 days', NOW() - INTERVAL '3 days'
  FROM demo_part
ON CONFLICT (id) DO UPDATE SET date_debut = EXCLUDED.date_debut, date_fin = EXCLUDED.date_fin, etat = 'approuvee';
SELECT demo_fil.noter('iam.organisation', demo_fil.id('org:' || cle)), demo_fil.noter('iam.partenariat', demo_fil.id('partenariat:' || cle)),
       demo_fil.noter('iam.publicite', demo_fil.id('publicite:' || cle)) FROM demo_part;

-- ── Les notifications de la cloche (maquette), pour chaque « vous » ────
CREATE TEMP TABLE demo_notif (n INT, type TEXT, acteur TEXT, message TEXT, lien TEXT, heures INT, lu BOOLEAN) ON COMMIT DROP;
INSERT INTO demo_notif VALUES
  (1, 'jeu_ligue', NULL, 'Vous montez de division : 1er de la ligue Niger cette semaine.', '/activites/ligue', 17, FALSE),
  (2, 'jeu.duel_propose', 'kofi', 'Kofi Mensah vous propose un duel : quiz Afripulse, 5 questions, 48 h pour jouer.', '/activites', 2, FALSE),
  (3, 'africanite.reaction', 'rose', 'Rose-Laure Joseph adore votre photo : « Le marché de Kano au petit matin ».', '/', 5, FALSE),
  (4, 'partage.cartes', 'awa', 'Awa Sow a partagé 2 cartes avec vous : un proverbe wolof et la recette du thiéboudienne.', '/', 9, TRUE),
  (5, 'rendez_vous.accepte', 'sadio', 'Sadio Ndiaye a accepté votre rendez-vous : jeudi, 15 h, en visio.', '/', 48, TRUE),
  (6, 'engagement.badge_debloque', NULL, 'Badge débloqué : Passeur de mots. 10 mots publiés au lexique d’AfroLang.', '/mon-compte/engagement', 72, TRUE),
  (7, 'jeu.duel_gagne', 'themba', 'Duel gagné contre Themba Khumalo : 4 à 2, Pose le pays.', '/activites', 144, TRUE),
  (8, 'jeu.duel_expire', 'nadia', 'Votre duel avec Nadia Benali a expiré : il n’a pas été joué dans les 48 h.', '/activites', 216, TRUE),
  (9, 'africalive.video_publiee', NULL, 'Votre vidéo est publiée sur Africalive : « Les tisserands de Ségou ».', '/evenements/videos', 336, TRUE);
INSERT INTO arbre_genealogique.notifications (id, destinataire_id, type, message, lien_action, lu, created_at, acteur_id)
SELECT demo_fil.id('notif:' || d.n || ':' || v.id), v.id, d.type, d.message, d.lien, d.lu, NOW() - make_interval(hours => d.heures),
       CASE WHEN d.acteur IS NOT NULL THEN pg_temp.m(d.acteur) END
  FROM demo_notif d, demo_vous v
ON CONFLICT (id) DO UPDATE SET created_at = EXCLUDED.created_at, lu = EXCLUDED.lu, reporte_a = NULL;
SELECT demo_fil.noter('arbre_genealogique.notifications', demo_fil.id('notif:' || d.n || ':' || v.id)) FROM demo_notif d, demo_vous v;

COMMIT;
