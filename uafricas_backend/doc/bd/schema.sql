-- ============================================================================
-- PLATEFORME AFRICANS-WORLD
-- Schéma de Base de Données PostgreSQL
-- Architecture : Monolith-First, Microservice-Ready
-- ============================================================================
--
-- PRINCIPE D'ARCHITECTURE
-- ───────────────────────
-- Chaque SCHEMA PostgreSQL représente un bounded context (futur microservice).
-- En phase monolithe, les FK inter-schemas garantissent l'intégrité.
-- Lors du découpage, ces FK (regroupées dans 13_contraintes_inter_schemas.sql)
-- seront remplacées par des appels API ; chaque schema deviendra une base
-- indépendante.
--
-- SCHEMAS (BOUNDED CONTEXTS)
-- ──────────────────────────
--   shared          → Référentiels partagés (pays, domaines, catégories, tags, médias)
--   iam             → Identité & Accès (utilisateurs, rôles, permissions, organisations)
--   marketplace     → Marché Africain (annonces)
--   exchange        → Programmes d'échange
--   innovation      → Innovations, projets, africantives
--   culture         → Centres culturels, Codi-Moi
--   afrolang        → Visioconférence WebRTC (apprentissage langues africaines)
--   media_content   → Radio/Télé, livres, événements, MOOC
--   governance      → Gouvernance citoyenne (FactCheck, Goodhabits, IdeaForces)
--   country_profile → Fiches pays
--   retrouve_amis   → Retrouver des amis perdus de vue
--
-- CONVENTIONS
-- ───────────
--   • PK        : UUID v4 générée côté base (uuid_generate_v4)
--   • Temps     : TIMESTAMPTZ partout (fuseaux horaires)
--   • Soft del. : colonne deleted_at nullable
--   • Audit     : created_at / updated_at sur toute table mutable
--   • Nommage   : snake_case, vocabulaire français aligné sur le domaine métier
--   • [xref]    : commentaire signalant une référence inter-schemas
--                  (→ deviendra un appel API lors du split microservice)
--
-- STRUCTURE DES FICHIERS
-- ──────────────────────
--   schemas/
--   ├── 00_extensions.sql                  Extensions PostgreSQL
--   ├── 01_schemas.sql                     Création des schemas
--   ├── 02_fonctions.sql                   Fonctions utilitaires
--   ├── 03_shared.sql                      Référentiels partagés
--   ├── 04_iam.sql                         Identité & Accès
--   ├── 05_marketplace.sql                 Marché Africain
--   ├── 06_exchange.sql                    Programmes d'échange, Écoles partenaires, Facultés INUDA
--   ├── 07_innovation.sql                  Innovations & Projets
--   ├── 08_culture.sql                     Culture, Codi-Moi
--   ├── 08b_afrolang.sql                   Afrolang — Visioconférence WebRTC
--   ├── 09_media_content.sql               Radio/Télé, Livres, Events, MOOC
--   ├── 10_governance.sql                  Gouvernance Citoyenne
--   ├── 11_country_profile.sql             Fiches pays
--   ├── 12_audit.sql                       Journal d'audit
--   ├── 13_contraintes_inter_schemas.sql   FK cross-boundary (à supprimer lors du split)
--   ├── 14_triggers.sql                    Triggers updated_at
--   └── 15_seed.sql                        Données de référence
-- ============================================================================


-- ════════════════════════════════════════════════════════════════════════════
-- PHASE 1 : Infrastructure
-- ════════════════════════════════════════════════════════════════════════════

\ir schemas/00_extensions.sql
\ir schemas/01_schemas.sql
\ir schemas/02_fonctions.sql


-- ════════════════════════════════════════════════════════════════════════════
-- PHASE 2 : Tables par bounded context (ordre respectant les dépendances)
-- ════════════════════════════════════════════════════════════════════════════

