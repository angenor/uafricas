use actix_web::web;

use crate::handlers::{africalive_videos, africanite, admin, africantives, afripulse, afripulse_public, afrodiapertise, humantech, factcheck, afrolang, afrolang_ressources, afrolang_lexique, afrolang_espace, afrolang_parole, amitie, annonces, appels, arbre_genealogique, auth, bibliotheques_humaines, centres_culturels, codimoi, collaboration, contribution_signalement, contributions_fiche, element_social, engagement, engagement_cadeau, evenements, evenement_streaming, experts, facultes, fiches_pays, fiche_pays_social, gouvernance, jeu, jeu_alliance, jeu_classement, jeu_concours, jeu_defi, jeu_direct, jeu_evenement, jeu_fil, jeu_ligue, jeu_duel, jeu_tour, jeu_mini_jeux, jeu_visite, jeu_conte, jeu_decouverte, jeu_cuisine, jeu_ligue_amis, livres, matching, media_detention, media_emission, media_episode, media_equipe, media_programmation, media_proposition, media_social, media_support, membres, messagerie, moocs, notification, profil_social, projets, rendez_vous, retrouve_amis, retrouve_amis_public, sabbatiques, session_signalement, stations_radio, television, vidafrica, vidafrica_contribution, zlecaf, zlecaf_referent, partenaires, fil, fil_contenus, fil_jeux, guide, aujourdhui, cloche, reactions, publications, coffre, i18n, identite, contact};

