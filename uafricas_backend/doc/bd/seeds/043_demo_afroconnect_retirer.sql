-- Retire les dix-neuf avis de 043_demo_afroconnect.sql et leurs auteurs. Mariama part avec le seed 030.
BEGIN;
CREATE TEMP TABLE da ON COMMIT DROP AS SELECT a.id, a.auteur_id FROM retrouve_amis.avis_recherche a
  JOIN demo_fil.ligne l ON l.table_cible = 'retrouve_amis.avis_recherche' AND l.id = a.id JOIN iam.utilisateur u ON u.id = a.auteur_id WHERE u.email LIKE 'afc-%@demo.africans-world.org';
DELETE FROM social.reaction WHERE type_objet = 'avis_recherche' AND objet_id IN (SELECT id FROM da);
DELETE FROM retrouve_amis.avis_recherche WHERE id IN (SELECT id FROM da);
UPDATE iam.utilisateur SET etat = 'supprime', deleted_at = NOW() WHERE id IN (SELECT auteur_id FROM da);
DELETE FROM demo_fil.ligne WHERE id IN (SELECT id FROM da UNION SELECT auteur_id FROM da);
COMMIT;