\ir schemas/03_shared.sql
-- Catégories du marché : shared.categorie n'en portait aucune de contexte
-- 'annonce', ce qui rendait la publication impossible (catégorie obligatoire,
-- sélecteur vide).
\ir schemas/03b_shared_categories_annonce.sql
\ir schemas/04_iam.sql
\ir schemas/04b_iam_expertise.sql
\ir schemas/04b_iam_biblio_demande.sql
\ir schemas/04c_iam_verification_email.sql
\ir schemas/04d_iam_note_expertise.sql
\ir schemas/04e_iam_signalement_profil.sql
\ir schemas/04f_iam_compte_verifie_admin.sql
\ir schemas/04g_iam_biblio_interactions.sql
\ir schemas/05_marketplace.sql
\ir schemas/05b_marketplace_annonceur.sql
\ir schemas/05c_marketplace_secteur_opportunite.sql
\ir schemas/06_exchange.sql
\ir schemas/06b_exchange_candidatures.sql
\ir schemas/06c_exchange_programme_champs_libres.sql
\ir schemas/07_innovation.sql
\ir schemas/07b_innovation_africantive_contacts.sql
\ir schemas/08_culture.sql
\ir schemas/08b_afrolang.sql
\ir schemas/08c_afrolang_passation_moderation.sql
\ir schemas/08h_afrolang_groupe_ethnique_libre.sql
\ir schemas/08i_afrolang_signalement_salle.sql
\ir schemas/08d_culture_type_centre.sql
\ir schemas/08e_culture_programmation_image.sql
\ir schemas/08f_culture_programmation_inscription.sql
\ir schemas/08g_culture_inscription_infos.sql
\ir schemas/09_media_content.sql
\ir schemas/09b_media_content_evenements_streaming.sql
\ir schemas/09c_media_content_evenement_contact.sql
\ir schemas/09d_media_content_programme_chaine.sql
\ir schemas/09e_media_content_evenement_enregistrement.sql
\ir schemas/09f_media_content_medias_fichiers.sql
\ir schemas/09g_media_content_split_programmes.sql
\ir schemas/09h_media_content_formation_chapitres_lecons.sql
\ir schemas/09i_media_content_formation_objectif_certif.sql
\ir schemas/09j_media_content_editorial.sql
\ir schemas/09k_media_content_interactions.sql
\ir schemas/09l_media_content_propositions.sql
\ir schemas/09m_media_content_codetention.sql
\ir schemas/09n_media_content_programmation.sql
\ir schemas/09o_media_content_chaine_tv_origine.sql
\ir schemas/09p_media_content_contacts_supports.sql
\ir schemas/09q_media_content_emissions_episodes.sql
\ir schemas/09r_media_content_support_thematiques_territoires.sql
\ir schemas/09s_media_content_thematiques_grille.sql
\ir schemas/09t_media_content_equipes_periodicite.sql
\ir schemas/09u_media_content_lignes_editoriales_ati.sql
\ir schemas/09v_media_content_chaine_thematique.sql
\ir schemas/10_governance.sql
\ir schemas/10f_governance_factcheck_volets_reactions.sql
\ir schemas/10g_governance_factcheck_signalement.sql
\ir schemas/10h_governance_factcheck_type_preuve.sql
\ir schemas/10i_governance_ideaforces_categories.sql
\ir schemas/10j_governance_ideaforces_modalites.sql
\ir schemas/10k_governance_partage_contribution.sql
\ir schemas/10l_governance_badhabit_preuves_identite.sql
\ir schemas/11_country_profile.sql
\ir schemas/11b_country_profile_contributions.sql
\ir schemas/11c_country_profile_afripulse.sql
\ir schemas/11d_country_profile_sites_enrichis.sql
\ir schemas/11e_country_profile_infos_voyage.sql
\ir schemas/11f_country_profile_sites_photos_lien.sql
\ir schemas/11g_country_profile_secteurs_enrichis.sql
\ir schemas/11h_country_profile_reactions_partages.sql
\ir schemas/11i_country_profile_recettes_culinaires.sql
\ir schemas/11j_country_profile_signalement_contributions.sql
\ir schemas/11k_country_profile_reactions_partages_elements.sql
\ir schemas/11l_country_profile_symboles_nationaux.sql
\ir schemas/11m_country_profile_drapeaux_svg.sql
-- 11n n'est PAS ici : ce n'est pas une migration de structure mais un INSERT
-- qui lit `iam.role` et `iam.permission`. En phase 2, les deux tables sont
-- encore vides — son SELECT ne ramenait aucune ligne et le `ON CONFLICT DO
-- NOTHING` rendait ce silence indétectable. Déplacée en phase 5, après 04h.
\ir schemas/16_retrouve_amis.sql
\ir schemas/23_arbre_genealogique.sql
\ir schemas/24_matching.sql
\ir schemas/25_collaboration.sql
\ir schemas/26_notifications.sql
\ir schemas/27_vidafrica.sql
\ir schemas/27b_vidafrica_contributions_membres.sql
\ir schemas/27c_vidafrica_proposition_infos.sql
\ir schemas/27d_vidafrica_reactions_partages.sql
\ir schemas/27e_vidafrica_pistes_collaboratif.sql
\ir schemas/27f_vidafrica_langue_originale.sql
\ir schemas/29_social.sql
\ir schemas/30_social_conversation_annonce.sql
\ir schemas/31_social_rendez_vous.sql
\ir schemas/32_social_partage_profil.sql
\ir schemas/36_social_africanite.sql


