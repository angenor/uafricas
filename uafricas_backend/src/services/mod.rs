pub mod africanite;
/// Afroconnect : règles pures des avis, de la question secrète et de la route.
pub mod afroconnect;
pub mod afroconnect_tournee;
pub mod evenement_rappels;
pub mod afrolang_rate_limit;
pub mod appels;
pub mod audit;
pub mod audio;
pub mod contacts_media;
pub mod engagement;
/// Règles partagées de l'internationalisation (feature 015) : formats, paramètres, empreinte.
pub mod i18n;
pub mod librafrica;
pub mod librafrica_acces;
pub mod librafrica_alertes;
pub mod librafrica_depot;
pub mod librafrica_notices;
pub mod livekit_moderation;
pub mod image_validation;
/// Moteur des activités ludiques (feature 013) : épreuve servable, série, partie, score.
pub mod jeu;
/// Dérivation d'épreuves candidates depuis le contenu publié (feature 013).
pub mod jeu_alliance;
pub mod jeu_direct;
pub mod jeu_fresque;
pub mod jeu_journee;
pub mod jeu_pose;
pub mod jeu_mystere;
pub mod jeu_mot;
pub mod jeu_ligue_amis;
pub mod jeu_notifications;
pub mod media_externe;
pub mod silhouette;
pub mod jeu_tour;
pub mod jeu_tour_decor;
pub mod jeu_visite;
pub mod jeu_conte;
pub mod jeu_conte_relecture;
pub mod video;
pub mod videos_africalive;
pub mod jeu_bataille;
pub mod jeu_concours;
pub mod jeu_fil;
pub mod jeu_ligue;
pub mod jeu_tournoi;
pub mod jeu_derivation;
pub mod effacement_arbre;
pub mod matching;
pub mod messagerie_sse;
/// Écrire à un membre dans la messagerie depuis une application.
pub mod messagerie_directe;
/// Récits enregistrés de Humantech : contrôle et nettoyage du fichier.
pub mod humantech_recit;
pub mod humantech_rappels;
pub mod factcheck;
pub mod goodways;
pub mod marche;
pub mod ideaforces;
pub mod ideaforces_agent;
pub mod controle_sujet;
/// Prestataire de paiement : **unique point de bascule vers CinetPay** (SC-012).
/// Le basculement vers l'encaissement réel ne doit toucher que ce fichier.
pub mod paiement;
pub mod photo_arbre;
pub mod rate_limit_afripulse;
pub mod rate_limit_ressources;
pub mod youtube_url;
pub mod coffre;
pub mod fil;
pub mod fil_jeux;
pub mod fil_questions;
pub mod aujourdhui;
pub mod reaction;
pub mod traduction;
pub mod messagerie_media;
pub mod codimoi;
pub mod publication;
pub mod publication_video;
