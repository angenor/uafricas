#![recursion_limit = "256"]

use actix_cors::Cors;
use actix_files::NamedFile;
use actix_web::http::header::{ContentDisposition, DispositionType, DispositionParam};
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

mod config;
pub mod constants;
mod email;
mod errors;
mod handlers;
mod jwt;
mod middleware;
mod models;
mod routes;
pub mod services;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    message: &'static str,
}

#[derive(Serialize, Deserialize)]
pub struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

pub async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "ok",
        message: "AfricanS Backend is running",
    })
}

pub async fn index() -> impl Responder {
    HttpResponse::Ok().json(ApiResponse::<()> {
        success: true,
        data: None,
        error: None,
    })
}

/// Handler qui sert les fichiers uploades avec Content-Disposition: inline
/// Permet l'affichage des PDF dans un iframe au lieu du telechargement
async fn servir_fichier_inline(
    req: HttpRequest,
    upload_dir: web::Data<String>,
) -> actix_web::Result<NamedFile> {
    // match_info decode automatiquement les caracteres percent-encoded
    let chemin_relatif = req.match_info().query("chemin");
    // Le décodage fait de `%2e%2e` un `..` : sans ce garde, `/uploads/%2e%2e/…`
    // lisait n'importe quel fichier du serveur (`.env`, `/proc/self/environ`).
    // Aucun segment vide, `.`, `..` ni caché ; puis le chemin résolu doit
    // rester DANS le dossier des dépôts (un lien symbolique n'en sort pas).
    let interdit = || actix_web::error::ErrorNotFound("Fichier introuvable");
    if chemin_relatif.contains('\\')
        || chemin_relatif.split('/').any(|s| s.is_empty() || s.starts_with('.'))
    {
        return Err(interdit());
    }
    let racine = std::fs::canonicalize(upload_dir.get_ref()).map_err(|_| interdit())?;
    let chemin_complet = std::fs::canonicalize(racine.join(chemin_relatif)).map_err(|_| interdit())?;
    if !chemin_complet.starts_with(&racine) || !chemin_complet.is_file() {
        return Err(interdit());
    }

    // Photos de l'arbre : le jeton signé que l'API donne aux seuls membres qui
    // voient cette personne. Même réponse qu'un fichier absent.
    if chemin_complet.starts_with(racine.join(services::photo_arbre::DOSSIER)) {
        let fichier = chemin_complet.file_name().and_then(|f| f.to_str()).unwrap_or("");
        if !services::photo_arbre::autorise(fichier, req.query_string()) {
            return Err(interdit());
        }
        // D'anciens dépôts ont pu garder une autre extension (`.html`) : ici, une image ou rien.
        let image = matches!(
            std::path::Path::new(fichier).extension().and_then(|e| e.to_str()).map(str::to_lowercase).as_deref(),
            Some("jpg" | "jpeg" | "jfif" | "png" | "webp")
        );
        if !image {
            return Err(interdit());
        }
    }

    let nom_fichier = chemin_relatif
        .rsplit('/')
        .next()
        .unwrap_or("fichier")
        .to_string();

    let fichier = NamedFile::open(&chemin_complet)?
        .set_content_disposition(ContentDisposition {
            disposition: DispositionType::Inline,
            parameters: vec![DispositionParam::Filename(nom_fichier)],
        });

    Ok(fichier)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    env_logger::init();

    log::info!("Demarrage du serveur UAfricas Backend...");

    let app_config = config::AppConfig::from_env();

    // Initialiser le pool de connexions PostgreSQL
    let pool = config::init_db_pool(&app_config.database_url).await;
    log::info!("Connexion a la base de donnees etablie");

    // Creer les repertoires d'upload si necessaire
    std::fs::create_dir_all(format!("{}/couvertures", &app_config.upload_dir))
        .expect("Impossible de creer le repertoire uploads/couvertures");
    std::fs::create_dir_all(format!("{}/documents", &app_config.upload_dir))
        .expect("Impossible de creer le repertoire uploads/documents");
    std::fs::create_dir_all(format!("{}/marketplace/annonces", &app_config.upload_dir))
        .expect("Impossible de creer le repertoire uploads/marketplace/annonces");
    log::info!("Repertoires d'upload prets: {}", &app_config.upload_dir);

    let upload_dir = app_config.upload_dir.clone();
    let frontend_url = app_config.frontend_url.clone();
    let jwt_config = app_config.jwt_config();
    let livekit_config = app_config.livekit_config();
    let smtp_config = app_config.smtp_config();

    // Registre des connexions SSE de la messagerie (partagé entre workers, mono-instance)
    let registre_sse = services::messagerie_sse::RegistreSse::new();
    // Registre des appels directs en cours (éphémère, mono-instance)
    let registre_appels = services::appels::RegistreAppels::new();
    let registre_fil = handlers::fil::RegistreFil::new();
    // Traduction des messages (API Claude), fermée sans ANTHROPIC_API_KEY.
    let traducteur = services::traduction::Traducteur::depuis_env();
    // Contrôle des sujets Afrofactcheck : comparaison seule sans ANTHROPIC_API_KEY.
    let controleur = services::controle_sujet::Controleur::depuis_env();
    // Agent d'Ideaforces : fermé sans ANTHROPIC_API_KEY.
    let preparateur = services::ideaforces_agent::Preparateur::depuis_env();

    // Envois du formulaire de contact, comptés par adresse IP (éphémère, mono-instance)
    let limite_contact = handlers::contact::LimiteContact::new();

    // Notifications du jeu (feature 024) : la seule tournée périodique du jeu,
    // choisie pour pouvoir écrire par e-mail à un membre qui ne revient pas.
    services::jeu_notifications::demarrer(pool.clone(), smtp_config.clone());
    services::evenement_rappels::demarrer(pool.clone(), smtp_config.clone());
    services::humantech_rappels::demarrer(pool.clone(), smtp_config.clone());
    // Duels échus et votes terminés (migration 97).
    services::factcheck::demarrer(pool.clone());
    // Goodways : nouvelles à 30, 90 et 365 jours (migration 101).
    services::goodways::demarrer(pool.clone(), smtp_config.clone());
    // Librafrica : un titre arrive, ceux qui l'attendaient sont prévenus (migration 108).
    services::librafrica_alertes::demarrer(pool.clone(), smtp_config.clone());
    // Afroconnect : photos floutées, relances, signaux de la semaine (migrations 121 et 122).
    services::afroconnect_tournee::demarrer(pool.clone(), upload_dir.clone());
    // Ideaforces : synthèses, gagnants des récompenses, baromètre du mois (migration 100).
    services::ideaforces::demarrer(pool.clone());
    // AfroZmarket : la base sait si un code par téléphone peut partir (migration 120).
    tokio::spawn(services::marche::noter_passerelle(pool.clone()));

    // Vidéos d'Africalive dont la conversion a été coupée par un arrêt.
    tokio::spawn(services::videos_africalive::reprendre(pool.clone(), upload_dir.clone()));
    tokio::spawn(services::publication_video::reprendre(pool.clone()));
    // Africanité (migration 84) : vidéos à reprendre, purge des fichiers échus.
    tokio::spawn(services::africanite::reprendre(pool.clone()));
    // Corbeille du coffre familial (migration 103).
    handlers::coffre_acces::demarrer_purge(pool.clone());
    services::africanite::demarrer_purge(pool.clone(), upload_dir.clone());

    log::info!(
        "Serveur en ecoute sur http://{}:{}",
        app_config.host,
        app_config.port
    );

    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(&frontend_url)
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                actix_web::http::header::CONTENT_TYPE,
                actix_web::http::header::AUTHORIZATION,
                actix_web::http::header::ACCEPT,
                actix_web::http::header::HeaderName::from_static("x-afrolang-acces-jeton"),
                actix_web::http::header::HeaderName::from_static(handlers::coffre_acces::ENTETE),
            ])
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(upload_dir.clone()))
            .app_data(web::Data::new(jwt_config.clone()))
            .app_data(web::Data::new(livekit_config.clone()))
            .app_data(web::Data::new(smtp_config.clone()))
            .app_data(web::Data::new(registre_sse.clone()))
            .app_data(web::Data::new(registre_appels.clone()))
            .app_data(web::Data::new(registre_fil.clone()))
            .app_data(web::Data::new(traducteur.clone()))
            .app_data(web::Data::new(controleur.clone()))
            .app_data(web::Data::new(preparateur.clone()))
            .app_data(web::Data::new(limite_contact.clone()))
            .app_data(web::PayloadConfig::new(50 * 1024 * 1024))
            .configure(routes::configurer_routes)
            // Servir les fichiers uploades avec Content-Disposition: inline
            .route("/uploads/{chemin:.*}", web::get().to(servir_fichier_inline))
    })
    .bind((app_config.host.as_str(), app_config.port))?
    .run()
    .await
}