-- ════════════════════════════════════════════════════════════════════════════
-- PHASE 3 : Transversal
-- ════════════════════════════════════════════════════════════════════════════

\ir schemas/12_audit.sql


-- ════════════════════════════════════════════════════════════════════════════
-- PHASE 4 : Contraintes inter-schemas
-- ────────────────────────────────────
-- Ces FK seront SUPPRIMÉES lors du découpage en microservices.
-- Chaque service conservera l'UUID et résoudra la référence via API.
-- ════════════════════════════════════════════════════════════════════════════

\ir schemas/13_contraintes_inter_schemas.sql


-- ════════════════════════════════════════════════════════════════════════════
-- PHASE 5 : Triggers & Données initiales
-- ════════════════════════════════════════════════════════════════════════════

\ir schemas/14_triggers.sql
\ir schemas/15_seed.sql

-- Catalogue de permissions du back-office et attribution aux rôles.
-- APRÈS 15_seed : il complète le catalogue que celui-ci amorce, et rattache
-- au rôle Administrateur, que 15_seed crée sans lui donner aucun droit.
\ir schemas/04h_iam_permissions_backoffice.sql

-- Rattache `fiche_pays.gerer` au rôle Administrateur. APRÈS 15_seed (qui crée
-- le rôle) et APRÈS 04h (qui crée la permission) : c'est un INSERT … SELECT,
-- il lui faut les deux lignes en base pour produire le moindre effet.
\ir schemas/11n_country_profile_permission_admin.sql
\ir schemas/16_seed_centres_culturels.sql
\ir schemas/17_seed_evenements.sql
\ir schemas/18_seed_sabbatiques.sql
\ir schemas/19_seed_moocs.sql
\ir schemas/19b_seed_formations_programmes.sql
\ir schemas/20_seed_fiches_pays.sql
\ir schemas/21_seed_facultes.sql
\ir schemas/22_seed_experts.sql
\ir schemas/30_seed_pays_africains.sql
\ir schemas/33_seed_pays_monde.sql
\ir schemas/34_seed_afrolang_salles_diaspora.sql

-- Engagement / gamification (schéma + seed barème + permission ; après 15_seed pour super_admin)
\ir schemas/35_engagement.sql
\ir schemas/35b_engagement_mise_en_avant.sql
\ir schemas/35c_engagement_categories_bareme.sql
\ir schemas/35d_engagement_badges.sql
\ir schemas/35e_engagement_partage_externe.sql
\ir schemas/35f_engagement_recadrage.sql
\ir schemas/35g_engagement_cadeaux.sql

-- Activités ludiques (feature 013) : nouveau schéma `jeu`. APRÈS le bloc 35* :
-- la migration ajoute une catégorie, six règles à 0 point et cinq badges au
-- barème d'engagement, et rattache sa permission aux rôles créés par 15_seed.
\ir schemas/37_jeu.sql

-- Jeux variés et concours communautaires (feature 014) : prolonge le schéma
-- `jeu` (types de réponse, concours, confrontations). Suppose 37_jeu.sql.
\ir schemas/38_jeu_concours.sql

-- Internationalisation du front-office (feature 015) : langues, catalogue
-- des clés et traductions (schéma `shared`). Les clés/valeurs sont semées par
-- 39b_i18n_seed.sql (généré).
\ir schemas/39_i18n.sql
-- Langues espagnol et portugais (feature 016) : AVANT le seed, dont les
-- traductions es/pt référencent la langue.
\ir schemas/39a_i18n_langues_es_pt.sql
-- Arabe et langues africaines (feature 017) : AVANT le seed, lui aussi.
\ir schemas/39c_i18n_langues_africaines.sql
-- Catalogue des clés du bundle front (fr = valeur_source, autres langues = traduction),
-- GÉNÉRÉ par `pnpm i18n:seed` (uafricas_frontend) ; idempotent.
\ir schemas/39b_i18n_seed.sql

