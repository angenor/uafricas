-- ════════════════════════════════════════════════════════════════════
-- 030_demo_fil_retirer.sql — Retire d'un coup les données de 030_demo_fil.sql
-- ════════════════════════════════════════════════════════════════════
--
--  Efface tout ce que 030 a noté dans demo_fil.ligne, ce qui en dépend
--  (réactions, lectures, mentions…), puis le schéma demo_fil. Les photos
--  restent sous uploads/demo-fil/ et COFFRE_DIR/fil/de000000-… : les
--  effacer à la main (voir 030_demo_fil.sh).
-- ════════════════════════════════════════════════════════════════════

BEGIN;

CREATE TEMP TABLE demo_membres ON COMMIT DROP AS
SELECT id FROM demo_fil.ligne WHERE table_cible = 'iam.utilisateur';

-- Ce que d'autres membres ont fait sur ces contenus ou avec ces personnes.
DELETE FROM social.reaction r USING demo_fil.ligne l WHERE r.objet_id = l.id;
DELETE FROM social.reaction WHERE membre_id IN (SELECT id FROM demo_membres);
DELETE FROM social.message_reaction WHERE membre_id IN (SELECT id FROM demo_membres)
   OR message_id IN (SELECT m.id FROM social.message m JOIN demo_fil.ligne l ON l.table_cible = 'social.conversation' AND l.id = m.conversation_id);
DELETE FROM social.message WHERE conversation_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.conversation');
DELETE FROM social.conversation WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.conversation');
DELETE FROM social.mention WHERE publication_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.publication') OR membre_id IN (SELECT id FROM demo_membres);
DELETE FROM social.publication_tag WHERE publication_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.publication');
DELETE FROM social.publication_media WHERE publication_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.publication');
DELETE FROM social.publication_lecteur WHERE publication_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.publication');
DELETE FROM social.publication WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.publication');
DELETE FROM social.africanite WHERE auteur_id IN (SELECT id FROM demo_membres);
DELETE FROM social.duel_defi WHERE lanceur_id IN (SELECT id FROM demo_membres) OR adversaire_id IN (SELECT id FROM demo_membres);
DELETE FROM arbre_genealogique.notifications WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'arbre_genealogique.notifications')
   OR acteur_id IN (SELECT id FROM demo_membres);
DELETE FROM social.encart_du_jour e USING demo_fil.ligne l WHERE e.contenu_id = l.id;
DELETE FROM social.garde g USING demo_fil.ligne l WHERE g.contenu_id = l.id;

DELETE FROM iam.publicite_pays WHERE publicite_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'iam.publicite');
DELETE FROM iam.publicite WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'iam.publicite');
DELETE FROM iam.partenariat WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'iam.partenariat');
DELETE FROM iam.organisation WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'iam.organisation');
DELETE FROM country_profile.partage_element WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'country_profile.partage_element');
DELETE FROM retrouve_amis.avis_recherche WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'retrouve_amis.avis_recherche');
DELETE FROM media_content.evenement_rappel WHERE evenement_id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'media_content.evenement');
DELETE FROM media_content.evenement WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'media_content.evenement');
DELETE FROM marketplace.annonce WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'marketplace.annonce');
DELETE FROM governance.bad_habit WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'governance.bad_habit');
DELETE FROM governance.idea_force WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'governance.idea_force');
DELETE FROM governance.factcheck WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'governance.factcheck');
DELETE FROM culture.codimoi WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'culture.codimoi');
DELETE FROM afrolang.mot_lexique WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'afrolang.mot_lexique');
DELETE FROM social.amitie WHERE id IN (SELECT id FROM demo_fil.ligne WHERE table_cible = 'social.amitie');

-- Les comptes : désactivés et effacés (soft) s'il reste une trace ailleurs.
DELETE FROM iam.utilisateur_role WHERE utilisateur_id IN (SELECT id FROM demo_membres);
UPDATE iam.utilisateur SET etat = 'supprime', deleted_at = NOW(), est_trouvable = FALSE WHERE id IN (SELECT id FROM demo_membres);

DROP SCHEMA demo_fil CASCADE;

COMMIT;