/// Configure toutes les routes de l'API
pub fn configurer_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/health", web::get().to(crate::health_check))
            .route("/", web::get().to(crate::index))
            // Routes d'authentification
            .service(
                web::scope("/auth")
                    .route("/inscription", web::post().to(auth::inscription))
                    .route("/connexion", web::post().to(auth::connexion))
                    .route("/deconnexion", web::post().to(auth::deconnexion))
                    .route("/moi", web::get().to(auth::moi))
                    .route("/rafraichir", web::post().to(auth::rafraichir_token))
                    .route("/verifier-email", web::post().to(auth::verifier_email))
                    .route("/renvoyer-verification", web::post().to(auth::renvoyer_verification))
                    .route("/profil", web::put().to(auth::modifier_profil))
                    .route("/profil/photo", web::post().to(auth::uploader_photo_profil))
                    .route("/profil/couverture", web::post().to(auth::uploader_couverture))
                    .route("/changer-mot-de-passe", web::post().to(auth::changer_mot_de_passe))
                    // Profil trouvable (Retrouve Amis)
                    .route("/profil/trouvable", web::patch().to(retrouve_amis::basculer_trouvable))
                    .route("/profil/parcours", web::get().to(retrouve_amis::lister_parcours))
                    .route("/profil/parcours", web::post().to(retrouve_amis::ajouter_parcours))
                    .route("/profil/parcours/{id}", web::put().to(retrouve_amis::modifier_parcours))
                    .route("/profil/parcours/{id}", web::delete().to(retrouve_amis::supprimer_parcours)),
            )
            // Routes d'administration
            .service(
                web::scope("/admin")
                    .route("/me", web::get().to(admin::admin_me))
                    // Contrôle des pièces d'identité
                    .route("/identites", web::get().to(admin::identites::lister))
                    .route("/identites/{id}/fichiers/{face}", web::get().to(admin::identites::fichier))
                    .route("/identites/{id}/decision", web::post().to(admin::identites::decider))
                    // Utilisateurs
                    .route("/utilisateurs", web::get().to(admin::utilisateurs::lister_utilisateurs))
                    .route("/utilisateurs", web::post().to(admin::utilisateurs::creer_utilisateur))
                    .route("/utilisateurs/{id}", web::get().to(admin::utilisateurs::obtenir_utilisateur))
                    .route("/utilisateurs/{id}", web::put().to(admin::utilisateurs::modifier_utilisateur))
                    .route("/utilisateurs/{id}", web::delete().to(admin::utilisateurs::supprimer_utilisateur))
                    .route("/utilisateurs/{id}/etat", web::patch().to(admin::utilisateurs::changer_etat_utilisateur))
                    .route("/utilisateurs/{id}/compte-verifie-admin", web::patch().to(admin::utilisateurs::valider_compte_admin))
                    .route("/utilisateurs/{id}/roles", web::post().to(admin::utilisateurs::assigner_role))
                    .route("/utilisateurs/{id}/roles/{role_id}", web::delete().to(admin::utilisateurs::retirer_role))
                    .route("/utilisateurs/{id}/specialites", web::post().to(admin::utilisateurs::assigner_specialite))
                    .route("/utilisateurs/{id}/specialites/{spec_id}", web::delete().to(admin::utilisateurs::retirer_specialite))
                    .route("/utilisateurs/{id}/permissions", web::post().to(admin::utilisateurs::ajouter_permission_specifique))
                    .route("/utilisateurs/{id}/permissions/{perm_id}", web::delete().to(admin::utilisateurs::retirer_permission_specifique))
                    // Organisations
                    .route("/organisations", web::get().to(admin::organisations::lister_organisations))
                    .route("/organisations", web::post().to(admin::organisations::creer_organisation))
                    .route("/organisations/{id}", web::get().to(admin::organisations::obtenir_organisation))
                    .route("/organisations/{id}", web::put().to(admin::organisations::modifier_organisation))
                    .route("/organisations/{id}", web::delete().to(admin::organisations::supprimer_organisation))
                    // Partenariats
                    .route("/partenariats", web::get().to(admin::partenariats::lister_partenariats))
                    .route("/partenariats", web::post().to(admin::partenariats::creer_partenariat))
                    .route("/partenariats/{id}", web::get().to(admin::partenariats::obtenir_partenariat))
                    .route("/partenariats/{id}", web::put().to(admin::partenariats::modifier_partenariat))
                    .route("/partenariats/{id}", web::delete().to(admin::partenariats::supprimer_partenariat))
                    // Demandes de partenariat des membres et publicités du fil (migration 57)
                    .route("/partenaires/demandes", web::get().to(admin::partenaires_publicites::lister_demandes))
                    .route("/partenaires/demandes/{id}/accepter", web::post().to(admin::partenaires_publicites::accepter_demande))
                    .route("/partenaires/demandes/{id}/refuser", web::post().to(admin::partenaires_publicites::refuser_demande))
                    .route("/publicites", web::get().to(admin::partenaires_publicites::lister_publicites))
                    .route("/publicites/{id}/approuver", web::post().to(admin::partenaires_publicites::approuver_publicite))
                    .route("/publicites/{id}/refuser", web::post().to(admin::partenaires_publicites::refuser_publicite))
                    .route("/publicites/{id}/suspendre", web::post().to(admin::partenaires_publicites::suspendre_publicite))
                    // Roles & Permissions
                    .route("/roles", web::get().to(admin::roles::lister_roles))
                    .route("/roles", web::post().to(admin::roles::creer_role))
                    .route("/roles/{id}", web::get().to(admin::roles::obtenir_role))
                    .route("/roles/{id}", web::put().to(admin::roles::modifier_role))
                    .route("/roles/{id}", web::delete().to(admin::roles::supprimer_role))
                    .route("/roles/{id}/permissions", web::post().to(admin::roles::assigner_permissions))
                    .route("/roles/{id}/permissions/{perm_id}", web::delete().to(admin::roles::retirer_permission))
                    .route("/permissions", web::get().to(admin::roles::lister_permissions))
                    // Referentiels - Pays
                    .route("/pays", web::get().to(admin::pays::lister_pays))
                    .route("/pays", web::post().to(admin::pays::creer_pays))
                    .route("/pays/{id}", web::get().to(admin::pays::obtenir_pays))
                    .route("/pays/{id}", web::put().to(admin::pays::modifier_pays))
                    .route("/pays/{id}", web::delete().to(admin::pays::supprimer_pays))
                    // Referentiels - Domaines
                    .route("/domaines", web::get().to(admin::domaines::lister_domaines))
                    .route("/domaines", web::post().to(admin::domaines::creer_domaine))
                    .route("/domaines/{id}", web::get().to(admin::domaines::obtenir_domaine))
                    .route("/domaines/{id}", web::put().to(admin::domaines::modifier_domaine))
                    .route("/domaines/{id}", web::delete().to(admin::domaines::supprimer_domaine))
                    // Referentiels - Categories
                    .route("/categories", web::get().to(admin::categories::lister_categories))
                    .route("/categories", web::post().to(admin::categories::creer_categorie))
                    .route("/categories/{id}", web::get().to(admin::categories::obtenir_categorie))
                    .route("/categories/{id}", web::put().to(admin::categories::modifier_categorie))
                    .route("/categories/{id}", web::delete().to(admin::categories::supprimer_categorie))
                    // Referentiels - Tags
                    .route("/tags", web::get().to(admin::tags::lister_tags))
                    .route("/tags", web::post().to(admin::tags::creer_tag))
                    .route("/tags/{id}", web::get().to(admin::tags::obtenir_tag))
                    .route("/tags/{id}", web::put().to(admin::tags::modifier_tag))
                    .route("/tags/{id}", web::delete().to(admin::tags::supprimer_tag))
                    // Referentiels - Medias
                    // Declarees AVANT « /medias/{id} », qui capterait sinon
                    // « /medias/propositions » et ferait echouer le parsing d'UUID.
                    // Medias & Contenus - File de moderation des propositions (US4)
                    .route("/medias/propositions", web::get().to(admin::media_proposition::lister_propositions))
                    .route("/medias/propositions/{id}", web::get().to(admin::media_proposition::obtenir_proposition))
                    .route("/medias/propositions/{id}/valider", web::patch().to(admin::media_proposition::valider_proposition))
                    .route("/medias/propositions/{id}/rejeter", web::patch().to(admin::media_proposition::rejeter_proposition))
                    // Medias & Contenus : Programmes conteneurs et épisodes (009).
                    // `/programmes-radio` et `/programmes-tele` ont disparu avec
                    // leurs tables : la création d'un épisode exige désormais un
                    // programme d'accueil.
                    //
                    // ⚠️ Bloc déclaré ICI, en tête du scope, et non près des
                    // chaînes/stations : « /medias/{id} » (médiathèque) capterait
                    // « /medias/emissions », et « /medias/{type_media}/{id}/etat »
                    // capterait « /medias/emissions/{id}/etat ». Dans les deux cas
                    // actix tente un parsing d'UUID sur un segment littéral et
                    // renvoie 404 : l'ordre de déclaration est la seule garde.
                    .route("/medias/upload", web::post().to(admin::radio_tele::uploader_media))
                    // File de modération des épisodes (US1, FR-040 à FR-043).
                    .route("/medias/episodes", web::get().to(admin::media_moderation_episode::lister_episodes))
                    .route("/medias/episodes/{id}/valider", web::patch().to(admin::media_moderation_episode::valider_episode))
                    .route("/medias/episodes/{id}/rejeter", web::patch().to(admin::media_moderation_episode::rejeter_episode))
                    .route("/medias/episodes/{id}/a-la-une", web::patch().to(admin::radio_tele::definir_a_la_une_admin))
                    .route("/medias/episodes/{id}/vedette-globale", web::patch().to(admin::radio_tele::definir_vedette_globale))
                    .route("/medias/episodes/{id}", web::put().to(admin::radio_tele::modifier_episode_admin))
                    .route("/medias/episodes/{id}", web::delete().to(admin::radio_tele::supprimer_episode_admin))
                    // CRUD des programmes conteneurs.
                    .route("/medias/emissions", web::get().to(admin::radio_tele::lister_emissions_admin))
                    .route("/medias/emissions", web::post().to(admin::radio_tele::creer_emission_admin))
                    .route("/medias/emissions/{id}/episodes/reordonner", web::put().to(admin::radio_tele::reordonner_episodes_admin))
                    .route("/medias/emissions/{id}/episodes", web::get().to(admin::radio_tele::lister_episodes_admin))
                    .route("/medias/emissions/{id}/episodes", web::post().to(admin::radio_tele::creer_episode_admin))
                    .route("/medias/emissions/{id}/etat", web::patch().to(admin::radio_tele::changer_etat_emission_admin))
                    .route("/medias/emissions/{id}", web::get().to(admin::radio_tele::obtenir_emission_admin))
                    .route("/medias/emissions/{id}", web::put().to(admin::radio_tele::modifier_emission_admin))
                    .route("/medias/emissions/{id}", web::delete().to(admin::radio_tele::supprimer_emission_admin))
                    // Fiche du support : thématiques et couverture (US3, US4).
                    .route("/medias/{type_support}/{support_id}/thematiques", web::get().to(media_support::admin_obtenir_thematiques))
                    .route("/medias/{type_support}/{support_id}/thematiques", web::put().to(media_support::admin_definir_thematiques))
                    .route("/medias/{type_support}/{support_id}/couverture", web::get().to(media_support::admin_obtenir_couverture))
                    .route("/medias/{type_support}/{support_id}/couverture", web::put().to(media_support::admin_definir_couverture))
                    // Équipe éditoriale (010) : même forme que les deux blocs
                    // ci-dessus. Déclarée AVANT « /medias/{id} », qui capterait
                    // « /medias/equipe ». {type_porteur} accepte quatre valeurs :
                    // le back-office édite aussi l'équipe d'un programme.
                    .route("/medias/{type_porteur}/{porteur_id}/equipe", web::get().to(media_equipe::admin_obtenir_equipe))
                    .route("/medias/{type_porteur}/{porteur_id}/equipe", web::put().to(media_equipe::admin_definir_equipe))
                    // Medias & Contenus - File des contenus signales (US7)
                    // Segments fixes AVANT « /medias/{type_support}/… », qui les capterait.
                    .route("/medias/signalements", web::get().to(admin::media_proposition::lister_signalements))
                    .route("/medias/signalements/{type_media}/{id}", web::get().to(admin::media_proposition::detail_signalements))
                    .route("/medias/{type_media}/{id}/etat", web::patch().to(admin::media_proposition::changer_etat_media))
                    // Co-detenteurs : recours administratif (US5)
                    .route("/medias/{type_support}/{support_id}/detenteurs", web::get().to(admin::media_proposition::lister_detenteurs_admin))
                    .route("/medias/{type_support}/{support_id}/detenteurs", web::post().to(admin::media_proposition::ajouter_detenteur_admin))
                    .route("/medias/{type_support}/{support_id}/detenteurs/{utilisateur_id}", web::delete().to(admin::media_proposition::retirer_detenteur_admin))
                    .route("/medias", web::get().to(admin::medias::lister_medias))
                    .route("/medias/{id}", web::get().to(admin::medias::obtenir_media))
                    .route("/medias/{id}", web::delete().to(admin::medias::supprimer_media))
                    // Referentiels - Specialites
                    .route("/specialites", web::get().to(admin::specialites::lister_specialites))
                    .route("/specialites", web::post().to(admin::specialites::creer_specialite))
                    .route("/specialites/{id}", web::get().to(admin::specialites::obtenir_specialite))
                    .route("/specialites/{id}", web::put().to(admin::specialites::modifier_specialite))
                    .route("/specialites/{id}", web::delete().to(admin::specialites::supprimer_specialite))
                    // Programmes d'echange
                    .route("/programmes", web::get().to(admin::programmes::lister_programmes))
                    .route("/programmes", web::post().to(admin::programmes::creer_programme))
                    .route("/programmes/{id}", web::get().to(admin::programmes::obtenir_programme))
                    .route("/programmes/{id}", web::put().to(admin::programmes::modifier_programme))
                    .route("/programmes/{id}", web::delete().to(admin::programmes::supprimer_programme))
                    .route("/programmes/{id}/etat", web::patch().to(admin::programmes::changer_etat_programme))
                    .route("/programmes/{id}/candidatures", web::get().to(admin::programmes::lister_candidatures_programme))
                    // Ecoles partenaires (INUDA)
                    .route("/ecoles-partenaires", web::get().to(admin::facultes::lister_ecoles))
                    .route("/ecoles-partenaires", web::post().to(admin::facultes::creer_ecole))
                    .route("/ecoles-partenaires/{id}", web::get().to(admin::facultes::obtenir_ecole))
                    .route("/ecoles-partenaires/{id}", web::put().to(admin::facultes::modifier_ecole))
                    .route("/ecoles-partenaires/{id}", web::delete().to(admin::facultes::supprimer_ecole))
                    // Facultes (INUDA)
                    .route("/facultes", web::get().to(admin::facultes::lister_facultes))
                    .route("/facultes", web::post().to(admin::facultes::creer_faculte))
                    .route("/facultes/{id}", web::get().to(admin::facultes::obtenir_faculte))
                    .route("/facultes/{id}", web::put().to(admin::facultes::modifier_faculte))
                    .route("/facultes/{id}", web::delete().to(admin::facultes::supprimer_faculte))
                    // Candidatures
                    .route("/candidatures", web::get().to(admin::candidatures::lister_candidatures))
                    .route("/candidatures/{id}", web::get().to(admin::candidatures::obtenir_candidature))
                    .route("/candidatures/{id}/etat", web::patch().to(admin::candidatures::changer_statut_candidature))
                    // Marche Africain - Annonces
                    .route("/annonces", web::get().to(admin::annonces::lister_annonces))
                    .route("/annonces", web::post().to(admin::annonces::creer_annonce))
                    .route("/annonces/{id}", web::get().to(admin::annonces::obtenir_annonce))
                    .route("/annonces/{id}", web::put().to(admin::annonces::modifier_annonce))
                    .route("/annonces/{id}", web::delete().to(admin::annonces::supprimer_annonce))
                    .route("/annonces/{id}/etat", web::patch().to(admin::annonces::changer_etat_annonce))
                    .route("/annonces/{id}/pays", web::post().to(admin::annonces::ajouter_pays_annonce))
                    .route("/annonces/{id}/pays/{pays_id}", web::delete().to(admin::annonces::retirer_pays_annonce))
                    .route("/annonces/{id}/medias", web::post().to(admin::annonces::ajouter_media_annonce))
                    .route("/annonces/{id}/medias/{media_id}", web::delete().to(admin::annonces::retirer_media_annonce))
                    .route("/annonces/{id}/medias/ordre", web::put().to(admin::annonces::reordonner_medias_annonce))
                    // AfroZmarket (ZLECAf) - acteurs à vérifier, filières par pays
                    .route("/zlecaf/acteurs", web::get().to(admin::zlecaf::lister_acteurs))
                    .route("/zlecaf/acteurs/{id}/publier", web::post().to(admin::zlecaf::publier_acteur))
                    .route("/zlecaf/acteurs/{id}/refuser", web::post().to(admin::zlecaf::refuser_acteur))
                    .route("/zlecaf/acteurs/{id}/suspendre", web::post().to(admin::zlecaf::suspendre_acteur))
                    .route("/zlecaf/pays", web::get().to(admin::zlecaf::lister_pays))
                    .route("/zlecaf/pays/{iso2}/filieres", web::put().to(admin::zlecaf::remplacer_filieres_pays))
                    .route("/zlecaf/filieres", web::post().to(admin::zlecaf::creer_filiere))
                    .route("/zlecaf/lancement", web::get().to(admin::zlecaf::lister_lancement))
                    .route("/zlecaf/lancement/{iso2}", web::put().to(admin::zlecaf::changer_lancement))
                    .route("/zlecaf/lancement/{iso2}/referents", web::post().to(admin::zlecaf::nommer_referent))
                    .route("/zlecaf/referents/{id}", web::delete().to(admin::zlecaf::retirer_referent))
                    .route("/zlecaf/revendications", web::get().to(admin::zlecaf::lister_revendications))
                    .route("/zlecaf/revendications/{id}/accepter", web::post().to(admin::zlecaf::accepter_revendication))
                    .route("/zlecaf/revendications/{id}/refuser", web::post().to(admin::zlecaf::refuser_revendication))
                    // Marche Africain - Favoris
                    .route("/annonces-favoris", web::get().to(admin::annonces_favoris::lister_favoris))
                    .route("/annonces-favoris/stats", web::get().to(admin::annonces_favoris::stats_favoris))
                    // Innovation - Innovations
                    .route("/innovations", web::get().to(admin::innovations::lister_innovations))
                    .route("/innovations", web::post().to(admin::innovations::creer_innovation))
                    .route("/innovations/{id}", web::get().to(admin::innovations::obtenir_innovation))
                    .route("/innovations/{id}", web::put().to(admin::innovations::modifier_innovation))
                    .route("/innovations/{id}", web::delete().to(admin::innovations::supprimer_innovation))
                    .route("/innovations/{id}/etat", web::patch().to(admin::innovations::changer_etat_innovation))
                    .route("/innovations/{id}/medias", web::post().to(admin::innovations::ajouter_media_innovation))
                    .route("/innovations/{id}/medias/{media_id}", web::delete().to(admin::innovations::retirer_media_innovation))
                    // Innovation - Projets
                    .route("/projets", web::get().to(admin::projets_admin::lister_projets))
                    .route("/projets", web::post().to(admin::projets_admin::creer_projet))
                    .route("/projets/{id}", web::get().to(admin::projets_admin::obtenir_projet))
                    .route("/projets/{id}", web::put().to(admin::projets_admin::modifier_projet))
                    .route("/projets/{id}", web::delete().to(admin::projets_admin::supprimer_projet))
                    .route("/projets/{id}/etat", web::patch().to(admin::projets_admin::changer_etat_projet))
                    .route("/projets/{id}/documents", web::post().to(admin::projets_admin::ajouter_document_projet))
                    .route("/projets/{id}/documents/{doc_id}", web::delete().to(admin::projets_admin::retirer_document_projet))
                    // Innovation - Africantives
                    .route("/africantives", web::get().to(admin::africantives_admin::lister_africantives))
                    .route("/africantives", web::post().to(admin::africantives_admin::creer_africantive))
                    .route("/africantives/{id}", web::get().to(admin::africantives_admin::obtenir_africantive))
                    .route("/africantives/{id}", web::put().to(admin::africantives_admin::modifier_africantive))
                    .route("/africantives/{id}", web::delete().to(admin::africantives_admin::supprimer_africantive))
                    .route("/africantives/{id}/etat", web::patch().to(admin::africantives_admin::changer_etat_africantive))
                    // Culture - Centres culturels
                    .route("/centres-culturels", web::get().to(admin::centres_culturels::lister_centres))
                    .route("/centres-culturels", web::post().to(admin::centres_culturels::creer_centre))
                    .route("/centres-culturels/{id}", web::get().to(admin::centres_culturels::obtenir_centre))
                    .route("/centres-culturels/{id}", web::put().to(admin::centres_culturels::modifier_centre))
                    .route("/centres-culturels/{id}", web::delete().to(admin::centres_culturels::supprimer_centre))
                    .route("/centres-culturels/{id}/membres", web::get().to(admin::centres_culturels::lister_membres))
                    .route("/centres-culturels/{id}/membres", web::post().to(admin::centres_culturels::ajouter_membre))
                    .route("/centres-culturels/{id}/membres/{membre_id}", web::put().to(admin::centres_culturels::modifier_membre))
                    .route("/centres-culturels/{id}/membres/{membre_id}", web::delete().to(admin::centres_culturels::retirer_membre))
                    // Culture - Programmations
                    .route("/programmations", web::get().to(admin::programmations::lister_programmations))
                    .route("/programmations", web::post().to(admin::programmations::creer_programmation))
                    .route("/programmations/{id}", web::get().to(admin::programmations::obtenir_programmation))
                    .route("/programmations/{id}", web::put().to(admin::programmations::modifier_programmation))
                    .route("/programmations/{id}", web::delete().to(admin::programmations::supprimer_programmation))
                    .route("/programmations/{id}/inscriptions", web::get().to(admin::programmations::lister_inscriptions))
                    // Culture - Codi-Moi
                    .route("/codimoi", web::get().to(admin::codimoi_admin::lister_codimoi))
                    .route("/codimoi", web::post().to(admin::codimoi_admin::creer_codimoi))
                    .route("/codimoi/{id}", web::get().to(admin::codimoi_admin::obtenir_codimoi))
                    .route("/codimoi/{id}", web::put().to(admin::codimoi_admin::modifier_codimoi))
                    .route("/codimoi/{id}", web::delete().to(admin::codimoi_admin::supprimer_codimoi))
                    .route("/codimoi/{id}/tags", web::post().to(admin::codimoi_admin::ajouter_tag))
                    .route("/codimoi/{id}/tags/{tag_id}", web::delete().to(admin::codimoi_admin::retirer_tag))
                    .route("/codimoi/{id}/commentaires", web::get().to(admin::codimoi_admin::lister_commentaires))
                    .route("/codimoi/{id}/commentaires/{commentaire_id}", web::delete().to(admin::codimoi_admin::supprimer_commentaire))
                    .route("/codimoi/{id}/reactions", web::get().to(admin::codimoi_admin::obtenir_reactions))
                    // Engagement / gamification (barème + journal)
                    .route("/engagement/actions-disponibles", web::get().to(admin::engagement::actions_disponibles))
                    .route("/engagement/regles", web::get().to(admin::engagement::lister_regles))
                    .route("/engagement/regles", web::post().to(admin::engagement::creer_regle))
                    .route("/engagement/regles/{id}", web::put().to(admin::engagement::modifier_regle))
                    .route("/engagement/regles/{id}", web::delete().to(admin::engagement::supprimer_regle))
                    .route("/engagement/categories", web::get().to(admin::engagement::lister_categories))
                    .route("/engagement/categories", web::post().to(admin::engagement::creer_categorie))
                    .route("/engagement/categories/{id}", web::put().to(admin::engagement::modifier_categorie))
                    .route("/engagement/categories/{id}", web::delete().to(admin::engagement::supprimer_categorie))
                    .route("/engagement/paliers", web::get().to(admin::engagement::lister_paliers))
                    .route("/engagement/paliers", web::post().to(admin::engagement::creer_palier))
                    .route("/engagement/paliers/{id}", web::put().to(admin::engagement::modifier_palier))
                    .route("/engagement/paliers/{id}", web::delete().to(admin::engagement::desactiver_palier))
                    .route("/engagement/niveaux", web::get().to(admin::engagement::lister_niveaux))
                    .route("/engagement/niveaux", web::post().to(admin::engagement::creer_niveau))
                    .route("/engagement/niveaux/{id}", web::put().to(admin::engagement::modifier_niveau))
                    .route("/engagement/niveaux/{id}", web::delete().to(admin::engagement::supprimer_niveau))
                    .route("/engagement/badges", web::get().to(admin::engagement::lister_badges))
                    .route("/engagement/badges", web::post().to(admin::engagement::creer_badge))
                    .route("/engagement/badges/{id}", web::put().to(admin::engagement::modifier_badge))
                    .route("/engagement/badges/{id}", web::delete().to(admin::engagement::supprimer_badge))
                    .route("/engagement/badges/{id}/attribuer", web::post().to(admin::engagement::attribuer_badge_manuel))
                    .route("/engagement/badges/{id}/attribuer/{utilisateur_id}", web::delete().to(admin::engagement::retirer_badge_manuel))
                    // ── Cadeaux virtuels (feature 008) ──────────────────────
                    .route("/engagement/cadeaux", web::get().to(admin::engagement_cadeau::lister_cadeaux))
                    .route("/engagement/cadeaux", web::post().to(admin::engagement_cadeau::creer_cadeau))
                    .route("/engagement/cadeaux/{id}", web::put().to(admin::engagement_cadeau::modifier_cadeau))
                    .route("/engagement/cadeaux/{id}", web::delete().to(admin::engagement_cadeau::supprimer_cadeau))
                    .route("/engagement/transactions", web::get().to(admin::engagement_cadeau::lister_transactions))
                    .route("/engagement/parametres-monetisation", web::get().to(admin::engagement_cadeau::obtenir_parametres))
                    .route("/engagement/parametres-monetisation", web::put().to(admin::engagement_cadeau::modifier_parametres))
                    .route("/engagement/purger-phase-test", web::post().to(admin::engagement_cadeau::purger_phase_test))
                    .route("/engagement/journal", web::get().to(admin::engagement::lister_journal))
                    .route("/engagement/ajustement", web::post().to(admin::engagement::ajuster_points))
                    .route("/engagement/mise-en-avant", web::post().to(admin::engagement::mettre_en_avant))
                    .route("/engagement/mise-en-avant/{type_objet}/{objet_id}", web::get().to(admin::engagement::statut_mise_en_avant))
                    .route("/engagement/mise-en-avant/{type_objet}/{objet_id}", web::delete().to(admin::engagement::retirer_mise_en_avant))
                    // ── Bataille des alliances (feature 017) ────────────────
                    .route("/jeu/alliances", web::get().to(admin::jeu_alliance::lister_alliances))
                    .route("/jeu/alliances", web::post().to(admin::jeu_alliance::creer_alliance))
                    .route("/jeu/alliances/{id}", web::put().to(admin::jeu_alliance::modifier_alliance))
                    .route("/jeu/alliances/{id}", web::delete().to(admin::jeu_alliance::supprimer_alliance))
                    // Les événements (feature 019).
                    // Contes du terroir (feature 027, US3) : segments littéraux
                    // (medias, personnages, relecture, signalements) AVANT `{id}`.
                    .route("/jeu/contes", web::get().to(admin::jeu_conte::lister))
                    .route("/jeu/contes", web::post().to(admin::jeu_conte::creer))
                    .route("/jeu/contes/medias", web::post().to(admin::jeu_conte::deposer_media))
                    .route("/jeu/contes/personnages", web::get().to(admin::jeu_conte::lister_personnages))
                    .route("/jeu/contes/personnages", web::post().to(admin::jeu_conte::creer_personnage))
                    .route("/jeu/contes/personnages/{pid}", web::put().to(admin::jeu_conte::modifier_personnage))
                    .route("/jeu/contes/relecture", web::get().to(admin::jeu_conte::file_relecture))
                    .route("/jeu/contes/signalements", web::get().to(admin::jeu_conte::lister_signalements))
                    .route("/jeu/contes/signalements/{sid}/traiter", web::post().to(admin::jeu_conte::traiter_signalement))
                    .route("/jeu/contes/{id}", web::get().to(admin::jeu_conte::obtenir))
                    .route("/jeu/contes/{id}", web::put().to(admin::jeu_conte::modifier))
                    .route("/jeu/contes/{id}", web::delete().to(admin::jeu_conte::supprimer))
                    .route("/jeu/contes/{id}/pays", web::put().to(admin::jeu_conte::definir_pays))
                    .route("/jeu/contes/{id}/variantes", web::put().to(admin::jeu_conte::definir_variantes))
                    .route("/jeu/contes/{id}/epreuves", web::put().to(admin::jeu_conte::definir_epreuves))
                    .route("/jeu/contes/{id}/soumettre", web::post().to(admin::jeu_conte::soumettre))
                    .route("/jeu/contes/{id}/approuver", web::post().to(admin::jeu_conte::approuver))
                    .route("/jeu/contes/{id}/renvoyer", web::post().to(admin::jeu_conte::renvoyer))
                    .route("/jeu/contes/{id}/publier", web::post().to(admin::jeu_conte::publier))
                    .route("/jeu/contes/{id}/retirer", web::post().to(admin::jeu_conte::retirer))
                    .route("/jeu/contes/{id}/scenes", web::post().to(admin::jeu_conte::creer_scene))
                    .route("/jeu/contes/{id}/scenes/ordre", web::put().to(admin::jeu_conte::ordonner_scenes))
                    .route("/jeu/contes/{id}/scenes/{sid}", web::put().to(admin::jeu_conte::modifier_scene))
                    .route("/jeu/contes/{id}/scenes/{sid}", web::delete().to(admin::jeu_conte::supprimer_scene))
                    .route("/jeu/contes/{id}/scenes/{sid}/fragments", web::put().to(admin::jeu_conte::definir_fragments))
                    .route("/jeu/contes/{id}/scenes/{sid}/personnages", web::put().to(admin::jeu_conte::definir_placements))
                    .route("/jeu/contes/{id}/scenes/{sid}/pari", web::put().to(admin::jeu_conte::definir_pari))
                    .route("/jeu/contes/{id}/scenes/{sid}/pari", web::delete().to(admin::jeu_conte::supprimer_pari))
                    .route("/jeu/contes/{id}/scenes/{sid}/details", web::put().to(admin::jeu_conte::definir_details))
                    .route("/jeu/tour/couverture", web::get().to(admin::jeu_tour::couverture))
                    .route("/jeu/notifications/tournee", web::post().to(admin::jeu::lancer_tournee))
                    .route("/jeu/journees", web::get().to(admin::jeu_evenement::lister_journees))
                    .route("/jeu/journees", web::post().to(admin::jeu_evenement::creer_journee))
                    .route("/jeu/journees/{id}", web::get().to(admin::jeu_evenement::obtenir_journee))
                    .route("/jeu/journees/{id}", web::put().to(admin::jeu_evenement::modifier_journee))
                    .route("/jeu/journees/{id}/publier", web::post().to(admin::jeu_evenement::publier_journee))
                    .route("/jeu/journees/{id}/annuler", web::post().to(admin::jeu_evenement::annuler_journee))
                    .route("/jeu/fresques", web::get().to(admin::jeu_evenement::lister_fresques))
                    .route("/jeu/fresques", web::post().to(admin::jeu_evenement::creer_fresque))
                    .route("/jeu/fresques/{id}", web::get().to(admin::jeu_evenement::obtenir_fresque))
                    .route("/jeu/fresques/{id}", web::put().to(admin::jeu_evenement::modifier_fresque))
                    .route("/jeu/fresques/{id}/publier", web::post().to(admin::jeu_evenement::publier_fresque))
                    .route("/jeu/fresques/{id}/annuler", web::post().to(admin::jeu_evenement::annuler_fresque))
                    .route("/jeu/fresques/{id}/effacer", web::post().to(admin::jeu_evenement::effacer_zone))
                    // Le direct (feature 018).
                    .route("/jeu/directs", web::get().to(admin::jeu_direct::lister_matchs))
                    .route("/jeu/directs", web::post().to(admin::jeu_direct::creer_match))
                    .route("/jeu/directs/{id}", web::get().to(admin::jeu_direct::obtenir_match))
                    .route("/jeu/directs/{id}", web::put().to(admin::jeu_direct::modifier_match))
                    .route("/jeu/directs/{id}/publier", web::post().to(admin::jeu_direct::publier_match))
                    .route("/jeu/directs/{id}/annuler", web::post().to(admin::jeu_direct::annuler_match))
                    .route("/jeu/directs/{id}/createurs/{uid}/couper-micro", web::post().to(admin::jeu_direct::couper_micro))
                    .route("/jeu/directs/{id}/createurs/{uid}/exclure", web::post().to(admin::jeu_direct::exclure))
                    .route("/jeu/quiz", web::get().to(admin::jeu_direct::lister_quiz))
                    .route("/jeu/quiz", web::post().to(admin::jeu_direct::creer_quiz))
                    .route("/jeu/quiz/{id}", web::get().to(admin::jeu_direct::obtenir_quiz))
                    .route("/jeu/quiz/{id}", web::put().to(admin::jeu_direct::modifier_quiz))
                    .route("/jeu/quiz/{id}/publier", web::post().to(admin::jeu_direct::publier_quiz))
                    .route("/jeu/quiz/{id}/annuler", web::post().to(admin::jeu_direct::annuler_quiz))
                    .route("/jeu/joutes", web::get().to(admin::jeu_alliance::lister_joutes))
                    .route("/jeu/joutes", web::post().to(admin::jeu_alliance::creer_joute))
                    .route("/jeu/joutes/{id}", web::get().to(admin::jeu_alliance::obtenir_joute))
                    .route("/jeu/joutes/{id}", web::put().to(admin::jeu_alliance::modifier_joute))
                    .route("/jeu/joutes/{id}/publier", web::post().to(admin::jeu_alliance::publier_joute))
                    .route("/jeu/joutes/{id}/annuler", web::post().to(admin::jeu_alliance::annuler_joute))
                    .route("/jeu/repliques", web::get().to(admin::jeu_alliance::lister_repliques))
                    .route("/jeu/repliques/{id}/accepter", web::post().to(admin::jeu_alliance::accepter))
                    .route("/jeu/repliques/{id}/rejeter", web::post().to(admin::jeu_alliance::rejeter))
                    .route("/jeu/repliques/{id}/retablir", web::post().to(admin::jeu_alliance::retablir))
                    .route("/jeu/repliques/{id}/verser-codimoi", web::post().to(admin::jeu_alliance::verser_codimoi))
                    // ── Batailles photo (feature 016) : `sources` AVANT `{id}`.
                    .route("/jeu/batailles", web::get().to(admin::jeu_bataille::lister))
                    .route("/jeu/batailles", web::post().to(admin::jeu_bataille::creer))
                    .route("/jeu/batailles/sources", web::get().to(admin::jeu_bataille::sources))
                    .route("/jeu/batailles/{id}", web::get().to(admin::jeu_bataille::obtenir))
                    .route("/jeu/batailles/{id}", web::put().to(admin::jeu_bataille::modifier))
                    .route("/jeu/batailles/{id}", web::delete().to(admin::jeu_bataille::supprimer))
                    .route("/jeu/batailles/{id}/publier", web::post().to(admin::jeu_bataille::publier))
                    .route("/jeu/batailles/{id}/suspendre", web::post().to(admin::jeu_bataille::suspendre))
                    .route("/jeu/batailles/{id}/reprendre", web::post().to(admin::jeu_bataille::reprendre))
                    .route("/jeu/batailles/{id}/photos", web::post().to(admin::jeu_bataille::ajouter_photo))
                    .route("/jeu/batailles/{id}/photos/ordre", web::put().to(admin::jeu_bataille::reordonner))
                    .route("/jeu/batailles/{id}/photos/{photo_id}", web::delete().to(admin::jeu_bataille::retirer_photo))
                    .route("/jeu/batailles/{id}/suivi", web::get().to(admin::jeu_bataille::suivi))
                    // ── Activités ludiques (feature 013) ────────────────────
                    .route("/jeu/modules", web::get().to(admin::jeu::lister_modules))
                    .route("/jeu/modules/{code}", web::patch().to(admin::jeu::modifier_module))
                    .route("/jeu/epreuves", web::get().to(admin::jeu::lister_epreuves))
                    .route("/jeu/epreuves", web::post().to(admin::jeu::creer_epreuve))
                    // Les trois littéraux AVANT `/jeu/epreuves/{id}` : actix prend la
                    // première route qui correspond, et `formes` n'est pas un UUID.
                    .route("/jeu/medias", web::post().to(admin::jeu::deposer_media))
                    // Concours (feature 014) : les segments littéraux (`participations…`)
                    // AVANT `{id}` de même profondeur, sinon « participations » serait lu
                    // comme un identifiant.
                    .route("/jeu/concours", web::get().to(admin::jeu_concours::lister_concours))
                    .route("/jeu/concours", web::post().to(admin::jeu_concours::creer_concours))
                    .route("/jeu/concours/participations", web::get().to(admin::jeu_concours::lister_participations))
                    .route("/jeu/concours/participations/moderation-groupee", web::post().to(admin::jeu_concours::moderation_groupee))
                    .route("/jeu/concours/participations/{pid}/accepter", web::post().to(admin::jeu_concours::accepter_participation))
                    .route("/jeu/concours/participations/{pid}/rejeter", web::post().to(admin::jeu_concours::rejeter_participation))
                    .route("/jeu/concours/participations/{pid}/retablir", web::post().to(admin::jeu_concours::retablir_participation))
                    .route("/jeu/concours/participations/{pid}/signalements", web::get().to(admin::jeu_concours::signalements_participation))
                    .route("/jeu/concours/{id}", web::get().to(admin::jeu_concours::obtenir_concours))
                    .route("/jeu/concours/{id}", web::put().to(admin::jeu_concours::modifier_concours))
                    .route("/jeu/concours/{id}", web::delete().to(admin::jeu_concours::supprimer_concours))
                    .route("/jeu/concours/{id}/annuler", web::post().to(admin::jeu_concours::annuler_concours))
                    .route("/jeu/concours/{id}/finalistes", web::get().to(admin::jeu_concours::finalistes))
                    .route("/jeu/concours/{id}/deliberation", web::post().to(admin::jeu_concours::deliberer))
                    .route("/jeu/concours/{id}/suivi", web::get().to(admin::jeu_concours::suivi))
                    .route("/jeu/concours/{id}/votants/{uid}/ecarter", web::post().to(admin::jeu_concours::ecarter_votant))
                    .route("/jeu/concours/{id}/votants/{uid}/retablir", web::post().to(admin::jeu_concours::retablir_votant))
                    .route("/jeu/epreuves/formes", web::get().to(admin::jeu::lister_formes))
                    .route("/jeu/epreuves/derivation", web::post().to(admin::jeu::deriver))
                    .route("/jeu/epreuves/revue", web::post().to(admin::jeu::revue))
                    .route("/jeu/epreuves/medias-externes", web::get().to(admin::jeu::etat_medias_externes))
                    .route("/jeu/epreuves/rapatrier-medias", web::post().to(admin::jeu::rapatrier_medias))
                    .route("/jeu/epreuves/{id}", web::get().to(admin::jeu::obtenir_epreuve))
                    .route("/jeu/epreuves/{id}", web::put().to(admin::jeu::modifier_epreuve))
                    .route("/jeu/epreuves/{id}/publier", web::post().to(admin::jeu::publier_epreuve))
                    .route("/jeu/epreuves/{id}/retirer", web::post().to(admin::jeu::retirer_epreuve))
                    .route("/jeu/regles", web::get().to(admin::jeu::obtenir_regles))
                    .route("/jeu/regles", web::put().to(admin::jeu::modifier_regles))
                    .route("/jeu/saisons", web::get().to(admin::jeu::lister_saisons))
                    .route("/jeu/saisons", web::post().to(admin::jeu::creer_saison))
                    .route("/jeu/saisons/{id}", web::put().to(admin::jeu::modifier_saison))
                    // Traductions de l'interface (feature 015, permission i18n.gerer).
                    .route("/i18n/langues", web::get().to(admin::i18n::lister_langues))
                    .route("/i18n/langues", web::post().to(admin::i18n::creer_langue))
                    .route("/i18n/langues/{code}", web::put().to(admin::i18n::modifier_langue))
                    .route("/i18n/langues/{code}", web::delete().to(admin::i18n::supprimer_langue))
                    .route("/i18n/modules", web::get().to(admin::i18n::lister_modules))
                    .route("/i18n/cles", web::get().to(admin::i18n::lister_cles))
                    .route("/i18n/cles/{cle}", web::put().to(admin::i18n::modifier_cle))
                    .route("/i18n/traductions/{langue}", web::put().to(admin::i18n::enregistrer_traductions))
                    .route("/i18n/export/{langue}", web::get().to(admin::i18n::exporter))
                    .route("/i18n/import/{langue}", web::post().to(admin::i18n::importer))
                    .route("/jeu/saisons/{id}/clore", web::post().to(admin::jeu::clore_saison))
                    .route("/jeu/joueurs", web::get().to(admin::jeu::lister_joueurs))
                    .route("/jeu/joueurs/{utilisateur_id}/annuler-gains", web::post().to(admin::jeu::annuler_gains))
                    .route("/jeu/defis", web::get().to(admin::jeu::lister_defis))
                    .route("/jeu/defis/{periodicite}/{date}", web::put().to(admin::jeu::programmer_defi))
                    .route("/jeu/defis/{periodicite}/{date}", web::delete().to(admin::jeu::deprogrammer_defi))
                    .route("/jeu/signalements", web::get().to(admin::jeu::lister_signalements))
                    .route("/jeu/signalements/{id}/decision", web::post().to(admin::jeu::decider_signalement))
                    // AfroLang - Salles publiques
                    .route("/salles", web::get().to(admin::salles::lister_salles))
                    .route("/salles", web::post().to(admin::salles::creer_salle))
                    .route("/salles/{id}", web::get().to(admin::salles::obtenir_salle))
                    .route("/salles/{id}", web::put().to(admin::salles::modifier_salle))
                    .route("/salles/{id}", web::delete().to(admin::salles::supprimer_salle))
                    // AfroLang - Salles privees (supervision)
                    .route("/salles-privees", web::get().to(admin::salles_privees::lister_salles_privees))
                    .route("/salles-privees/{id}", web::get().to(admin::salles_privees::obtenir_salle_privee))
                    // AfroLang - Sessions
                    .route("/sessions", web::get().to(admin::sessions_afrolang::lister_sessions))
                    .route("/sessions/{id}", web::get().to(admin::sessions_afrolang::obtenir_session))
                    .route("/sessions/{id}/participants", web::get().to(admin::sessions_afrolang::lister_participants))
                    .route("/sessions/{id}/tableau-blanc", web::get().to(admin::sessions_afrolang::obtenir_tableau_blanc))
                    // AfroLang - Modérateurs attitrés (feature 005, US3), salles publiques uniquement
                    .route("/afrolang/salles/{salle_id}/moderateurs", web::get().to(admin::moderateurs_afrolang::lister_moderateurs_attitres))
                    .route("/afrolang/salles/{salle_id}/moderateurs", web::post().to(admin::moderateurs_afrolang::designer_moderateur))
                    .route("/afrolang/salles/{salle_id}/moderateurs/{utilisateur_id}", web::delete().to(admin::moderateurs_afrolang::retirer_moderateur))
                    // AfroLang - Ressources & liens externes (feature 005, US6)
                    .route("/afrolang/publications", web::get().to(admin::publications_afrolang::lister_publications))
                    .route("/afrolang/publications/{id}/retirer", web::post().to(admin::publications_afrolang::retirer_publication))
                    .route("/africalive/videos", web::get().to(admin::africalive_videos::lister_videos))
                    .route("/africalive/videos/{id}/publier", web::post().to(admin::africalive_videos::publier_video))
                    .route("/africalive/videos/{id}/refuser", web::post().to(admin::africalive_videos::refuser_video))
                    .route("/afrolang/lexique", web::get().to(admin::lexique_afrolang::lister_mots))
                    .route("/afrolang/lexique/{id}/valider", web::post().to(admin::lexique_afrolang::valider_mot))
                    .route("/afrolang/lexique/{id}/refuser", web::post().to(admin::lexique_afrolang::refuser_mot))
                    .route("/afrolang/ressources/en-attente", web::get().to(admin::sessions_afrolang::lister_liens_en_attente))
                    .route("/afrolang/ressources/{id}/publier", web::post().to(admin::sessions_afrolang::publier_lien))
                    .route("/afrolang/ressources/{id}/refuser", web::post().to(admin::sessions_afrolang::refuser_lien))
                    // AfroLang - Archivage salles privées (feature 005, Phase 9)
                    .route("/afrolang/salles-privees/archiver-batch-utilisateur", web::post().to(admin::sessions_afrolang::archiver_batch_utilisateur))
                    .route("/afrolang/salles-privees/{id}/archiver", web::post().to(admin::sessions_afrolang::archiver_salle_privee))
                    .route("/afrolang/salles/{id}/desactiver", web::post().to(admin::sessions_afrolang::desactiver_salle_publique_avec_cascade))
                    // AfroLang - Modération admin (feature 001-ressources-fermeture-session)
                    .route("/afrolang/sessions/{session_id}/fermer-admin", web::post().to(admin::sessions_moderation::fermer_session_admin))
                    .route("/afrolang/salles/{salle_id}/reactiver", web::post().to(admin::sessions_moderation::reactiver_salle))
                    .route("/afrolang/salles/{salle_id}/historique-moderation", web::get().to(admin::sessions_moderation::historique_moderation))
                    // AfroLang - Pays d'origine (feature 001-afrolang-pays-origine)
                    .route("/afrolang/salles/{id}/pays", web::post().to(admin::salles::ajouter_pays_origine_salle))
                    .route("/afrolang/salles/{id}/pays/{pays_id}", web::delete().to(admin::salles::retirer_pays_origine_salle))
                    // AfroLang - Propositions communautaires (feature 001-admin-salles-publiques, US2)
                    .route("/afrolang/propositions", web::get().to(admin::propositions_salle::lister_propositions_admin))
                    .route("/afrolang/propositions/{id}", web::get().to(admin::propositions_salle::obtenir_proposition_admin))
                    .route("/afrolang/propositions/{id}/valider", web::patch().to(admin::propositions_salle::valider_proposition))
                    .route("/afrolang/propositions/{id}/rejeter", web::patch().to(admin::propositions_salle::rejeter_proposition))
                    // AfroLang - Administrateurs de salle publique (feature 001-admin-salles-publiques, US3)
                    .route("/afrolang/salles/{salle_id}/administrateurs", web::get().to(admin::salles::lister_administrateurs_salle))
                    .route("/afrolang/salles/{salle_id}/administrateurs", web::post().to(admin::salles::nommer_administrateur_salle))
                    .route("/afrolang/salles/{salle_id}/administrateurs/{utilisateur_id}", web::delete().to(admin::salles::revoquer_administrateur_salle))
                    // Gouvernance - FactCheck
                    .route("/factcheck-sujets", web::get().to(admin::factcheck_sujets::lister))
                    .route("/factcheck-sujets/{id}", web::put().to(admin::factcheck_sujets::modifier))
                    .route("/factcheck-sujets/{id}/accepter", web::post().to(admin::factcheck_sujets::accepter))
                    .route("/factcheck-sujets/{id}/refuser", web::post().to(admin::factcheck_sujets::refuser))
                    .route("/factcheck-sujets/{id}/verifier", web::post().to(admin::factcheck_sujets::verifier))
                    .route("/factcheck-sujets/{id}/retirer", web::post().to(admin::factcheck_sujets::retirer))
                    .route("/factcheck", web::get().to(admin::gouvernance::lister_factchecks))
                    .route("/factcheck", web::post().to(admin::gouvernance::creer_factcheck))
                    .route("/factcheck/{id}", web::get().to(admin::gouvernance::obtenir_factcheck))
                    .route("/factcheck/{id}", web::put().to(admin::gouvernance::modifier_factcheck))
                    .route("/factcheck/{id}", web::delete().to(admin::gouvernance::supprimer_factcheck))
                    .route("/factcheck/{id}/commentaires", web::get().to(admin::gouvernance::lister_commentaires_factcheck))
                    .route("/factcheck/{id}/commentaires/{commentaire_id}", web::delete().to(admin::gouvernance::supprimer_commentaire_factcheck))
                    .route("/factcheck/{id}/reactions", web::get().to(admin::gouvernance::obtenir_reactions_factcheck))
                    // Gouvernance - Mauvaises pratiques
                    .route("/goodhabits", web::get().to(admin::gouvernance::lister_bonnes_pratiques))
                    .route("/goodhabits", web::post().to(admin::gouvernance::creer_bonne_pratique))
                    .route("/goodhabits/{id}", web::get().to(admin::gouvernance::obtenir_bonne_pratique))
                    .route("/goodhabits/{id}", web::put().to(admin::gouvernance::modifier_bonne_pratique))
                    .route("/goodhabits/{id}", web::delete().to(admin::gouvernance::supprimer_bonne_pratique))
                    .route("/goodhabits/{id}/medias", web::get().to(admin::gouvernance::lister_medias_bonne_pratique))
                    .route("/goodhabits/{id}/medias", web::post().to(admin::gouvernance::ajouter_media_bonne_pratique))
                    .route("/goodhabits/{id}/medias/{media_id}", web::delete().to(admin::gouvernance::retirer_media_bonne_pratique))
                    // Gouvernance - Idees forces
                    .route("/idea-forces", web::get().to(admin::gouvernance::lister_idea_forces))
                    .route("/idea-forces", web::post().to(admin::gouvernance::creer_idea_force))
                    .route("/idea-forces/{id}", web::get().to(admin::gouvernance::obtenir_idea_force))
                    .route("/idea-forces/{id}", web::put().to(admin::gouvernance::modifier_idea_force))
                    .route("/idea-forces/{id}", web::delete().to(admin::gouvernance::supprimer_idea_force))
                    .route("/idea-forces/{id}/medias", web::get().to(admin::gouvernance::lister_medias_idea_force))
                    .route("/idea-forces/{id}/medias", web::post().to(admin::gouvernance::ajouter_media_idea_force))
                    .route("/idea-forces/{id}/medias/{media_id}", web::delete().to(admin::gouvernance::retirer_media_idea_force))
                    // Medias & Contenus - Stations Radio
                    .route("/stations-radio", web::get().to(admin::radio_tele::lister_stations_radio))
                    .route("/stations-radio", web::post().to(admin::radio_tele::creer_station_radio))
                    .route("/stations-radio/{id}", web::get().to(admin::radio_tele::obtenir_station_radio))
                    .route("/stations-radio/{id}", web::put().to(admin::radio_tele::modifier_station_radio))
                    .route("/stations-radio/{id}", web::delete().to(admin::radio_tele::supprimer_station_radio))
                    // Medias & Contenus - Chaines TV
                    .route("/chaines-tv", web::get().to(admin::radio_tele::lister_chaines_tv))
                    .route("/chaines-tv", web::post().to(admin::radio_tele::creer_chaine_tv))
                    .route("/chaines-tv/{id}", web::get().to(admin::radio_tele::obtenir_chaine_tv))
                    .route("/chaines-tv/{id}", web::put().to(admin::radio_tele::modifier_chaine_tv))
                    .route("/chaines-tv/{id}", web::delete().to(admin::radio_tele::supprimer_chaine_tv))
                    // Medias & Contenus - Evenements
                    .route("/evenements", web::get().to(admin::evenements::lister_evenements))
                    .route("/evenements", web::post().to(admin::evenements::creer_evenement))
                    .route("/evenements/{id}", web::get().to(admin::evenements::obtenir_evenement))
                    .route("/evenements/{id}", web::put().to(admin::evenements::modifier_evenement))
                    .route("/evenements/{id}", web::delete().to(admin::evenements::supprimer_evenement))
                    .route("/evenements/{id}/etat", web::patch().to(admin::evenements::changer_etat_evenement))
                    .route("/evenements/{id}/inscriptions", web::get().to(admin::evenements::lister_inscriptions))
                    .route("/evenements/{id}/inscriptions/{insc_id}/statut", web::patch().to(admin::evenements::changer_statut_inscription))
                    .route("/evenements/{id}/inscriptions/stats", web::get().to(admin::evenements::stats_inscriptions))
                    // Medias & Contenus - MOOC
                    .route("/mooc", web::get().to(admin::mooc::lister_moocs))
                    .route("/mooc", web::post().to(admin::mooc::creer_mooc))
                    // Programme (chapitres/leçons) : /mooc/upload AVANT /mooc/{id} pour ne pas être capturé par {id}
                    .route("/mooc/upload", web::post().to(admin::formation_contenu::uploader_fichier_formation))
                    .route("/mooc/{id}/chapitres", web::get().to(admin::formation_contenu::lister_contenu))
                    .route("/mooc/{id}/chapitres", web::post().to(admin::formation_contenu::creer_chapitre))
                    .route("/mooc/{id}/chapitres/reordonner", web::put().to(admin::formation_contenu::reordonner_chapitres))
                    .route("/mooc/{id}", web::get().to(admin::mooc::obtenir_mooc))
                    .route("/mooc/{id}", web::put().to(admin::mooc::modifier_mooc))
                    .route("/mooc/{id}", web::delete().to(admin::mooc::supprimer_mooc))
                    .route("/mooc/{id}/etat", web::patch().to(admin::mooc::changer_etat_mooc))
                    .route("/mooc/{id}/inscriptions", web::get().to(admin::mooc::lister_inscriptions))
                    .route("/mooc/{id}/inscriptions/stats", web::get().to(admin::mooc::stats_inscriptions))
                    // Programme (chapitres/leçons) : édition directe par id
                    .route("/chapitres/{chapitre_id}", web::put().to(admin::formation_contenu::modifier_chapitre))
                    .route("/chapitres/{chapitre_id}", web::delete().to(admin::formation_contenu::supprimer_chapitre))
                    .route("/chapitres/{chapitre_id}/lecons", web::post().to(admin::formation_contenu::creer_lecon))
                    .route("/chapitres/{chapitre_id}/lecons/reordonner", web::put().to(admin::formation_contenu::reordonner_lecons))
                    .route("/lecons/{lecon_id}", web::put().to(admin::formation_contenu::modifier_lecon))
                    .route("/lecons/{lecon_id}", web::delete().to(admin::formation_contenu::supprimer_lecon))
                    // Medias & Contenus - Livres (Bibliotheque)
                    .route("/livres", web::get().to(admin::livres::lister_livres))
                    .route("/livres", web::post().to(admin::livres::creer_livre))
                    .route("/livres/{id}", web::get().to(admin::livres::obtenir_livre))
                    .route("/livres/{id}", web::put().to(admin::livres::modifier_livre))
                    .route("/livres/{id}", web::delete().to(admin::livres::supprimer_livre))
                    .route("/livres/{id}/etat", web::patch().to(admin::livres::changer_etat_livre))
                    .route("/livres/{id}/tags", web::post().to(admin::livres::ajouter_tag))
                    .route("/livres/{id}/tags/{tag_id}", web::delete().to(admin::livres::retirer_tag))
                    // Dashboard
                    .route("/dashboard/stats", web::get().to(admin::dashboard::obtenir_stats))
                    .route("/dashboard/activite-recente", web::get().to(admin::dashboard::lister_activite_recente))
                    .route("/dashboard/tendances", web::get().to(admin::dashboard::obtenir_tendances))
                    .route("/a-traiter", web::get().to(admin::dashboard::lister_a_traiter))
                    .route("/aujourdhui", web::get().to(admin::dashboard::obtenir_aujourdhui))
                    // Relecture des publications du fil (migration 83)
                    .route("/fil/publications", web::get().to(admin::publications_fil::lister))
                    .route("/fil/publications/{id}/decision", web::put().to(admin::publications_fil::decider))
                    // Audit & Logs
                    .route("/audit", web::get().to(admin::audit::lister_audit))
                    .route("/audit/{id}", web::get().to(admin::audit::obtenir_audit))
                    // Profils Pays - CRUD principal
                    .route("/profils-pays", web::get().to(admin::profils_pays::lister_fiches_pays))
                    .route("/profils-pays", web::post().to(admin::profils_pays::creer_fiche_pays))
                    // Profils Pays - Contributions (routes statiques avant parametrees)
                    .route("/profils-pays/contributions", web::get().to(admin::profils_pays::lister_contributions))
                    .route("/profils-pays/contributions/{contrib_id}", web::get().to(admin::profils_pays::obtenir_contribution))
                    .route("/profils-pays/contributions/{contrib_id}/etat", web::patch().to(admin::profils_pays::moderer_contribution))
                    .route("/profils-pays/contributions/{contrib_id}/retirer", web::post().to(admin::profils_pays::retirer_contribution_approuvee))
                    // Contributions suspendues par signalement communautaire (réactivation)
                    .route("/profils-pays/contributions-suspendues", web::get().to(admin::profils_pays::lister_contributions_suspendues))
                    .route("/profils-pays/contributions-suspendues/{type_objet}/{objet_id}/reactiver", web::post().to(admin::profils_pays::reactiver_contribution))
                    // Profils Pays - Routes parametrees
                    .route("/profils-pays/{id}", web::get().to(admin::profils_pays::obtenir_fiche_pays))
                    .route("/profils-pays/{id}", web::put().to(admin::profils_pays::modifier_fiche_pays))
                    .route("/profils-pays/{id}", web::delete().to(admin::profils_pays::supprimer_fiche_pays))
                    .route("/profils-pays/{id}/debloquer", web::patch().to(admin::profils_pays::debloquer_fiche_pays))
                    // Profils Pays - Regions
                    .route("/profils-pays/{id}/regions", web::get().to(admin::profils_pays::lister_regions))
                    .route("/profils-pays/{id}/regions", web::post().to(admin::profils_pays::creer_region))
                    .route("/profils-pays/{id}/regions/{region_id}", web::put().to(admin::profils_pays::modifier_region))
                    .route("/profils-pays/{id}/regions/{region_id}", web::delete().to(admin::profils_pays::supprimer_region))
                    // Profils Pays - Groupes ethniques
                    .route("/profils-pays/{id}/groupes-ethniques", web::get().to(admin::profils_pays::lister_groupes_ethniques))
                    .route("/profils-pays/{id}/groupes-ethniques", web::post().to(admin::profils_pays::creer_groupe_ethnique))
                    .route("/profils-pays/{id}/groupes-ethniques/{ge_id}", web::put().to(admin::profils_pays::modifier_groupe_ethnique))
                    .route("/profils-pays/{id}/groupes-ethniques/{ge_id}", web::delete().to(admin::profils_pays::supprimer_groupe_ethnique))
                    // Profils Pays - Alliances interethniques
                    .route("/profils-pays/{id}/alliances", web::get().to(admin::profils_pays::lister_alliances))
                    .route("/profils-pays/{id}/alliances", web::post().to(admin::profils_pays::creer_alliance))
                    .route("/profils-pays/{id}/alliances/{alliance_id}", web::put().to(admin::profils_pays::modifier_alliance))
                    .route("/profils-pays/{id}/alliances/{alliance_id}", web::delete().to(admin::profils_pays::supprimer_alliance))
                    // Profils Pays - Contes & Histoires
                    .route("/profils-pays/{id}/contes", web::get().to(admin::profils_pays::lister_contes))
                    .route("/profils-pays/{id}/contes", web::post().to(admin::profils_pays::creer_conte))
                    .route("/profils-pays/{id}/contes/{conte_id}", web::put().to(admin::profils_pays::modifier_conte))
                    .route("/profils-pays/{id}/contes/{conte_id}", web::delete().to(admin::profils_pays::supprimer_conte))
                    // Profils Pays - Sites touristiques
                    .route("/profils-pays/{id}/sites-touristiques", web::get().to(admin::profils_pays::lister_sites_touristiques))
                    .route("/profils-pays/{id}/sites-touristiques", web::post().to(admin::profils_pays::creer_site_touristique))
                    .route("/profils-pays/{id}/sites-touristiques/{site_id}", web::put().to(admin::profils_pays::modifier_site_touristique))
                    .route("/profils-pays/{id}/sites-touristiques/{site_id}", web::delete().to(admin::profils_pays::supprimer_site_touristique))
                    .route("/profils-pays/{id}/sites-touristiques/{site_id}/verification", web::patch().to(admin::profils_pays::definir_verification_site))
                    // Moderation des avis de site (US5)
                    .route("/sites-touristiques/avis/{avis_id}/masquer", web::patch().to(admin::profils_pays::masquer_avis_site))
                    // Profils Pays - Secteurs de developpement
                    .route("/profils-pays/{id}/secteurs", web::get().to(admin::profils_pays::lister_secteurs))
                    .route("/profils-pays/{id}/secteurs", web::post().to(admin::profils_pays::creer_secteur))
                    .route("/profils-pays/{id}/secteurs/{secteur_id}", web::put().to(admin::profils_pays::modifier_secteur))
                    .route("/profils-pays/{id}/secteurs/{secteur_id}", web::delete().to(admin::profils_pays::supprimer_secteur))
                    // Profils Pays - Saisons
                    .route("/profils-pays/{id}/saisons", web::get().to(admin::profils_pays::lister_saisons))
                    .route("/profils-pays/{id}/saisons", web::post().to(admin::profils_pays::creer_saison))
                    .route("/profils-pays/{id}/saisons/{saison_id}", web::put().to(admin::profils_pays::modifier_saison))
                    .route("/profils-pays/{id}/saisons/{saison_id}", web::delete().to(admin::profils_pays::supprimer_saison))
                    // Profils Pays - Liens interethniques
                    .route("/profils-pays/{id}/liens-interethniques", web::get().to(admin::profils_pays::lister_liens_interethniques))
                    .route("/profils-pays/{id}/liens-interethniques", web::post().to(admin::profils_pays::creer_lien_interethnique))
                    .route("/profils-pays/{id}/liens-interethniques/{lien_id}", web::put().to(admin::profils_pays::modifier_lien_interethnique))
                    .route("/profils-pays/{id}/liens-interethniques/{lien_id}", web::delete().to(admin::profils_pays::supprimer_lien_interethnique))
                    // Retrouve Amis - Avis de recherche
                    .route("/retrouve-amis/avis", web::get().to(admin::retrouve_amis::lister_avis_admin))
                    .route("/retrouve-amis/avis/{id}", web::get().to(admin::retrouve_amis::detail_avis_admin))
                    .route("/retrouve-amis/avis/{id}/etat", web::patch().to(admin::retrouve_amis::changer_etat_avis))
                    // Retrouve Amis - Signalements
                    .route("/retrouve-amis/signalements", web::get().to(admin::retrouve_amis::lister_signalements))
                    .route("/retrouve-amis/signalements/{id}", web::get().to(admin::retrouve_amis::detail_signalement))
                    .route("/retrouve-amis/signalements/{id}/moderer", web::patch().to(admin::retrouve_amis::moderer_signalement))
                    // Retrouve Amis - Statistiques
                    .route("/retrouve-amis/statistiques", web::get().to(admin::retrouve_amis::statistiques))
                    // Retrouve Amis - Demandes de retrait
                    .route("/retrouve-amis/demandes-retrait", web::get().to(admin::retrouve_amis::lister_demandes_retrait))
                    .route("/retrouve-amis/demandes-retrait/{id}/statuer", web::patch().to(admin::retrouve_amis::statuer_demande_retrait))
                    // Vidafrica - Vidéos
                    .route("/vidafrica/videos", web::get().to(admin::vidafrica::lister_videos))
                    .route("/vidafrica/videos", web::post().to(admin::vidafrica::creer_video))
                    .route("/vidafrica/videos/{id}", web::get().to(admin::vidafrica::obtenir_video))
                    .route("/vidafrica/videos/{id}", web::put().to(admin::vidafrica::modifier_video))
                    .route("/vidafrica/videos/{id}", web::delete().to(admin::vidafrica::supprimer_video))
                    .route("/vidafrica/videos/{id}/etat", web::patch().to(admin::vidafrica::changer_etat_video))
                    // Vidafrica - Pistes de sous-titres
                    .route("/vidafrica/videos/{video_id}/pistes", web::get().to(admin::vidafrica::lister_pistes))
                    .route("/vidafrica/videos/{video_id}/pistes", web::post().to(admin::vidafrica::creer_piste))
                    .route("/vidafrica/pistes/{id}/etat", web::patch().to(admin::vidafrica::changer_etat_piste))
                    .route("/vidafrica/pistes/{id}", web::delete().to(admin::vidafrica::supprimer_piste))
                    // Vidafrica - Segments
                    .route("/vidafrica/pistes/{piste_id}/segments", web::get().to(admin::vidafrica::lister_segments))
                    .route("/vidafrica/pistes/{piste_id}/segments", web::post().to(admin::vidafrica::creer_segment))
                    .route("/vidafrica/pistes/{piste_id}/segments/reordonner", web::put().to(admin::vidafrica::reordonner_segments))
                    .route("/vidafrica/segments/{id}", web::put().to(admin::vidafrica::modifier_segment))
                    .route("/vidafrica/segments/{id}", web::delete().to(admin::vidafrica::supprimer_segment))
                    // Vidafrica - Timings mot
                    .route("/vidafrica/segments/{segment_id}/timings-mot", web::post().to(admin::vidafrica::enregistrer_timings_mot))
                    .route("/vidafrica/segments/{segment_id}/timings-mot", web::delete().to(admin::vidafrica::supprimer_timings_mot))
                    // Bibliotheques Humaines admin (US1 + US2)
                    .route("/bibliotheques-humaines", web::get().to(admin::bibliotheques_humaines::lister_demandes))
                    .route("/bibliotheques-humaines/{id}", web::get().to(admin::bibliotheques_humaines::obtenir_demande))
                    .route("/bibliotheques-humaines/{id}/valider", web::patch().to(admin::bibliotheques_humaines::valider_demande))
                    .route("/bibliotheques-humaines/{id}/rejeter", web::patch().to(admin::bibliotheques_humaines::rejeter_demande))
                    // Humantech (migration 96) : vérification d'identité, récits, signalements
                    .route("/bibliotheques-humaines/{id}/verification", web::put().to(admin::humantech::verifier))
                    .route("/bibliotheques-humaines/{id}/verification", web::delete().to(admin::humantech::retirer_verification))
                    .route("/humantech/recits", web::get().to(admin::humantech::lister_recits))
                    .route("/humantech/recits/{id}/valider", web::post().to(admin::humantech::valider_recit))
                    .route("/humantech/recits/{id}/refuser", web::post().to(admin::humantech::refuser_recit))
                    .route("/humantech/signalements", web::get().to(admin::humantech::lister_signalements))
                    .route("/humantech/demandes/{id}/garder", web::post().to(admin::humantech::garder_demande))
                    .route("/humantech/demandes/{id}/retirer", web::post().to(admin::humantech::retirer_demande))
                    // Demandes d'expertise admin (US2)
                    .route("/experts", web::get().to(admin::expertise::lister_demandes))
                    .route("/experts/{id}", web::get().to(admin::expertise::obtenir_demande))
                    .route("/experts/{id}/valider", web::patch().to(admin::expertise::valider_demande))
                    .route("/experts/{id}/rejeter", web::patch().to(admin::expertise::rejeter_demande)),
            )
            // Routes Retrouve Amis
            .service(
                web::scope("/retrouve-amis")
                    // Pays (liste publique sans auth)
                    .route("/pays", web::get().to(retrouve_amis::lister_pays))
                    // Pages publiques (sans auth)
                    .route("/public/rechercher", web::get().to(retrouve_amis_public::rechercher_avis_publics))
                    .route("/public/{slug}", web::get().to(retrouve_amis_public::detail_avis_public))
                    .route("/public/{slug}/partage", web::post().to(retrouve_amis_public::incrementer_partage))
                    // Signalement, demande de retrait et reponse depuis la page publique (avec auth)
                    .route("/public/{slug}/signaler", web::post().to(retrouve_amis::signaler_avis_public))
                    .route("/public/{slug}/demande-retrait", web::post().to(retrouve_amis::demander_retrait))
                    .route("/public/{slug}/repondre", web::post().to(retrouve_amis::repondre_avis_public))
                    // Avis de recherche
                    .route("/avis", web::post().to(retrouve_amis::creer_avis))
                    .route("/avis", web::get().to(retrouve_amis::lister_avis))
                    .route("/avis/{id}", web::get().to(retrouve_amis::detail_avis))
                    .route("/avis/{id}", web::put().to(retrouve_amis::modifier_avis))
                    .route("/avis/{id}/cloturer", web::patch().to(retrouve_amis::cloturer_avis))
                    .route("/avis/{id}", web::delete().to(retrouve_amis::supprimer_avis))
                    // Route publier_avis supprimee (003) : publication automatique a la creation
                    .route("/avis/{id}/signaler", web::post().to(retrouve_amis::signaler_avis))
                    // Correspondances
                    .route("/correspondances", web::get().to(retrouve_amis::lister_correspondances))
                    .route("/correspondances/{id}", web::get().to(retrouve_amis::detail_correspondance))
                    .route("/correspondances/{id}/accepter", web::post().to(retrouve_amis::accepter_correspondance))
                    .route("/correspondances/{id}/refuser", web::post().to(retrouve_amis::refuser_correspondance))
                    // Notifications
                    .route("/notifications", web::get().to(retrouve_amis::lister_notifications))
                    .route("/notifications/{id}/lire", web::patch().to(retrouve_amis::marquer_lu))
                    .route("/notifications/tout-lire", web::patch().to(retrouve_amis::tout_marquer_lu))
                    // Tableau de bord
                    .route("/tableau-de-bord", web::get().to(retrouve_amis::tableau_de_bord)),
            )
            // Routes des livres
            .service(
                web::scope("/livres")
                    .route("", web::get().to(livres::lister_livres))
                    .route("", web::post().to(livres::creer_livre))
                    .route("/{id}", web::get().to(livres::obtenir_livre))
                    .route("/{id}", web::delete().to(livres::supprimer_livre)),
            )
            // Routes des bibliotheques humaines
            .service(
                web::scope("/bibliotheques-humaines")
                    .route("", web::get().to(bibliotheques_humaines::lister_biblios))
                    .route("/specialites", web::get().to(bibliotheques_humaines::lister_specialites))
                    .route("/inscription", web::post().to(bibliotheques_humaines::inscrire_biblio))
                    .route("/moi/demande", web::get().to(bibliotheques_humaines::ma_demande))
                    .route("/{id}", web::get().to(bibliotheques_humaines::obtenir_biblio))
                    .route("/{id}/reaction", web::post().to(bibliotheques_humaines::reagir_biblio))
                    .route("/{id}/commentaires", web::get().to(bibliotheques_humaines::lister_commentaires_biblio))
                    .route("/{id}/commentaires", web::post().to(bibliotheques_humaines::creer_commentaire_biblio))
                    .route("/{id}/commentaires/{commentaire_id}", web::delete().to(bibliotheques_humaines::supprimer_commentaire_biblio))
                    .route("/{id}/recommandation", web::post().to(bibliotheques_humaines::recommander_biblio))
                    .route("/{id}/recommandation", web::delete().to(bibliotheques_humaines::retirer_recommandation_biblio))
                    .route("/{id}/recommandations", web::get().to(bibliotheques_humaines::lister_recommandations_biblio)),
            )
            // Routes des centres culturels
            .service(
                web::scope("/centres-culturels")
                    .route("", web::get().to(centres_culturels::lister_centres))
                    .route("/{id}", web::get().to(centres_culturels::obtenir_centre))
                    .route("/{centre_id}/programmations/{id}", web::get().to(centres_culturels::obtenir_programmation))
                    .route("/{centre_id}/programmations/{id}/inscription", web::post().to(centres_culturels::inscrire_programmation))
                    .route("/{centre_id}/programmations/{id}/inscription", web::delete().to(centres_culturels::desinscrire_programmation)),
            )
            // Routes de gouvernance citoyenne
            .service(
                web::scope("/gouvernance")
                    .route("/stats", web::get().to(gouvernance::obtenir_stats))
                    .route("/contributions", web::get().to(gouvernance::lister_contributions))
                    .route("/partages", web::get().to(gouvernance::lister_partages_contributions))
                    .route("/partages", web::post().to(gouvernance::partager_contribution))
                    .route("/factcheck", web::post().to(gouvernance::creer_factcheck_public))
                    .route("/factcheck/upload-preuve", web::post().to(gouvernance::uploader_preuve_factcheck))
                    .route("/factcheck/{id}/reaction", web::post().to(gouvernance::reagir_factcheck))
                    .route("/factcheck/{id}/signalement", web::post().to(gouvernance::signaler_factcheck))
                    .route("/goodhabits", web::post().to(gouvernance::creer_bonne_pratique_public))
                    .route("/idea-forces", web::post().to(gouvernance::creer_idea_force_public)),
            )
            // Liste publique des pays pour selecteurs
            .route("/pays", web::get().to(gouvernance::lister_pays_public))
            // Routes Codi-Moi
            .service(
                web::scope("/codimoi")
                    .route("", web::get().to(codimoi::lister_posts))
                    .route("", web::post().to(codimoi::creer_post))
                    .route("/{id}", web::get().to(codimoi::obtenir_post))
                    .route("/{id}/reaction", web::post().to(codimoi::reagir))
                    .route("/{id}/commentaires", web::get().to(codimoi::lister_commentaires))
                    .route("/{id}/commentaires", web::post().to(codimoi::creer_commentaire)),
            )
            // Internationalisation du front-office (feature 015), sans authentification.
            .service(
                web::scope("/i18n")
                    .route("/langues", web::get().to(i18n::lister_langues))
                    .route("/messages/{code}", web::get().to(i18n::obtenir_messages)),
            )
            // Routes des activités ludiques (feature 013).
            // Règle d'ordre du scope : tout segment littéral se déclare AVANT le
            // motif paramétré de même profondeur (`/defis/courants` avant
            // `/defis/{id}/…`), sinon 404 « UUID parsing failed ».
            .service(
                web::scope("/jeu")
                    .route("/modules", web::get().to(jeu::lister_modules))
                    // Les événements (feature 019).
                    .route("/journees", web::get().to(jeu_evenement::lister_journees))
                    .route("/memoire-des-familles", web::get().to(jeu_concours::memoire_des_familles))
                    .route("/journees/{id}", web::get().to(jeu_evenement::obtenir_journee))
                    .route("/fresques", web::get().to(jeu_evenement::lister_fresques))
                    .route("/fresques/{id}", web::get().to(jeu_evenement::obtenir_fresque))
                    .route("/fresques/{id}/poses", web::get().to(jeu_evenement::rattraper_fresque))
                    .route("/fresques/{id}/poses", web::post().to(jeu_evenement::poser_pixel))
                    // Le direct (feature 018).
                    .route("/directs", web::get().to(jeu_direct::lister_matchs))
                    .route("/directs/{id}", web::get().to(jeu_direct::obtenir_match))
                    .route("/directs/{id}/etat", web::get().to(jeu_direct::etat_match))
                    .route("/directs/{id}/voter", web::post().to(jeu_direct::voter))
                    .route("/directs/{id}/jeton", web::get().to(jeu_direct::jeton))
                    .route("/quiz", web::get().to(jeu_direct::lister_quiz))
                    .route("/quiz/{id}/etat", web::get().to(jeu_direct::etat_quiz))
                    .route("/quiz/{id}/inscription", web::post().to(jeu_direct::inscrire))
                    .route("/quiz/{id}/repondre", web::post().to(jeu_direct::repondre))
                    // Bataille des alliances (feature 017).
                    .route("/joutes", web::get().to(jeu_alliance::lister))
                    .route("/joutes/{id}", web::get().to(jeu_alliance::obtenir))
                    .route("/joutes/{id}/repliques", web::post().to(jeu_alliance::soumettre))
                    .route("/joutes/{id}/manches/{numero}/voter", web::post().to(jeu_alliance::voter))
                    .route("/repliques/{id}/signaler", web::post().to(jeu_alliance::signaler))
                    // Ligues, série et titres (feature 017) : littéraux avant `{id}`.
                    .route("/moi/tableau", web::get().to(jeu_ligue::mon_tableau))
                    .route("/ligues/{id}", web::get().to(jeu_ligue::ligue))
                    .route("/modules/{code}/titres", web::get().to(jeu_ligue::titres_module))
                    .route("/titres/{utilisateur_id}", web::get().to(jeu_ligue::titres_membre))
                    // Le jeu dans le fil (feature 016).
                    .route("/fil", web::get().to(jeu_fil::fil))
                    .route("/fil/vrai-ou-fake/{epreuve_id}/repondre", web::post().to(jeu_fil::repondre_vrai_ou_fake))
                    .route("/batailles", web::get().to(jeu_fil::lister_batailles))
                    .route("/batailles/{id}", web::get().to(jeu_fil::obtenir_bataille))
                    .route("/batailles/{id}/voter", web::post().to(jeu_fil::voter))
                    // Concours (feature 014) : `mes-participations` AVANT `{id}`.
                    .route("/concours", web::get().to(jeu_concours::lister_concours))
                    .route("/concours/mes-participations", web::get().to(jeu_concours::mes_participations))
                    .route("/concours/{id}", web::get().to(jeu_concours::obtenir_concours))
                    .route("/concours/{id}/participations", web::get().to(jeu_concours::galerie))
                    .route("/concours/{id}/participations", web::post().to(jeu_concours::deposer))
                    .route("/concours/{id}/participations/{pid}", web::put().to(jeu_concours::remplacer))
                    .route("/concours/{id}/participations/{pid}", web::delete().to(jeu_concours::retirer))
                    .route("/concours/{id}/confrontations", web::post().to(jeu_concours::confrontation_courante))
                    .route("/concours/{id}/tableau", web::get().to(jeu_concours::tableau))
                    .route("/concours/{id}/matchs/{match_id}/voter", web::post().to(jeu_concours::voter_match))
                    .route("/concours/{id}/confrontations/{cid}/voter", web::post().to(jeu_concours::voter))
                    .route("/concours/{id}/confrontations/{cid}/illisible", web::post().to(jeu_concours::declarer_illisible))
                    .route("/concours/{id}/participations/{pid}/signaler", web::post().to(jeu_concours::signaler))
                    .route("/pose/combinaisons", web::get().to(jeu_tour::combinaisons))
                    .route("/mystere/zones", web::get().to(jeu_mini_jeux::zones_mystere))
                    .route("/ligue/amis", web::get().to(jeu_ligue_amis::classement_amis))
                    .route("/ligues-privees", web::get().to(jeu_ligue_amis::mes_ligues))
                    .route("/ligues-privees", web::post().to(jeu_ligue_amis::creer))
                    .route("/ligues-privees/rejoindre", web::post().to(jeu_ligue_amis::rejoindre))
                    .route("/ligues-privees/{id}", web::get().to(jeu_ligue_amis::detail))
                    .route("/ligues-privees/{id}", web::patch().to(jeu_ligue_amis::modifier))
                    .route("/ligues-privees/{id}", web::delete().to(jeu_ligue_amis::supprimer))
                    .route("/ligues-privees/{id}/quitter", web::post().to(jeu_ligue_amis::quitter))
                    .route("/notifications/preferences", web::get().to(jeu_ligue_amis::preferences))
                    .route("/notifications/preferences", web::put().to(jeu_ligue_amis::modifier_preferences))
                    .route("/notifications/desabonnement", web::post().to(jeu_ligue_amis::desabonnement))
                    .route("/mystere/parties", web::post().to(jeu_mini_jeux::lancer_mystere))
                    .route("/parties/{id}/essai", web::post().to(jeu_mini_jeux::essai))
                    .route("/puzzle/records", web::get().to(jeu_mini_jeux::records_puzzle))
                    .route("/puzzle/parties", web::post().to(jeu_mini_jeux::lancer_puzzle))
                    .route("/puzzle/parties/{id}/terminer", web::post().to(jeu_mini_jeux::terminer_puzzle))
                    .route("/pose/parties", web::post().to(jeu_tour::lancer_pose))
                    .route("/tour", web::get().to(jeu_tour::plateau))
                    .route("/tour/apercu", web::get().to(jeu_tour::apercu))
                    .route("/tour/etapes", web::post().to(jeu_tour::lancer_etape))
                    .route("/tour/decors/{iso}", web::get().to(jeu_tour::decor_arrivee))
                    // Visites guidées (feature 023) : segments littéraux
                    // (`tentatives`) AVANT `{id}`, sinon ils seraient captés.
                    .route("/visites/tentatives/{tid}/arrets/{arret}/viser", web::post().to(jeu_visite::viser))
                    .route("/visites/tentatives/{tid}/arrets/{arret}/quiz", web::post().to(jeu_visite::quiz))
                    .route("/visites/tentatives/{tid}/arrets/{arret}/franchir", web::post().to(jeu_visite::franchir))
                    .route("/visites/tentatives/{tid}/arrets/{arret}/points/{pid}/passer", web::post().to(jeu_visite::passer))
                    .route("/visites/tentatives/{tid}/terminer", web::post().to(jeu_visite::terminer))
                    .route("/visites/{id}/tentatives", web::post().to(jeu_visite::commencer))
                    .route("/cuisine", web::get().to(jeu_cuisine::lister))
                    // Avant `/cuisine/{slug}` : « ingredients » serait pris pour un plat.
                    .route("/cuisine/ingredients", web::get().to(jeu_cuisine::lister_ingredients))
                    .route("/cuisine/ingredients/{slug}", web::get().to(jeu_cuisine::obtenir_ingredient))
                    .route("/cuisine/{slug}", web::get().to(jeu_cuisine::obtenir))
                    .route("/cuisine/{slug}/epreuve", web::post().to(jeu_cuisine::jouer))
                    .route("/decouvertes", web::get().to(jeu_decouverte::lister))
                    .route("/decouvertes/{slug}", web::get().to(jeu_decouverte::obtenir))
                    .route("/decouvertes/{slug}/epreuve", web::post().to(jeu_decouverte::jouer))
                    .route("/visites", web::get().to(jeu_visite::lister))
                    .route("/visites/{slug}", web::get().to(jeu_visite::presentation))
                    .route("/sites/{site_id}/visite", web::get().to(jeu_visite::visite_du_site))
                    // Contes du terroir (feature 027) : segments littéraux
                    // (`lectures`, `veillee`) AVANT `{id}` / `{slug}`.
                    .route("/contes/lectures/{lid}/scenes/{rang}", web::get().to(jeu_conte::scene))
                    .route("/contes/lectures/{lid}/scenes/{scene}/pari", web::post().to(jeu_conte::parier))
                    .route("/contes/lectures/{lid}/scenes/{scene}/viser", web::post().to(jeu_conte::viser))
                    .route("/contes/lectures/{lid}/scenes/{scene}/franchir", web::post().to(jeu_conte::franchir))
                    .route("/contes/lectures/{lid}/details/{did}/passer", web::post().to(jeu_conte::passer))
                    .route("/contes/lectures/{lid}/terminer", web::post().to(jeu_conte::terminer))
                    .route("/contes/carnet", web::get().to(jeu_conte::carnet))
                    .route("/contes/{id}/lectures", web::post().to(jeu_conte::commencer))
                    .route("/contes/{id}/signaler", web::post().to(jeu_conte::signaler))
                    .route("/contes/{slug}/veillee", web::get().to(jeu_conte::veillee))
                    .route("/contes", web::get().to(jeu_conte::lister))
                    .route("/contes/{slug}", web::get().to(jeu_conte::presentation))
                    .route("/parties", web::post().to(jeu::creer_partie))
                    .route("/parties/{id}", web::get().to(jeu::obtenir_partie))
                    .route("/parties/{id}/suivante", web::post().to(jeu::partie_suivante))
                    .route("/parties/{id}/repondre", web::post().to(jeu::partie_repondre))
                    .route("/parties/{id}/injouable", web::post().to(jeu::partie_injouable))
                    .route("/parties/{id}/indices", web::post().to(jeu::partie_indice))
                    .route("/epreuves/{id}/signaler", web::post().to(jeu::signaler_epreuve))
                    // `/defis/courants` AVANT `/defis/{id}/…`.
                    .route("/defis/courants", web::get().to(jeu_defi::defis_courants))
                    .route("/defis/{id}/jouer", web::post().to(jeu_defi::jouer_defi))
                    .route("/defis/{id}/resultats", web::get().to(jeu_defi::resultats_defi))
                    .route("/saisons", web::get().to(jeu_classement::lister_saisons))
                    .route("/classements/membres", web::get().to(jeu_classement::classement_membres))
                    .route("/classements/pays", web::get().to(jeu_classement::classement_pays))
                    .route("/pays/{pays_id}", web::get().to(jeu_classement::fiche_pays_jeu))
                    .route("/moi", web::get().to(jeu::mon_jeu))
                    .route("/moi/parties", web::get().to(jeu::mes_parties))
                    .route("/duels", web::get().to(jeu_duel::lister_duels))
                    .route("/duels", web::post().to(jeu_duel::proposer_duel))
                    .route("/duels/{id}", web::get().to(jeu_duel::obtenir_duel))
                    .route("/duels/{id}/accepter", web::post().to(jeu_duel::accepter_duel))
                    .route("/duels/{id}/refuser", web::post().to(jeu_duel::refuser_duel))
                    .route("/duels/{id}/annuler", web::post().to(jeu_duel::annuler_duel))
                    .route("/duels/{id}/jouer", web::post().to(jeu_duel::jouer_duel))
                    .route("/duels/{id}/convertir", web::post().to(jeu_duel::convertir_duel))
                    .route("/duels/{id}/direct", web::get().to(jeu_duel::etat_direct))
                    .route("/duels/{id}/direct/repondre", web::post().to(jeu_duel::repondre_direct)),
            )
            // Routes Engagement / gamification (lecture publique)
            .service(
                web::scope("/engagement")
                    .route("/mon-compte", web::get().to(engagement::mon_compte))
                    .route("/mon-journal", web::get().to(engagement::mon_journal))
                    .route("/mes-categories", web::get().to(engagement::mes_categories))
                    .route("/mes-badges", web::get().to(engagement::mes_badges))
                    .route("/actions-recompensees", web::get().to(engagement::actions_recompensees))
                    .route("/partages-externes", web::post().to(engagement::tracer_partage_externe))
                    // ── Cadeaux virtuels (feature 008) ──────────────────────
                    // `/cadeaux/envoyer` est déclarée AVANT `/cadeaux/{type_objet}/{objet_id}`
                    // pour que le littéral l'emporte sur le paramétré.
                    .route("/cadeaux", web::get().to(engagement_cadeau::catalogue))
                    .route("/cadeaux/envoyer", web::post().to(engagement_cadeau::envoyer_cadeau))
                    .route("/mes-cadeaux", web::get().to(engagement_cadeau::mes_cadeaux))
                    .route("/ma-cagnotte", web::get().to(engagement_cadeau::ma_cagnotte))
                    .route("/paiements/{reference}/confirmer", web::post().to(engagement_cadeau::confirmer_paiement))
                    .route("/cadeaux/{type_objet}/{objet_id}", web::get().to(engagement_cadeau::cadeaux_contenu))
                    .route("/badges/{utilisateur_id}", web::get().to(engagement::badges_utilisateur))
                    .route("/niveau/{utilisateur_id}", web::get().to(engagement::niveau_utilisateur)),
            )
            // Vidéos courtes d'Africalive (migration 76). `/moi` avant `/{id}`.
            .service(
                web::scope("/africalive/videos")
                    .route("", web::get().to(africalive_videos::lister_videos))
                    .route("", web::post().to(africalive_videos::deposer_video))
                    .route("/moi", web::get().to(africalive_videos::lister_mes_videos))
                    .route("/{id}", web::get().to(africalive_videos::obtenir_video))
                    .route("/{id}", web::delete().to(africalive_videos::supprimer_ma_video)),
            )
            // Formulaire de contact : ouvert aux visiteurs, limité par adresse IP.
            .route("/contact", web::post().to(contact::envoyer_message))
            // Partenaires et bailleurs, publicités du fil (migration 57).
            // Littéraux (`/miens`, `/fil`) déclarés AVANT les routes à `{id}`.
            .route("/partenaires", web::get().to(partenaires::lister_partenaires))
            .route("/partenariats", web::post().to(partenaires::demander_partenariat))
            .route("/partenariats/miens", web::get().to(partenaires::mes_partenariats))
            .route("/publicites", web::post().to(partenaires::deposer_publicite))
            .route("/publicites/fil", web::get().to(partenaires::publicites_du_fil))
            // Le fil composé par le serveur (fil v2, étape 1).
            .route("/fil", web::get().to(fil::fil))
            // Contenus illustrés à intercaler dans le fil (sites, plats, personnes, Découvertes).
            .route("/fil/contenus", web::get().to(fil_contenus::contenus_du_fil))
            .route("/guide", web::get().to(guide::guide))
            // Jeux joués dans la carte (fil v2, étape 6) : la question sans sa réponse.
            .route("/fil/jeux/langue", web::get().to(fil_jeux::question_langue))
            .route("/fil/jeux/langue/{epreuve_id}", web::post().to(fil_jeux::repondre_langue))
            .route("/fil/jeux/cuisine", web::get().to(fil_jeux::marche_cuisine))
            .route("/fil/jeux/cuisine/{slug}", web::post().to(fil_jeux::verifier_panier))
            // « Aujourd'hui pour vous » (fil v2, étape 7)
            .route("/fil/aujourdhui", web::get().to(aujourdhui::lire))
            .route("/moi/encarts/{encart}", web::put().to(aujourdhui::regler))
            .route("/moi/gardes/{type}/{id}", web::put().to(aujourdhui::garder))
            .route("/moi/gardes/{type}/{id}", web::delete().to(aujourdhui::ne_plus_garder))
            // Les douze animaux (fil v2, étape 2, migration 82).
            .route("/reactions", web::get().to(reactions::resumes))
            .route("/reactions/{type_objet}/{objet_id}", web::put().to(reactions::reagir))
            .route("/reactions/{type_objet}/{objet_id}", web::delete().to(reactions::retirer))
            .route("/animaux/propositions", web::post().to(reactions::proposer_animal))
            // Publication libre (fil v2, étape 3, migration 83). Littéraux AVANT `{id}`.
            .route("/fil/publications", web::post().to(publications::publier))
            .route("/fil/publications/{id}", web::get().to(publications::lire))
            .route("/fil/publications/{id}", web::delete().to(publications::retirer))
            .route("/fil/publications/{id}/signaler", web::post().to(publications::signaler))
            .route("/fil/medias/{id}/{nom}", web::get().to(publications::media))
            .route("/fil/suggestions", web::get().to(publications::suggestions))
            .route("/moi/cercles", web::get().to(publications::mes_cercles))
            .route("/moi/cercles", web::post().to(publications::creer_cercle))
            .route("/moi/cercles/{id}", web::put().to(publications::modifier_cercle))
            .route("/moi/cercles/{id}", web::delete().to(publications::supprimer_cercle))
            // Identification des membres (migration 69)
            .route("/identite", web::get().to(identite::mon_identification))
            .route("/identite", web::post().to(identite::deposer))
            .route("/identite", web::delete().to(identite::retirer))
            // Coffre-fort familial (migration 59). `/personnes` AVANT `/{id}`.
            .service(
                web::scope("/coffres")
                    .route("", web::get().to(coffre::mes_coffres))
                    .route("", web::post().to(coffre::creer))
                    .route("/personnes", web::get().to(coffre::personnes_rattachables))
                    .route("/personnes/{personne_id}/documents", web::get().to(coffre::documents_personne))
                    .route("/{id}", web::get().to(coffre::detail))
                    .route("/{id}", web::patch().to(coffre::modifier))
                    .route("/{id}", web::delete().to(coffre::supprimer))
                    .route("/{id}/documents", web::get().to(coffre::documents))
                    .route("/{id}/documents", web::post().to(coffre::deposer))
                    .route("/{id}/documents/{doc}", web::patch().to(coffre::modifier_document))
                    .route("/{id}/documents/{doc}", web::delete().to(coffre::supprimer_document))
                    .route("/{id}/documents/{doc}/fichier", web::get().to(coffre::fichier))
                    .route("/{id}/amis", web::get().to(coffre::amis_invitables))
                    .route("/{id}/membres", web::post().to(coffre::inviter))
                    .route("/{id}/membres/{uid}", web::patch().to(coffre::changer_role))
                    .route("/{id}/membres/{uid}", web::delete().to(coffre::retirer_membre))
                    .route("/{id}/journal", web::get().to(coffre::journal)),
            )
            .route("/publicites/{id}", web::delete().to(partenaires::retirer_publicite))
            .route("/publicites/{id}/clic", web::post().to(partenaires::noter_clic))
            // AfroZmarket (ZLECAf) : filières par pays, annuaire des acteurs.
            // `/acteurs/miens` est déclarée AVANT `/acteurs/{id}`.
            .service(
                web::scope("/zlecaf")
                    .route("/filieres", web::get().to(zlecaf::lister_filieres))
                    .route("/filieres/{slug}", web::get().to(zlecaf::obtenir_filiere))
                    .route("/carte", web::get().to(zlecaf::carte))
                    .route("/pays/{iso2}", web::get().to(zlecaf::obtenir_pays))
                    .route("/acteurs", web::get().to(zlecaf::lister_acteurs))
                    .route("/acteurs", web::post().to(zlecaf::inscrire_acteur))
                    .route("/acteurs/miens", web::get().to(zlecaf::mes_acteurs))
                    .route("/revendications/miennes", web::get().to(zlecaf::mes_revendications))
                    .route("/referent/pays", web::get().to(zlecaf_referent::mes_pays))
                    .route("/referent/acteurs", web::get().to(zlecaf_referent::lister_acteurs))
                    .route("/referent/acteurs", web::post().to(zlecaf_referent::creer_fiche_publique))
                    .route("/referent/acteurs/{id}/publier", web::post().to(zlecaf_referent::publier_acteur))
                    .route("/referent/acteurs/{id}/refuser", web::post().to(zlecaf_referent::refuser_acteur))
                    .route("/referent/acteurs/{id}/suspendre", web::post().to(zlecaf_referent::suspendre_acteur))
                    .route("/referent/revendications", web::get().to(zlecaf_referent::lister_revendications))
                    .route("/referent/revendications/{id}/accepter", web::post().to(zlecaf_referent::accepter_revendication))
                    .route("/referent/revendications/{id}/refuser", web::post().to(zlecaf_referent::refuser_revendication))
                    .route("/acteurs/{id}", web::get().to(zlecaf::obtenir_acteur))
                    .route("/acteurs/{id}", web::put().to(zlecaf::modifier_acteur))
                    .route("/acteurs/{id}", web::delete().to(zlecaf::retirer_acteur))
                    .route("/acteurs/{id}/revendiquer", web::post().to(zlecaf::revendiquer_acteur)),
            )
            // Routes des annonces (Marche Africain)
            .service(
                web::scope("/annonces")
                    .route("", web::get().to(annonces::lister_annonces))
                    // Publication membre (auth via JWT dans le handler)
                    .route("", web::post().to(annonces::creer_annonce_membre))
                    // Routes statiques AVANT la route dynamique /{id} (D8)
                    .route("/categories", web::get().to(annonces::lister_categories_annonce))
                    .route("/secteurs", web::get().to(annonces::lister_secteurs_annonce))
                    .route("/mes-annonces", web::get().to(annonces::mes_annonces))
                    .route("/favoris", web::get().to(annonces::mes_favoris))
                    .route("/{id}", web::get().to(annonces::obtenir_annonce))
                    .route("/{id}", web::put().to(annonces::modifier_annonce_membre))
                    .route("/{id}", web::delete().to(annonces::supprimer_annonce_membre))
                    .route("/{id}/conclure", web::patch().to(annonces::conclure_annonce))
                    .route("/{id}/contacter", web::post().to(annonces::contacter_auteur))
                    .route("/{id}/favori", web::post().to(annonces::ajouter_favori))
                    .route("/{id}/favori", web::delete().to(annonces::retirer_favori))
                    .route("/{id}/medias", web::post().to(annonces::ajouter_medias_membre))
                    .route("/{id}/medias/{media_id}", web::delete().to(annonces::supprimer_media_membre)),
            )
            // Routes des evenements
            .service(
                web::scope("/evenements")
                    .route("", web::get().to(evenements::lister_evenements))
                    .route("", web::post().to(evenements::creer_evenement))
                    // Gestion par l'organisateur (membre), declare avant /{id}
                    .route("/mes-evenements", web::get().to(evenements::lister_mes_evenements))
                    // Avant « /{id} » : un segment littéral serait lu comme un identifiant.
                    .route("/rappels/desabonnement", web::post().to(evenements::desabonner_rappel))
                    .route("/{id}", web::get().to(evenements::obtenir_evenement))
                    .route("/{id}", web::put().to(evenements::modifier_mon_evenement))
                    .route("/{id}", web::delete().to(evenements::supprimer_mon_evenement))
                    .route("/{id}/couverture", web::post().to(evenements::changer_couverture_mon_evenement))
                    .route("/{id}/inscrits", web::get().to(evenements::lister_inscrits_mon_evenement))
                    .route("/{id}/inscription", web::post().to(evenements::inscrire_evenement))
                    .route("/{id}/suivi", web::put().to(evenements::definir_suivi))
                    .route("/{id}/rappel", web::post().to(evenements::poser_rappel))
                    .route("/{id}/rappel", web::delete().to(evenements::retirer_rappel))
                    // Direct en streaming (feature 001-evenements-streaming)
                    .route("/{id}/direct", web::get().to(evenement_streaming::etat_direct))
                    .route("/{id}/direct/rejoindre", web::post().to(evenement_streaming::rejoindre))
                    .route("/{id}/direct/quitter", web::post().to(evenement_streaming::quitter))
                    .route("/{id}/direct/cloturer", web::post().to(evenement_streaming::cloturer))
                    .route("/{id}/direct/lever-main", web::post().to(evenement_streaming::lever_main))
                    .route("/{id}/direct/participants/{utilisateur_id}/promouvoir", web::post().to(evenement_streaming::promouvoir))
                    .route("/{id}/direct/participants/{utilisateur_id}/retrograder", web::post().to(evenement_streaming::retrograder))
                    .route("/{id}/direct/participants/{utilisateur_id}/retirer", web::post().to(evenement_streaming::retirer)),
            )
            // Routes des projets (financer un projet)
            .service(
                web::scope("/projets")
                    .route("", web::get().to(projets::lister_projets))
                    .route("", web::post().to(projets::creer_projet))
                    .route("/statistiques", web::get().to(projets::obtenir_statistiques))
                    .route("/{id}", web::get().to(projets::obtenir_projet)),
            )
            // Routes des experts
            .service(
                web::scope("/experts")
                    .route("", web::get().to(experts::lister_experts))
                    .route("/cv", web::post().to(experts::uploader_cv))
                    .route("/candidature", web::post().to(experts::creer_candidature))
                    .route("/moi", web::get().to(experts::ma_candidature))
                    .route("/specialites", web::get().to(experts::lister_specialites_experts))
                    .route("/{id}", web::get().to(experts::obtenir_expert))
                    .route("/{id}/note", web::post().to(experts::noter_expert)),
            )
            // Africanité : publications éphémères du fil (spec 012, P1)
            .service(
                web::scope("/africanites")
                    .route("", web::get().to(africanite::lister_africanites))
                    // Deux routes de création et non une : le texte voyage en
                    // JSON, l'image et la vidéo en multipart. Les mêler dans un
                    // seul handler obligerait à deviner le type de corps.
                    .route("/texte", web::post().to(africanite::creer_africanite_texte))
                    .route("/media", web::post().to(africanite::creer_africanite_media))
                    // Fil v2, étape 4 (migration 84) : défi, duels, fichiers signés.
                    .route("/defi", web::get().to(africanite::defi))
                    .route("/medias/{id}/{nom}", web::get().to(africanite::media))
                    .route("/duels", web::get().to(africanite::lister_duels))
                    .route("/duels", web::post().to(africanite::lancer_duel))
                    .route("/duels/{id}", web::put().to(africanite::decider_duel))
                    .route("/duels/{id}/vote", web::post().to(africanite::voter_duel))
                    // Après les chemins littéraux : « /texte » serait sinon
                    // capté par « /{id}/vue » et parserait « texte » en UUID.
                    .route("/{id}/vue", web::post().to(africanite::marquer_vue))
                    .route("/{id}/reponse", web::post().to(africanite::repondre))
                    .route("/{id}", web::delete().to(africanite::retirer)),
            )
            // Routes annuaire des membres (profils publics)
            .service(
                web::scope("/utilisateurs")
                    .route("", web::get().to(membres::lister_membres))
                    // Mur communautaire des profils partagés (avant /{id})
                    .route("/partages", web::get().to(profil_social::lister_partages_profils))
                    .route("/niveaux", web::get().to(identite::niveaux))
                    .route("/{id}", web::get().to(membres::obtenir_membre))
                    .route("/{id}/apercu", web::get().to(membres::apercu_membre))
                    .route("/{id}/partages", web::post().to(profil_social::partager_profil))
                    .route("/{id}/signalement", web::post().to(profil_social::signaler_profil)),
            )
            // Routes des amitiés & relations sociales (US1 + US2 + US4)
            .service(
                web::scope("/amities")
                    // Demandes
                    .route("/demandes", web::post().to(amitie::creer_demande))
                    .route("/demandes/recues", web::get().to(amitie::lister_demandes_recues))
                    .route("/demandes/envoyees", web::get().to(amitie::lister_demandes_envoyees))
                    .route("/demandes/{id}/accepter", web::post().to(amitie::accepter_demande))
                    .route("/demandes/{id}/refuser", web::post().to(amitie::refuser_demande))
                    // Annulation d'une demande émise (US4, FR-010)
                    .route("/demandes/{id}", web::delete().to(amitie::annuler_demande))
                    // États de relation
                    .route("/etat/{utilisateur_id}", web::get().to(amitie::etat_relation))
                    .route("/etats", web::post().to(amitie::etats_relation_lot))
                    // Notifications relationnelles
                    .route("/notifications", web::get().to(amitie::lister_notifications))
                    .route("/notifications/tout-lu", web::patch().to(amitie::marquer_tout_lu))
                    .route("/notifications/{id}/lu", web::patch().to(amitie::marquer_notification_lue))
                    // Liste des amis & retrait (US4, FR-011/FR-012)
                    .route("", web::get().to(amitie::lister_amis))
                    .route("/{utilisateur_id}", web::delete().to(amitie::retirer_ami)),
            )
            // Routes de blocage (US4, FR-013)
            .service(
                web::scope("/blocages")
                    .route("", web::get().to(amitie::lister_blocages))
                    .route("", web::post().to(amitie::bloquer))
                    .route("/{utilisateur_id}", web::delete().to(amitie::debloquer)),
            )
            // Routes de la messagerie privée temps réel (US3)
            .service(
                web::scope("/messagerie")
                    .route("/flux", web::get().to(messagerie::flux))
                    .route("/non-lus", web::get().to(messagerie::compteur_non_lus))
                    .route("/conversations", web::get().to(messagerie::lister_conversations))
                    .route("/amis", web::get().to(messagerie::amis_presence))
                    .route("/recherche", web::get().to(messagerie::rechercher_messages))
                    .route("/conversations/{ami_id}/messages", web::get().to(messagerie::lister_messages))
                    .route("/conversations/{ami_id}/messages", web::post().to(messagerie::envoyer_message))
                    // Photo ou message vocal (migration 93)
                    .route("/conversations/{ami_id}/medias", web::post().to(messagerie::envoyer_media))
                    .route("/conversations/{ami_id}/ecrit", web::post().to(messagerie::signaler_ecriture))
                    .route("/medias/{id}/{nom}", web::get().to(messagerie::media))
                    .route("/conversations/{ami_id}/lu", web::post().to(messagerie::marquer_conversation_lue))
                    .route("/messages/{id}", web::delete().to(messagerie::supprimer_message))
                    // Réagir à un message (fil v2, étape 8)
                    .route("/messages/{id}/reaction", web::put().to(messagerie::reagir_message))
                    .route("/messages/{id}/traduction", web::post().to(messagerie::traduire_message))
                    .route("/traduction", web::get().to(messagerie::etat_traduction)),
            )
            // Routes des rendez-vous en visioconférence (feature 001-rendez-vous-visio)
            .service(
                web::scope("/rendez-vous")
                    .route("", web::post().to(rendez_vous::proposer))
                    .route("", web::get().to(rendez_vous::lister))
                    .route("/{id}", web::get().to(rendez_vous::detail))
                    .route("/{id}/salle", web::get().to(rendez_vous::salle))
                    .route("/{id}/accepter", web::post().to(rendez_vous::accepter))
                    .route("/{id}/refuser", web::post().to(rendez_vous::refuser))
                    .route("/{id}/contre-proposer", web::post().to(rendez_vous::contre_proposer))
                    .route("/{id}/annuler", web::post().to(rendez_vous::annuler)),
            )
            // Routes des appels directs en visioconférence (sans rendez-vous)
            .service(
                web::scope("/appels")
                    .route("", web::post().to(appels::appeler))
                    .route("/{id}/salle", web::get().to(appels::salle))
                    .route("/{id}/refuser", web::post().to(appels::refuser))
                    .route("/{id}/annuler", web::post().to(appels::annuler)),
            )
            // Routes des formations (MOOC/CLOM)
            .service(
                web::scope("/moocs")
                    .route("", web::get().to(moocs::lister_moocs))
                    .route("/{id}", web::get().to(moocs::obtenir_mooc))
                    .route("/{id}/contenu", web::get().to(moocs::obtenir_contenu_mooc))
                    .route("/{id}/inscription", web::post().to(moocs::inscrire_mooc))
                    .route(
                        "/{id}/lecons/{lecon_id}/completion",
                        web::post().to(moocs::marquer_lecon_terminee),
                    )
                    .route(
                        "/{id}/lecons/{lecon_id}/completion",
                        web::delete().to(moocs::annuler_lecon_terminee),
                    ),
            )
            // Routes des programmes sabbatiques
            .service(
                web::scope("/sabbatiques")
                    .route("", web::get().to(sabbatiques::lister_programmes))
                    .route("", web::post().to(sabbatiques::creer_programme))
                    .route(
                        "/mes-programmes",
                        web::get().to(sabbatiques::lister_mes_programmes),
                    )
                    .route("/{id}", web::get().to(sabbatiques::obtenir_programme))
                    .route(
                        "/{id}/candidatures",
                        web::get().to(sabbatiques::lister_candidatures),
                    )
                    .route(
                        "/{id}/candidatures",
                        web::post().to(sabbatiques::candidater),
                    )
                    .route(
                        "/{id}/candidatures/{candidature_id}/retenir",
                        web::post().to(sabbatiques::selectionner_candidat),
                    ),
            )
            // Routes des facultes INUDA
            .service(
                web::scope("/facultes")
                    .route("", web::get().to(facultes::lister_facultes))
                    .route("/{id}", web::get().to(facultes::obtenir_faculte)),
            )
            // Statistiques agregees Mindshiftlab (bande d'accueil /universite)
            .service(
                web::scope("/universite")
                    .route("/stats", web::get().to(facultes::stats_universite)),
            )
            // Routes des stations radio
            .service(
                web::scope("/stations-radio")
                    .route("", web::get().to(stations_radio::lister_stations))
                    .route("", web::post().to(stations_radio::creer_station))
                    // Sections des pages Radio (US2). Déclarées AVANT « /{id} »,
                    // qui capterait sinon ces chemins littéraux.
                    .route("/sections", web::get().to(stations_radio::lister_sections_stations))
                    .route("/slug/{slug}", web::get().to(stations_radio::obtenir_station_par_slug))
                    .route("/pays", web::get().to(stations_radio::lister_pays_stations))
                    .route("/genres", web::get().to(stations_radio::lister_genres_stations))
                    // Référentiels de filtre issus de 09r (US3, US4).
                    .route("/thematiques", web::get().to(stations_radio::lister_thematiques_radio))
                    .route("/territoires", web::get().to(stations_radio::lister_territoires_radio))
                    // Programmes et épisodes (009). Segments fixes AVANT « /{id} ».
                    .route("/emissions/slug/{slug}", web::get().to(stations_radio::obtenir_emission_radio_slug))
                    .route("/emissions/{id}/episodes", web::get().to(stations_radio::lister_episodes_radio))
                    .route("/episodes/slug/{slug}", web::get().to(stations_radio::obtenir_episode_radio_slug))
                    .route("/{id}", web::get().to(stations_radio::obtenir_station)),
            )
            // Émissions radio : exposition publique (US2, FR-020)
            .service(
                web::scope("/programmes-radio")
                    // L'ancienne liste `programme_radio` n'a plus de table : le
                    // catalogue se parcourt désormais par station puis par
                    // programme. Seule l'adresse de DÉTAIL est conservée, les
                    // slugs ayant survécu à 09q, elle résout sur l'épisode.
                    .route("/slug/{slug}", web::get().to(stations_radio::obtenir_episode_radio_slug)),
            )
            // Afrofactcheck (migration 97) : jeux, votes, sujets, duels. Le verdict ne sort
            // qu'après la réponse ; chaque handler pose sa garde.
            .service(
                web::scope("/factcheck")
                    .route("/accueil", web::get().to(factcheck::accueil))
                    .route("/reperes", web::get().to(factcheck::reperes))
                    .route("/sujets", web::get().to(factcheck::lister_sujets))
                    .route("/sujets", web::post().to(factcheck::lancer_sujet))
                    .route("/sujets/{id}", web::get().to(factcheck::lire_sujet))
                    .route("/sujets/{id}", web::put().to(factcheck::corriger_sujet))
                    .route("/sujets/{id}/reponse", web::get().to(factcheck::lire_reponse))
                    .route("/sujets/{id}/arguments", web::get().to(factcheck::lister_arguments))
                    .route("/sujets/{id}/arguments", web::post().to(factcheck::ajouter_argument))
                    .route("/sujets/{id}/vote", web::put().to(factcheck::voter))
                    .route("/sujets/{id}/relecture", web::post().to(factcheck::demander_relecture))
                    .route("/vote", web::get().to(factcheck::prochain_vote))
                    .route("/proche", web::get().to(factcheck::sujet_proche))
                    .route("/parties", web::post().to(factcheck::creer_partie))
                    .route("/parties/{id}/reponses", web::post().to(factcheck::repondre_partie))
                    .route("/parties/{id}/garder", web::post().to(factcheck::garder_partie))
                    .route("/moi", web::get().to(factcheck::moi))
                    .route("/amis", web::get().to(factcheck::amis))
                    .route("/duels", web::get().to(factcheck::lister_duels))
                    .route("/duels", web::post().to(factcheck::creer_duel))
                    .route("/duels/{id}", web::get().to(factcheck::obtenir_duel))
                    .route("/duels/{id}/accepter", web::post().to(factcheck::accepter_duel))
                    .route("/duels/{id}/decliner", web::post().to(factcheck::decliner_duel))
                    .route("/duels/{id}/annuler", web::post().to(factcheck::annuler_duel))
                    .route("/duels/{id}/reponses", web::post().to(factcheck::repondre_duel))
                    .route("/invitations/{jeton}", web::get().to(factcheck::lire_invitation))
                    .route("/invitations/{jeton}/accepter", web::post().to(factcheck::accepter_invitation)),
            )
            // Afrodiapertise : experts, congés sabbatiques et offres d'emploi
            // (migration 95). Membres et vérification dans le même scope :
            // chaque handler pose sa garde. Les routes littérales (`/moi`,
            // `/propositions/…`, `/besoins/{id}/retenir`) passent AVANT
            // `/{dossier}/{id}/…`, qui les capterait.
            .service(
                web::scope("/humantech")
                    .route("/demandes", web::get().to(humantech::lister_demandes))
                    .route("/demandes", web::post().to(humantech::publier_demande))
                    .route("/demandes/{id}/reponses", web::post().to(humantech::repondre))
                    .route("/demandes/{id}/signalements", web::post().to(humantech::signaler))
                    .route("/rencontres", web::post().to(humantech::demander_rencontre))
                    .route("/rencontres/moi", web::get().to(humantech::mes_rencontres))
                    .route("/rencontres/{id}/accepter", web::post().to(humantech::accepter_rencontre))
                    .route("/rencontres/{id}/decliner", web::post().to(humantech::decliner_rencontre))
                    .route("/rencontres/{id}/annuler", web::post().to(humantech::annuler_rencontre))
                    .route("/recits", web::get().to(humantech::lister_recits))
                    .route("/recits", web::post().to(humantech::envoyer_recit))
                    .route("/recits/moi", web::get().to(humantech::mes_recits))
                    .route("/recits/{id}", web::delete().to(humantech::retirer_recit))
                    .route("/recits/{id}/fichier", web::get().to(humantech::fichier_recit)),
            )
            .service(
                web::scope("/afrodiapertise")
                    .route("", web::get().to(afrodiapertise::lire_public))
                    .route("/moi", web::get().to(afrodiapertise::lire_moi))
                    .route("/experts", web::post().to(afrodiapertise::enregistrer_expert))
                    .route("/besoins", web::post().to(afrodiapertise::publier_besoin))
                    .route("/besoins/{id}/retenir", web::post().to(afrodiapertise::retenir))
                    .route("/propositions", web::post().to(afrodiapertise::proposer))
                    .route("/propositions/{id}", web::delete().to(afrodiapertise::retirer_proposition))
                    .route("/propositions/{id}/bilan", web::post().to(afrodiapertise::ecrire_bilan))
                    .route("/gardes/{id}", web::put().to(afrodiapertise::garder))
                    .route("/signalements", web::post().to(afrodiapertise::signaler))
                    .route("/signalements", web::get().to(afrodiapertise::lister_signalements))
                    .route("/signalements/{id}", web::put().to(afrodiapertise::traiter_signalement))
                    .route("/{dossier}/{id}/reaction", web::put().to(afrodiapertise::reagir))
                    .route("/{dossier}/{id}/statut", web::put().to(afrodiapertise::decider))
                    .route("/{dossier}/{id}/commentaires", web::post().to(afrodiapertise::commenter))
                    .route("/{dossier}/{id}/commentaires/{cid}", web::delete().to(afrodiapertise::retirer_commentaire)),
            )
            // Afripulse, la nouvelle page (migration 77). Membres et relecture
            // dans le même scope : chaque handler pose sa garde. L'ordre compte :
            // `/moi/voyages/{id}` AVANT `/moi/{genre}/{valeur}`, qui la capterait.
            .service(
                web::scope("/afripulse")
                    .route("", web::get().to(afripulse::lire_public))
                    .route("/fiches", web::get().to(afripulse::lire_fiches))
                    .route("/moi", web::get().to(afripulse::lire_moi))
                    .route("/moi/voyages", web::post().to(afripulse::garder_voyage))
                    .route("/moi/voyages/{id}", web::delete().to(afripulse::oublier_voyage))
                    .route("/moi/{genre}/{valeur}", web::put().to(afripulse::marquer))
                    .route("/moi/{genre}/{valeur}", web::delete().to(afripulse::demarquer))
                    .route("/reactions/{pays}/{rubrique}/{id}", web::put().to(afripulse::reagir))
                    .route("/retours", web::post().to(afripulse::laisser_retour))
                    .route("/retours/{id}", web::delete().to(afripulse::retirer_retour))
                    .route("/contributions", web::post().to(afripulse::proposer_contribution))
                    .route("/contributions/{id}/statut", web::put().to(afripulse::decider_contribution))
                    .route("/avis", web::post().to(afripulse::donner_avis))
                    .route("/avis/{id}/statut", web::put().to(afripulse::decider_avis))
                    .route("/promotions", web::post().to(afripulse::demander_promotion))
                    .route("/promotions/{id}/statut", web::put().to(afripulse::regler_promotion))
                    .route("/tarifs", web::put().to(afripulse::regler_tarifs)),
            )
            // Routes des fiches pays (Opportunites en Afrique)
            .service(
                web::scope("/fiches-pays")
                    .route("", web::get().to(fiches_pays::lister_fiches))
                    // US3 : creation d'une nouvelle fiche pays (soumission)
                    .route("", web::post().to(afripulse_public::creer_fiche_pays))
                    .route("/regions", web::get().to(fiches_pays::lister_regions))
                    // Mur communautaire : fiches partagées (public, paginé)
                    .route("/partages", web::get().to(fiche_pays_social::lister_partages))
                    // T071 : mes contributions (utilisateur connecte)
                    .route("/moi/contributions", web::get().to(afripulse_public::lister_mes_contributions))
                    // Upload d'image isolée pour une contribution (site, personnalité)
                    .route("/contributions/upload-image", web::post().to(contributions_fiche::uploader_image_contribution))
                    // Signalement d'une contribution individuelle (suspension au seuil)
                    .route("/contributions/{type_objet}/{objet_id}/signalement", web::post().to(contribution_signalement::signaler_contribution))
                    // La modération des contributions (valider/rejeter) se fait via
                    // /api/admin/profils-pays/contributions/{id}/etat (admin::profils_pays::moderer_contribution).
                    // Routes parametrees
                    .route("/{id}", web::get().to(fiches_pays::obtenir_fiche))
                    .route("/{id}/contributions", web::get().to(contributions_fiche::lister_contributions))
                    .route("/{id}/contributions", web::post().to(contributions_fiche::soumettre_contribution))
                    .route("/{id}/contributions/multipart", web::post().to(contributions_fiche::soumettre_contribution_multipart))
                    .route("/{id}/contributeurs", web::get().to(contributions_fiche::lister_contributeurs))
                    // Réactions, signalement (blocage au seuil) et partage communautaire
                    .route("/{id}/reaction", web::post().to(fiche_pays_social::reagir_fiche))
                    .route("/{id}/signalement", web::post().to(fiche_pays_social::signaler_fiche))
                    .route("/{id}/partages", web::post().to(fiche_pays_social::partager_fiche))
                    // Sous-objets afripulse : réactions like/dislike & partage communautaire.
                    // Route littérale (mur) AVANT les routes paramétrées.
                    .route("/elements/partages", web::get().to(element_social::lister_partages_elements))
                    .route("/elements/{type_objet}/{objet_id}/reaction", web::post().to(element_social::reagir_element))
                    .route("/elements/{type_objet}/{objet_id}/partages", web::post().to(element_social::partager_element))
                    // Sections Afripulse enrichies (US1)
                    .route("/{id}/sites-touristiques", web::get().to(afripulse_public::lister_sites_touristiques))
                    .route("/{id}/sites-touristiques/{site_id}", web::get().to(afripulse_public::obtenir_site_touristique))
                    .route("/{id}/secteurs-opportunites", web::get().to(afripulse_public::lister_secteurs_opportunites))
                    .route("/{id}/secteurs-opportunites/{secteur_id}", web::get().to(afripulse_public::obtenir_secteur_opportunite))
                    .route("/{id}/recettes-culinaires", web::get().to(afripulse_public::lister_recettes_culinaires))
                    .route("/{id}/recettes-culinaires/{recette_id}", web::get().to(afripulse_public::obtenir_recette_culinaire))
                    .route("/{id}/personnalites", web::get().to(afripulse_public::lister_personnalites))
                    .route("/{id}/personnalites/{personnalite_id}", web::get().to(afripulse_public::obtenir_personnalite))
                    .route("/{id}/savoirs-pratiques", web::get().to(afripulse_public::lister_savoirs_pratiques))
                    // US4 : galerie photos + recommandations
                    .route("/{id}/recommandations", web::get().to(afripulse_public::lister_recommandations))
                    .route("/{id}/galerie-photos", web::get().to(afripulse_public::lister_galerie_photos)),
            )
            // Avis de visiteurs sur un site touristique (US5 - ecriture directe)
            .service(
                web::scope("/sites-touristiques")
                    .route("/{site_id}/avis", web::get().to(afripulse_public::lister_avis_site))
                    .route("/{site_id}/avis", web::post().to(afripulse_public::soumettre_avis_site)),
            )
            // Routes des africantives (initiatives africaines)
            .service(
                web::scope("/africantives")
                    .route("", web::get().to(africantives::lister_africantives))
                    .route("", web::post().to(africantives::creer_africantive))
                    .route("/domaines", web::get().to(africantives::lister_domaines))
                    .route("/pays", web::get().to(africantives::lister_pays))
                    .route("/{id}", web::get().to(africantives::obtenir_africantive)),
            )
            // Routes Afrolang (visioconference WebRTC)
            .service(
                web::scope("/afrolang")
                    // La nouvelle page (maquette du 18/12/2026, migrations 78 et 79) : son
                    // propre sous-scope, déclaré en tête. Étape 1 : lire ; étape 2 :
                    // rencontres et places. Toute autre adresse répond « ouvre bientôt »
                    // (dernière route du sous-scope).
                    .service(
                        web::scope("/espace")
                            .route("", web::get().to(afrolang_espace::lire_public))
                            .route("/moi", web::get().to(afrolang_espace::lire_moi))
                            .route("/noms/{nom}", web::get().to(afrolang_espace::resoudre_nom))
                            .route("/moi/{liste}/{code}", web::put().to(afrolang_espace::marquer))
                            .route("/moi/{liste}/{code}", web::delete().to(afrolang_espace::demarquer))
                            .route("/salles", web::post().to(afrolang_espace::creer_rencontre))
                            .route("/salles/{id}", web::delete().to(afrolang_espace::annuler_rencontre))
                            .route("/rencontres/code", web::post().to(afrolang_espace::rejoindre_par_code))
                            .route("/rencontres/{id}", web::get().to(afrolang_espace::lire_rencontre))
                            .route("/rencontres/{id}/entrer", web::post().to(afrolang_espace::entrer_rencontre))
                            .route("/langues/{code}/salle", web::post().to(afrolang_espace::ouvrir_salle_langue))
                            .route("/{reste:.*}", web::route().to(afrolang_espace::pas_encore)),
                    )
                    // Tour de parole en salle (étape 2, migration 79)
                    .route("/sessions/{id}/parole", web::get().to(afrolang_parole::lire))
                    .route("/sessions/{id}/parole/demande", web::post().to(afrolang_parole::demander))
                    .route("/sessions/{id}/parole/demande", web::delete().to(afrolang_parole::retirer_demande))
                    .route("/sessions/{id}/parole/donner", web::post().to(afrolang_parole::donner))
                    .route("/sessions/{id}/parole/refuser", web::post().to(afrolang_parole::refuser))
                    .route("/sessions/{id}/parole/rendre", web::post().to(afrolang_parole::rendre))
                    .route("/sessions/{id}/reaction", web::post().to(afrolang_parole::reagir))
                    .route("/sessions/{id}/etat-salle", web::put().to(afrolang_parole::etat_salle))
                    // Annuaire des groupes ethniques (utilisé côté admin uniquement)
                    .route("/groupes-ethniques", web::get().to(afrolang::lister_groupes_ethniques))
                    // Salles publiques (création restreinte aux admins)
                    .route("/salles", web::get().to(afrolang::lister_salles))
                    .route("/salles", web::post().to(afrolang::creer_salle))
                    .route("/salles/{id}", web::get().to(afrolang::obtenir_salle))
                    .route("/salles/{id}", web::put().to(afrolang::modifier_salle))
                    .route("/salles/{id}", web::delete().to(afrolang::supprimer_salle))
                    // Salles privées (refonte : code secret)
                    .route("/salles/{salle_id}/salles-privees", web::get().to(afrolang::lister_salles_privees_par_salle_publique))
                    .route("/salles-privees", web::post().to(afrolang::creer_salle_privee_publique))
                    .route("/salles-privees/{id}/verifier-code", web::post().to(afrolang::verifier_code_acces_salle_privee))
                    .route("/salles-privees/{id}/sessions/demarrer-ou-rejoindre", web::post().to(afrolang::demarrer_ou_rejoindre_session_salle_privee))
                    .route("/salles-privees/{id}/code-acces", web::patch().to(afrolang::modifier_code_acces_salle_privee))
                    .route("/salles-privees/{id}/archiver", web::post().to(afrolang::archiver_salle_privee_par_auteur))
                    .route("/salles-privees/{id}/max-participants", web::patch().to(afrolang::modifier_max_participants_salle_privee))
                    .route("/salles-privees/{id}", web::get().to(afrolang::obtenir_salle_privee))
                    .route("/salles-privees/{id}", web::put().to(afrolang::modifier_salle_privee))
                    .route("/salles-privees/{id}", web::delete().to(afrolang::supprimer_salle_privee))
                    // Ressources contribuées communauté (feature 001-ressources-fermeture-session, US1)
                    .route("/salles/{salle_id}/ressources-contribuees", web::get().to(afrolang_ressources::lister_ressources_contribuees))
                    .route("/salles/{salle_id}/ressources-contribuees", web::post().to(afrolang_ressources::ajouter_ressource_contribuee))
                    .route("/ressources-contribuees/{id}", web::delete().to(afrolang_ressources::supprimer_ressource_contribuee))
                    // Workflow accompagnateur
                    .route("/accompagnateur/recommandations-recues", web::get().to(afrolang_ressources::lister_recommandations_recues))
                    .route("/ressources-contribuees/{id}/accepter", web::post().to(afrolang_ressources::accepter_recommandation))
                    .route("/ressources-contribuees/{id}/refuser", web::post().to(afrolang_ressources::refuser_recommandation))
                    .route("/ressources-contribuees/{id}/retirer-consentement", web::post().to(afrolang_ressources::retirer_consentement))
                    // Ressources de salle publique (feature 005, US6)
                    .route("/salles/{salle_id}/ressources", web::get().to(afrolang::lister_ressources))
                    .route("/salles/{salle_id}/ressources/fichier", web::post().to(afrolang::uploader_ressource_fichier))
                    .route("/salles/{salle_id}/ressources/lien", web::post().to(afrolang::soumettre_lien_externe))
                    .route("/ressources/{id}", web::delete().to(afrolang::supprimer_ressource))
                    // Messagerie de session (feature 005, US6)
                    .route("/sessions/{id}/messages", web::get().to(afrolang::lister_messages_session))
                    .route("/sessions/{id}/messages", web::post().to(afrolang::envoyer_message_session))
                    // Lexique collaboratif (migration 70)
                    .route("/lexique", web::get().to(afrolang_lexique::lister_lexique))
                    .route("/lexique", web::post().to(afrolang_lexique::proposer_mots))
                    .route("/lexique/langues", web::get().to(afrolang_lexique::lister_langues_lexique))
                    .route("/lexique/moi", web::get().to(afrolang_lexique::lister_mes_mots))
                    .route("/lexique/mots/{id}", web::delete().to(afrolang_lexique::retirer_mon_mot))
                    // Propositions communautaires (feature 001-admin-salles-publiques, US1)
                    .route("/propositions", web::post().to(afrolang::soumettre_proposition))
                    .route("/propositions/moi", web::get().to(afrolang::lister_mes_propositions))
                    .route("/propositions/{id}/retirer", web::patch().to(afrolang::retirer_ma_proposition))
                    .route("/pays-disponibles", web::get().to(afrolang::lister_pays_disponibles))
                    .route("/territoires", web::get().to(afrolang::lister_territoires))
                    // Sessions - salles publiques (feature 005 Option A)
                    .route("/salles/{salle_id}/sessions", web::get().to(afrolang::lister_sessions_salle_publique))
                    .route("/salles/{salle_id}/sessions", web::post().to(afrolang::creer_session_salle_publique))
                    // US1 refonte : démarrer/rejoindre en 1 appel pour streaming direct
                    .route("/salles/{salle_id}/sessions/demarrer-ou-rejoindre", web::post().to(afrolang::demarrer_ou_rejoindre_session_salle_publique))
                    // Sessions - salles privées
                    .route("/salles-privees/{sp_id}/sessions", web::get().to(afrolang::lister_sessions))
                    .route("/salles-privees/{sp_id}/sessions", web::post().to(afrolang::creer_session))
                    .route("/sessions/{id}", web::get().to(afrolang::obtenir_session))
                    .route("/sessions/{id}/demarrer", web::put().to(afrolang::demarrer_session))
                    .route("/sessions/{id}/terminer", web::put().to(afrolang::terminer_session))
                    .route("/sessions/{id}/rejoindre", web::post().to(afrolang::rejoindre_session))
                    .route("/sessions/{id}/quitter", web::post().to(afrolang::quitter_session))
                    .route("/sessions/{id}/fermer-pour-abus", web::post().to(afrolang::fermer_session_pour_abus))
                    // Signalement communautaire de la salle hôte (suspension au seuil)
                    .route("/sessions/{id}/signalement", web::post().to(session_signalement::signaler_session))
                    // Transfert de modération (feature 005, US3)
                    .route("/sessions/{id}/moderation/transferer", web::put().to(afrolang::transferer_moderation_session))
                    // Modération en séance : co-modérateurs & coupure des micros
                    .route("/sessions/{id}/moderation/moderateurs/{utilisateur_id}", web::delete().to(afrolang::retirer_moderateur_session))
                    .route("/sessions/{id}/moderation/couper-micro", web::post().to(afrolang::couper_micro_participant))
                    .route("/sessions/{id}/moderation/couper-micros", web::post().to(afrolang::couper_tous_les_micros))
                    // Passation de modération multi-modérateurs (refonte 2026-06)
                    .route("/sessions/{id}/passation/accepter", web::post().to(afrolang::accepter_passation))
                    .route("/sessions/{id}/passation/finaliser", web::post().to(afrolang::finaliser_passation))
                    // Phase 3 : Token LiveKit
                    .route("/sessions/{id}/token", web::post().to(afrolang::generer_token_session))
                    // Phase 4 : Tableau blanc
                    .route("/sessions/{id}/tableau-blanc", web::get().to(afrolang::obtenir_tableau_blanc))
                    .route("/sessions/{id}/tableau-blanc", web::put().to(afrolang::sauvegarder_tableau_blanc))
                    .route("/sessions/{id}/tableau-blanc", web::delete().to(afrolang::effacer_tableau_blanc))
                    // Feature 001-session-moderation : permissions tableau blanc
                    .route(
                        "/sessions/{id}/permissions-tableau-blanc",
                        web::get().to(afrolang::lister_permissions_tableau_blanc),
                    )
                    .route(
                        "/sessions/{id}/permissions-tableau-blanc",
                        web::post().to(afrolang::accorder_permission_tableau_blanc),
                    )
                    .route(
                        "/sessions/{id}/permissions-tableau-blanc/{user_id}",
                        web::delete().to(afrolang::retirer_permission_tableau_blanc),
                    )
                    // Feature 001-session-moderation : spotlight (mise en évidence)
                    .route(
                        "/sessions/{id}/spotlight",
                        web::post().to(afrolang::mettre_en_evidence),
                    )
                    .route(
                        "/sessions/{id}/spotlight",
                        web::delete().to(afrolang::retirer_mise_en_evidence),
                    )
                    // Utilitaires
                    .route("/stats", web::get().to(afrolang::obtenir_stats))
                    .route("/langues", web::get().to(afrolang::lister_langues)),
            )
            // Routes Notifications
            .service(
                web::scope("/notifications")
                    .route("/compteur", web::get().to(notification::compteur_notifications))
                    // La cloche (fil v2, étape 10) : les trois magasins réunis.
                    .route("/cloche", web::get().to(cloche::lister))
                    .route("/cloche/compteur", web::get().to(cloche::compteur))
                    .route("/cloche/tout-lire", web::post().to(cloche::tout_lire))
                    .route("/cloche/{source}/{id}/lire", web::post().to(cloche::lire))
                    .route("/cloche/{source}/{id}/plus-tard", web::post().to(cloche::plus_tard))
                    .route("/reglages", web::get().to(cloche::reglages))
                    .route("/reglages", web::put().to(cloche::modifier_reglages))
                    .route("", web::get().to(notification::lister_notifications))
                    .route("/{id}/lire", web::post().to(notification::marquer_lue))
                    .route("/tout-lire", web::post().to(notification::tout_marquer_lu)),
            )
            // Routes Arbre généalogique
            .service(
                web::scope("/arbre")
                    .route("/arbre-complet", web::get().to(arbre_genealogique::obtenir_arbre_complet))
                    .route("/personnes", web::get().to(arbre_genealogique::lister_personnes))
                    .route("/personnes", web::post().to(arbre_genealogique::creer_personne))
                    .route("/personnes/{id}", web::get().to(arbre_genealogique::obtenir_personne))
                    .route("/personnes/{id}", web::put().to(arbre_genealogique::modifier_personne))
                    .route("/personnes/{id}", web::delete().to(arbre_genealogique::supprimer_personne))
                    .route("/personnes/{id}/photo", web::post().to(arbre_genealogique::uploader_photo))
                    .route("/liens", web::post().to(arbre_genealogique::creer_lien))
                    .route("/liens/{id}", web::delete().to(arbre_genealogique::supprimer_lien))
                    // Routes Matching / Découvertes
                    .route("/decouvertes", web::get().to(matching::lister_decouvertes))
                    .route("/decouvertes/{id}/confirmer", web::post().to(matching::confirmer_suggestion))
                    .route("/decouvertes/{id}/rejeter", web::post().to(matching::rejeter_suggestion))
                    .route("/decouvertes/{id}/branches", web::get().to(matching::obtenir_branches))
                    .route("/decouvertes/{id}/demande-contact", web::post().to(matching::demander_contact))
                    .route("/demandes-contact/{id}/accepter", web::post().to(matching::accepter_demande))
                    .route("/demandes-contact/{id}/refuser", web::post().to(matching::refuser_demande))
                    .route("/recherche-publique", web::get().to(matching::recherche_publique))
                    // Routes Collaboration
                    .route("/mes-arbres", web::get().to(collaboration::mes_arbres))
                    .route("/invitations", web::post().to(collaboration::creer_invitation))
                    .route("/invitations", web::get().to(collaboration::lister_invitations_recues))
                    .route("/invitations/{id}/accepter", web::post().to(collaboration::accepter_invitation))
                    .route("/invitations/{id}/refuser", web::post().to(collaboration::refuser_invitation))
                    .route("/{arbre_id}/collaborateurs", web::get().to(collaboration::lister_collaborateurs))
                    .route("/collaborateurs/{id}", web::put().to(collaboration::modifier_permission))
                    .route("/collaborateurs/{id}", web::delete().to(collaboration::revoquer_collaborateur))
                    .route("/{arbre_id}/confidentialite", web::put().to(collaboration::modifier_confidentialite_arbre))
                    .route("/personnes/{id}/confidentialite", web::put().to(collaboration::modifier_confidentialite_personne))
                    .route("/{arbre_id}/historique", web::get().to(collaboration::obtenir_historique))
                    // Routes Doublons
                    .route("/doublons", web::get().to(notification::detecter_doublons))
                    .route("/doublons/ignorer", web::post().to(notification::ignorer_doublon))
                    .route("/doublons/fusionner", web::post().to(notification::fusionner_doublons)),
            )
            // Routes Vidafrica (public)
            .service(
                web::scope("/vidafrica")
                    // Lecture publique
                    .route("/videos", web::get().to(vidafrica::lister_videos_publiques))
                    // Proposition d'une vidéo par un membre (auth JWT dans le handler)
                    .route("/videos", web::post().to(vidafrica_contribution::proposer_video))
                    .route("/langues-sous-titres", web::get().to(vidafrica::lister_langues_disponibles))
                    // Mur des partages de vidéos (route littérale AVANT /videos/{slug})
                    .route("/videos/partages", web::get().to(vidafrica::lister_partages_videos))
                    // Réaction & partage d'une vidéo (auth JWT dans le handler)
                    .route("/videos/{id}/reaction", web::post().to(vidafrica_contribution::reagir_video))
                    .route("/videos/{id}/partage", web::post().to(vidafrica_contribution::partager_video))
                    // Contribution membre : sous-titres (routes spécifiques AVANT /videos/{slug})
                    .route("/videos/{video_id}/mes-pistes", web::get().to(vidafrica_contribution::mes_pistes))
                    .route("/videos/{video_id}/pistes", web::post().to(vidafrica_contribution::creer_piste_membre))
                    .route("/videos/{video_id}/sous-titres/{langue}", web::get().to(vidafrica::obtenir_sous_titres))
                    .route("/videos/{slug}", web::get().to(vidafrica::obtenir_video_publique))
                    .route("/pistes/{id}", web::delete().to(vidafrica_contribution::supprimer_piste_membre))
                    .route("/pistes/{piste_id}/segments", web::get().to(vidafrica_contribution::lister_segments_membre))
                    .route("/pistes/{piste_id}/segments", web::post().to(vidafrica_contribution::creer_segment_membre))
                    .route("/segments/{id}", web::put().to(vidafrica_contribution::modifier_segment_membre))
                    .route("/segments/{id}", web::delete().to(vidafrica_contribution::supprimer_segment_membre))
                    .route("/segments/{segment_id}/timings-mot", web::post().to(vidafrica_contribution::enregistrer_timings_mot_membre))
                    .route("/segments/{segment_id}/timings-mot", web::delete().to(vidafrica_contribution::supprimer_timings_mot_membre)),
            )
            // Routes de la télévision
            .service(
                web::scope("/television")
                    // Page Télé : vedette plein écran puis sections par chaîne (US1).
                    // Déclarées AVANT les routes à paramètre : « /chaines/slug/… »
                    // serait sinon capté par « /chaines/{id} ».
                    .route("/vedette", web::get().to(television::obtenir_vedette))
                    .route("/sections", web::get().to(television::lister_sections))
                    .route("/chaines/slug/{slug}", web::get().to(television::obtenir_chaine_par_slug))
                    // Adresse historique conservée : les slugs ayant survécu à
                    // 09q, elle résout désormais sur l'ÉPISODE (FR-056).
                    .route("/programmes/slug/{slug}", web::get().to(television::obtenir_episode_slug))
                    .route("/chaines", web::get().to(television::lister_chaines))
                    .route("/chaines", web::post().to(television::creer_chaine))
                    .route("/chaines/{id}", web::get().to(television::obtenir_chaine))
                    // Programmes conteneurs et épisodes (009).
                    .route("/emissions/slug/{slug}", web::get().to(television::obtenir_emission_slug))
                    .route("/emissions/{id}/episodes", web::get().to(television::lister_episodes_publics))
                    .route("/episodes/slug/{slug}", web::get().to(television::obtenir_episode_slug))
                    // Référentiels de filtre issus de 09r (US3, US4).
                    .route("/thematiques", web::get().to(television::lister_thematiques))
                    .route("/territoires", web::get().to(television::lister_territoires))
                    // `/pays` sert encore le filtre « Territoire (siège) » de la
                    // barre d'entrée : il dit où la chaîne est rattachée, là où
                    // `/territoires` (09r) dit où elle rayonne. Les deux coexistent.
                    .route("/stats", web::get().to(television::obtenir_stats_television)),
            )
            // Interactions communautaires et contributions sur les médias (US3, US4).
            // La lecture des commentaires et du mur reste publique ; toutes les
            // mutations exigent un compte, contrôlé dans le handler (FR-027).
            .service(
                web::scope("/medias")
                    // Déclarées AVANT « /{type_media}/… », qui capterait sinon
                    // « /partages », « /commentaires » et « /propositions ».
                    .route("/partages", web::get().to(media_social::lister_partages_medias))
                    .route("/commentaires/{id}", web::delete().to(media_social::supprimer_commentaire))
                    .route("/themes", web::get().to(media_proposition::lister_themes_phares))
                    .route("/propositions", web::post().to(media_proposition::soumettre_proposition))
                    .route("/propositions/moi", web::get().to(media_proposition::lister_mes_propositions))
                    .route("/propositions/{id}/retirer", web::patch().to(media_proposition::retirer_proposition))
                    .route("/contenus/{type_media}/{id}/metadonnees", web::patch().to(media_proposition::modifier_metadonnees))
                    .route("/contenus/{type_media}/{id}/media", web::put().to(media_proposition::remplacer_media))
                    // Décision des co-détenteurs sur les idées et demandes
                    // d'animation visant leur support (US6, FR-047).
                    .route("/propositions/{id}/accepter", web::patch().to(media_proposition::accepter_engagement))
                    .route("/propositions/{id}/refuser", web::patch().to(media_proposition::refuser_engagement))
                    // Co-détention et programmation (US5). Ces segments fixes
                    // précèdent « /{type_support}/… » pour ne pas être captés.
                    .route("/supports/moi", web::get().to(media_detention::lister_mes_supports))
                    .route("/invitations/moi", web::get().to(media_detention::lister_mes_invitations))
                    .route("/invitations/{id}/accepter", web::patch().to(media_detention::accepter_invitation))
                    .route("/invitations/{id}/refuser", web::patch().to(media_detention::refuser_invitation))
                    .route("/creneaux/{id}", web::put().to(media_programmation::modifier_creneau))
                    .route("/creneaux/{id}", web::delete().to(media_programmation::supprimer_creneau))
                    // Alertes de cadence (US2, FR-024), calculées à la lecture.
                    .route("/mes-alertes-cadence", web::get().to(media_programmation::mes_alertes_cadence))
                    // Catalogue complet des thèmes et territoires, pour les
                    // sélecteurs d'édition (US3, US4), à ne pas confondre avec
                    // les référentiels de FILTRE, qui n'exposent que le déclaré.
                    .route("/referentiels", web::get().to(media_support::referentiels_edition))
                    // Suggestions de fonction d'équipe (010, FR-015). Segment
                    // LITTÉRAL : il doit précéder « /{type_porteur}/… », qui
                    // tenterait sinon de parser « equipe » comme un UUID et
                    // renverrait un 404 « UUID parsing failed », deux cas
                    // livrés en 009 pour cette raison exacte.
                    .route("/equipe/fonctions", web::get().to(media_equipe::lister_fonctions))
                    // Programmes et épisodes (US1). Ces segments fixes précèdent
                    // « /{type_support}/… », qui les capterait sinon.
                    .route("/emissions/{id}", web::put().to(media_emission::modifier_emission))
                    .route("/emissions/{id}", web::delete().to(media_emission::supprimer_emission))
                    .route("/emissions/{id}/episodes", web::get().to(media_episode::lister_episodes_detenteur))
                    .route("/emissions/{id}/episodes", web::post().to(media_episode::creer_episode))
                    .route("/emissions/{id}/episodes/reordonner", web::put().to(media_episode::reordonner_episodes))
                    .route("/episodes/{id}", web::put().to(media_episode::modifier_episode))
                    .route("/episodes/{id}", web::delete().to(media_episode::supprimer_episode))
                    .route("/episodes/{id}/emission", web::patch().to(media_episode::deplacer_episode))
                    .route("/episodes/{id}/a-la-une", web::patch().to(media_episode::mettre_a_la_une))
                    .route("/{type_support}/{support_id}/detenteurs", web::get().to(media_detention::lister_detenteurs))
                    .route("/{type_support}/{support_id}/detenteurs/{utilisateur_id}", web::delete().to(media_detention::retirer_detenteur))
                    .route("/{type_support}/{support_id}/invitations", web::post().to(media_detention::inviter_detenteur))
                    .route("/{type_support}/{support_id}/contacter", web::post().to(media_detention::contacter_support))
                    .route("/{type_support}/{support_id}/propositions", web::get().to(media_proposition::lister_propositions_support))
                    .route("/{type_support}/{support_id}/grille", web::get().to(media_programmation::lister_grille))
                    .route("/{type_support}/{support_id}/diffusion", web::get().to(media_programmation::obtenir_diffusion))
                    .route("/{type_support}/{support_id}/creneaux", web::post().to(media_programmation::creer_creneau))
                    .route("/{type_support}/{support_id}/emissions", web::get().to(media_emission::lister_emissions_detenteur))
                    .route("/{type_support}/{support_id}/emissions", web::post().to(media_emission::creer_emission))
                    // Fiche du support : thématiques et couverture (US3, US4).
                    .route("/{type_support}/{support_id}/thematiques", web::get().to(media_support::obtenir_thematiques))
                    .route("/{type_support}/{support_id}/thematiques", web::put().to(media_support::definir_thematiques))
                    .route("/{type_support}/{support_id}/couverture", web::get().to(media_support::obtenir_couverture))
                    .route("/{type_support}/{support_id}/couverture", web::put().to(media_support::definir_couverture))
                    // Équipe éditoriale (010). {type_porteur} accepte QUATRE
                    // valeurs : les deux supports et les deux familles de
                    // programme, là où les motifs voisins n'en acceptent que
                    // deux. Le segment final « equipe » les distingue.
                    .route("/{type_porteur}/{porteur_id}/equipe", web::get().to(media_equipe::obtenir_equipe))
                    .route("/{type_porteur}/{porteur_id}/equipe", web::put().to(media_equipe::definir_equipe))
                    .route("/{type_media}/{media_id}/reaction", web::post().to(media_social::reagir_media))
                    .route("/{type_media}/{media_id}/commentaires", web::get().to(media_social::lister_commentaires))
                    .route("/{type_media}/{media_id}/commentaires", web::post().to(media_social::commenter_media))
                    .route("/{type_media}/{media_id}/partages", web::post().to(media_social::partager_media))
                    .route("/{type_media}/{media_id}/signalement", web::post().to(media_social::signaler_media)),
            ),
    );
}