-- Assainissement de l'engagement (Lot 0) : plafonds, badges recâblés, paiement
-- réel verrouillé. Données seulement. Suppose 35c à 35g.
\ir schemas/39_engagement_assainissement.sql

-- Le jeu entre dans le fil (feature 016) : batailles photo, cadre de partie
-- « fil ». Suppose 37_jeu.sql.
\ir schemas/40_jeu_fil.sql

-- Ligues, séries, tournois et Bataille des alliances (feature 017).
-- Suppose 37, 38 et 40.
\ir schemas/41_jeu_ligues_tournois_alliances.sql

-- Le direct : Match en direct et Grand Quiz (feature 018). Suppose 37 et 41.
\ir schemas/42_jeu_direct.sql
\ir schemas/43_jeu_evenements.sql
\ir schemas/44_jeu_tour_afrique.sql
\ir schemas/45_jeu_mini_jeux.sql
\ir schemas/46_jeu_medias_credits.sql
\ir schemas/47_jeu_visites.sql
\ir schemas/48_jeu_ligues_amis_notifications.sql
\ir schemas/49_afripulse_credits_photos.sql
\ir schemas/50_jeu_tour_decors.sql
\ir schemas/51_jeu_quatre_regards.sql
\ir schemas/52_jeu_contes.sql
\ir schemas/53_jeu_decouvertes.sql
\ir schemas/54_jeu_cuisine.sql
\ir schemas/55_iam_lien_afrique.sql
\ir schemas/56_marketplace_zlecaf.sql
\ir schemas/57_iam_partenaires_publicites.sql
\ir schemas/58_jeu_decouvertes_afrodescendants.sql
\ir schemas/59_coffre_familial.sql
\ir schemas/60_jeu_reponses_multiples.sql
-- Marque « AfroZMarket » dans les textes déjà semés par 39b (données seules).
\ir schemas/61_i18n_afrozmarket.sql
-- AfroZMarket : fiches publiques d'institutions dans l'annuaire (origine, source).
\ir schemas/62_marketplace_fiches_publiques.sql
\ir schemas/63_marketplace_annonces_filieres.sql
\ir schemas/64_marketplace_importations.sql
-- En cuisine : fiches des ingrédients (photo créditée, climat, producteurs).
\ir schemas/65_jeu_ingredients_fiches.sql
-- Contes du terroir : cases illustrées, lecture en format webtoon.
\ir schemas/66_jeu_cases_conte.sql
-- AfroZMarket : lancement pays par pays, référents, revendication des fiches publiques.
\ir schemas/67_marketplace_referents.sql
-- Rôles de modération par module (Afrolang, publications Afrolang, Afripulse).
\ir schemas/68_iam_roles_moderation.sql
-- Niveau d'identification des membres, contrôle des pièces d'identité.
\ir schemas/69_iam_identification.sql
-- Lexique collaboratif d'Afrolang, validé mot par mot.
\ir schemas/70_afrolang_lexique.sql

-- Ordre des langues de l'interface : anglais, français, puis les autres.
\ir schemas/71_i18n_ordre_langues.sql

-- Fin de Badhabits : seules les bonnes pratiques (Goodhabits) se publient.
\ir schemas/72_governance_goodhabits.sql

-- Nouveaux noms du menu (AfroZmarket, Goodways, Afroculture…) dans les textes semés.
\ir schemas/74_i18n_renommages_menu.sql

-- Thèmes communs à Africalive et à Africans International.
\ir schemas/75_themes_africalive.sql

-- Vidéos courtes d'Africalive, seules ou rattachées à une initiative.
\ir schemas/76_africalive_videos.sql

-- Afripulse, la nouvelle page : marques, voyages, contributions, avis, mises en avant.
\ir schemas/77_afripulse.sql

-- AfroLang : inventaire des langues (Glottolog), noms, pays, rattachement des salles.
-- Lignes : seed manuel seeds/028_afrolang_inventaire.sql.
\ir schemas/78_afrolang_inventaire.sql
-- AfroLang, étape 2 : rencontres à heure fixe, réservations, tour de parole.
\ir schemas/79_afrolang_rencontres.sql
\ir schemas/80_afrolang_salles_langues.sql

-- Le fil d'actualité composé par le serveur : cadences des cartes ajoutées.
\ir schemas/81_fil_reglage.sql
\ir schemas/82_social_reaction.sql
\ir schemas/83_social_publication.sql
\ir schemas/84_social_africanite_defis.sql
\ir schemas/85_evenement_suivi_rappels.sql
\ir schemas/86_social_aujourdhui.sql
\ir schemas/87_social_message_reaction.sql
\ir schemas/88_iam_couverture_profil.sql
\ir schemas/89_notifications_reglages.sql
\ir schemas/90_i18n_menu_engager.sql
\ir schemas/91_i18n_aujourdhui_maquette.sql
\ir schemas/92_i18n_cloche_maquette.sql
\ir schemas/93_social_message_medias.sql
\ir schemas/94_social_message_reponse.sql
\ir schemas/95_afrodiapertise.sql
\ir schemas/96_humantech.sql
\ir schemas/96a_humantech_rappels.sql
\ir schemas/97_afrofactcheck.sql
\ir schemas/98_i18n_afrofactcheck.sql
\ir schemas/99_i18n_humantech_revision.sql
\ir schemas/100_ideaforces.sql
\ir schemas/101_goodways.sql
\ir schemas/102_i18n_goodways.sql
\ir schemas/103_codimoi_memoire.sql
\ir schemas/104_engager_fil.sql

-- Librafrica : classement, cote, accord de l’auteur avant toute mise en ligne
\ir schemas/105_librafrica.sql
\ir schemas/106_librafrica_depot.sql
\ir schemas/107_librafrica_acces.sql
\ir schemas/108_librafrica_questions.sql
\ir schemas/109_librafrica_usages.sql
\ir schemas/110_librafrica_jeux.sql
\ir schemas/112_librafrica_lecture.sql
\ir schemas/113_librafrica_rencontre.sql
\ir schemas/114_librafrica_notices.sql
\ir schemas/115_librafrica_projets.sql
\ir schemas/116_librafrica_reponses.sql

-- AfroLang : les membres proposent des modérateurs pour les salles publiques.
\ir schemas/111_afrolang_suggestions_moderateur.sql

-- AfroZmarket v2 (Bouillons/afrozmarket-v2) : routes, comptes, échanges, activités
\ir schemas/120_afrozmarket.sql

-- Afroconnect (Bouillons/afroconnect-v1), qui remplace Africonnect : les avis
\ir schemas/121_afroconnect.sql
\ir schemas/122_afroconnect_vie.sql
\ir schemas/125_afroconnect_photos.sql
-- Afroconnect : les amis en commun comptent dans « Ma route », avec un accord à part.
\ir schemas/126_afroconnect_amis_communs.sql

-- Rootstree : un arbre n'est comparé aux autres que si son propriétaire l'ouvre
\ir schemas/123_arbre_ferme_au_depart.sql

-- Rootstree : la personne qui héritera de l'arbre
\ir schemas/124_arbre_heritier.sql


-- ════════════════════════════════════════════════════════════════════════════
-- FIN DU SCHÉMA
-- ════════════════════════════════════════════════════════════════════════════
--
-- NOTES POUR LE FUTUR
-- ───────────────────
-- 1. PostGIS : remplacer les colonnes longitude/latitude par des colonnes
--    GEOMETRY(Point, 4326) pour les requêtes géospatiales avancées.
--
-- 2. Messagerie interne : ajouter un schema « messaging » quand le module
--    de messagerie plateforme sera spécifié (conversations, messages, pièces
--    jointes, statut lu/non-lu).
--
-- 3. Notifications : ajouter un schema « notification » pour les alertes
--    temps réel (WebSocket) et les emails différés.
--
-- 4. Full-text search : les colonnes search_vector doivent être alimentées
--    via des triggers applicatifs utilisant to_tsvector('french', ...).
--
-- 5. Partitionnement : si le volume de données le justifie, partitionner
--    shared.audit_log par mois (RANGE sur created_at).
--
-- 6. Découpage microservices : supprimer le fichier
--    13_contraintes_inter_schemas.sql, chaque service gardera les UUID
--    et résoudra via API / événements.
-- ════════════════════════════════════════════════════════════════════════════
