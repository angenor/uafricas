// Handlers du domaine messagerie : flux SSE temps réel, conversations, messages.
// User Story 3 : chat texte 1-1 entre amis.

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::jwt;
use crate::models::amitie::{paire_canonique, MembreLight};
use crate::models::messagerie::{
    evt_ecrit, evt_message, evt_message_supprime, evt_messages_lus, evt_non_lus, evt_reaction, CitationMessage, ConversationRow, MessageResponse, MessageRow,
    ReactionMessage,
};
use crate::services::audit;
use crate::services::{messagerie_media, publication, reaction};
use crate::services::messagerie_sse::{flux_sse, RegistreSse};
use crate::ApiResponse;

const CONTENU_MAX: usize = 2000;
const LIMITE_DEFAUT: i64 = 30;
const LIMITE_MAX: i64 = 50;

// ════════════════════════════════════════════════════════════════
// Helpers
// ════════════════════════════════════════════════════════════════

fn extraire_utilisateur_id(req: &HttpRequest) -> Option<Uuid> {
    let header = req.headers().get("Authorization")?.to_str().ok()?;
    let token = header.strip_prefix("Bearer ")?;
    let secret = std::env::var("JWT_SECRET").ok()?;
    let claims = jwt::valider_token(token, &secret).ok()?;
    Uuid::parse_str(&claims.sub).ok()
}

fn utilisateur_courant(req: &HttpRequest) -> Result<Uuid, ApiErreur> {
    extraire_utilisateur_id(req)
        .ok_or_else(|| ApiErreur::NonAutorise("Authentification requise".to_string()))
}

pub(crate) async fn blocage_existe(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, ApiErreur> {
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM social.blocage
            WHERE (bloqueur_id = $1 AND bloque_id = $2) OR (bloqueur_id = $2 AND bloque_id = $1)
        )",
    )
    .bind(a)
    .bind(b)
    .fetch_one(pool)
    .await?;
    Ok(existe)
}

async fn amitie_active(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, ApiErreur> {
    let (min, max) = paire_canonique(a, b);
    let existe: bool = sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM social.amitie WHERE utilisateur_a_id = $1 AND utilisateur_b_id = $2
        )",
    )
    .bind(min)
    .bind(max)
    .fetch_one(pool)
    .await?;
    Ok(existe)
}

async fn trouver_conversation(pool: &PgPool, a: Uuid, b: Uuid) -> Result<Option<Uuid>, ApiErreur> {
    let (min, max) = paire_canonique(a, b);
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM social.conversation
         WHERE utilisateur_a_id = $1 AND utilisateur_b_id = $2",
    )
    .bind(min)
    .bind(max)
    .fetch_optional(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn obtenir_ou_creer_conversation(pool: &PgPool, a: Uuid, b: Uuid) -> Result<Uuid, ApiErreur> {
    let (min, max) = paire_canonique(a, b);
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO social.conversation (utilisateur_a_id, utilisateur_b_id)
         VALUES ($1, $2)
         ON CONFLICT (utilisateur_a_id, utilisateur_b_id)
            DO UPDATE SET utilisateur_a_id = EXCLUDED.utilisateur_a_id
         RETURNING id",
    )
    .bind(min)
    .bind(max)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

/// Compte les messages non lus reçus par `moi` (tous fils confondus).
async fn compter_non_lus_total(pool: &PgPool, moi: Uuid) -> Result<i64, ApiErreur> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.message m
         JOIN social.conversation c ON c.id = m.conversation_id
         WHERE (c.utilisateur_a_id = $1 OR c.utilisateur_b_id = $1)
           AND m.expediteur_id <> $1 AND m.lu_at IS NULL AND m.deleted_at IS NULL",
    )
    .bind(moi)
    .fetch_one(pool)
    .await?;
    Ok(total)
}

// ════════════════════════════════════════════════════════════════
// Flux SSE (T028)
// ════════════════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct FluxQuery {
    pub token: Option<String>,
}

/// GET /api/messagerie/flux?token=<jwt>, Flux temps réel serveur→client.
/// Auth par token en query (EventSource ne supporte pas les en-têtes, Décision 3).
pub async fn flux(
    sse: web::Data<RegistreSse>,
    query: web::Query<FluxQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let token = query
        .token
        .as_deref()
        .ok_or_else(|| ApiErreur::NonAutorise("Token requis".to_string()))?;
    let secret = std::env::var("JWT_SECRET")
        .map_err(|_| ApiErreur::BaseDeDonnees("JWT_SECRET non configuré".to_string()))?;
    let claims = jwt::valider_token(token, &secret)?;
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| ApiErreur::NonAutorise("Token invalide".to_string()))?;

    let rx = sse.abonner(user_id);
    // La garde vit autant que le flux : sa chute note « vu à » (présence).
    let garde = sse.garde(user_id);
    let flux = futures_util::StreamExt::map(flux_sse(rx), move |trame| {
        let _ = &garde;
        trame
    });

    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "no-cache"))
        .insert_header(("X-Accel-Buffering", "no"))
        .content_type("text/event-stream")
        .streaming(flux))
}

// ════════════════════════════════════════════════════════════════
// Conversations & messages
// ════════════════════════════════════════════════════════════════

/// GET /api/messagerie/conversations : Liste des conversations (FR-020).
pub async fn lister_conversations(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;

    let rows = sqlx::query_as::<_, ConversationRow>(
        "SELECT
            c.id AS conversation_id,
            ami.id AS ami_id, ami.nom, ami.prenom, ami.slug, ami.photo_url, ami.fonction,
            p.nom AS pays,
            (SELECT m.contenu FROM social.message m
                WHERE m.conversation_id = c.id AND m.deleted_at IS NULL
                ORDER BY m.created_at DESC LIMIT 1) AS dernier_contenu,
            (SELECT m.created_at FROM social.message m
                WHERE m.conversation_id = c.id AND m.deleted_at IS NULL
                ORDER BY m.created_at DESC LIMIT 1) AS dernier_at,
            (SELECT m.expediteur_id = $1 FROM social.message m
                WHERE m.conversation_id = c.id AND m.deleted_at IS NULL
                ORDER BY m.created_at DESC LIMIT 1) AS dernier_de_moi,
            (SELECT m.genre::text FROM social.message m
                WHERE m.conversation_id = c.id AND m.deleted_at IS NULL
                ORDER BY m.created_at DESC LIMIT 1) AS dernier_genre,
            p.code_iso2::text AS iso2,
            (SELECT COUNT(*) FROM social.message m
                WHERE m.conversation_id = c.id AND m.expediteur_id <> $1
                  AND m.lu_at IS NULL AND m.deleted_at IS NULL) AS non_lus,
            EXISTS(SELECT 1 FROM social.amitie a
                WHERE a.utilisateur_a_id = LEAST($1, ami.id)
                  AND a.utilisateur_b_id = GREATEST($1, ami.id)) AS amis,
            EXISTS(SELECT 1 FROM social.blocage b
                WHERE (b.bloqueur_id = $1 AND b.bloque_id = ami.id)
                   OR (b.bloqueur_id = ami.id AND b.bloque_id = $1)) AS bloque,
            c.annonce_id,
            an.titre AS annonce_titre,
            an.slug AS annonce_slug
         FROM social.conversation c
         JOIN iam.utilisateur ami
            ON ami.id = CASE WHEN c.utilisateur_a_id = $1 THEN c.utilisateur_b_id ELSE c.utilisateur_a_id END
         LEFT JOIN shared.pays p ON p.id = ami.pays_residence_id
         LEFT JOIN marketplace.annonce an ON an.id = c.annonce_id
         WHERE (c.utilisateur_a_id = $1 OR c.utilisateur_b_id = $1)
           AND ami.deleted_at IS NULL
         ORDER BY c.dernier_message_at DESC NULLS LAST, c.created_at DESC",
    )
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;

    let conversations: Vec<_> = rows
        .iter()
        .map(|r| {
            let mut c = r.to_response();
            // Présence : jamais servie à travers un blocage.
            if !r.bloque {
                let pr = sse.presence(r.ami_id);
                c.en_ligne = pr.en_ligne;
                c.vu_at = pr.vu_at;
            }
            c
        })
        .collect();

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(conversations),
        error: None,
    }))
}

#[derive(Debug, FromRow)]
struct AmiPresenceRow {
    id: Uuid,
    nom: String,
    prenom: String,
    slug: Option<String>,
    photo_url: Option<String>,
    fonction: Option<String>,
    pays: Option<String>,
    iso2: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct AmiPresence {
    #[serde(flatten)]
    pub ami: MembreLight,
    pub iso2: Option<String>,
    pub en_ligne: bool,
    pub vu_at: Option<DateTime<Utc>>,
}

/// GET /api/messagerie/amis : mes amis et leur présence (messagerie du fil
/// v2 : « N amis en ligne », rail des visages). En ligne d'abord, puis par nom.
/// Les blocages, dans un sens ou l'autre, sont écartés.
pub async fn amis_presence(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let rows = sqlx::query_as::<_, AmiPresenceRow>(
        "SELECT u.id, u.nom, u.prenom, u.slug, u.photo_url, u.fonction,
                p.nom AS pays, p.code_iso2::text AS iso2
         FROM social.amitie a
         JOIN iam.utilisateur u
           ON u.id = CASE WHEN a.utilisateur_a_id = $1 THEN a.utilisateur_b_id ELSE a.utilisateur_a_id END
         LEFT JOIN shared.pays p ON p.id = u.pays_residence_id
         WHERE (a.utilisateur_a_id = $1 OR a.utilisateur_b_id = $1)
           AND u.deleted_at IS NULL
           AND NOT EXISTS (SELECT 1 FROM social.blocage b
                WHERE (b.bloqueur_id = $1 AND b.bloque_id = u.id)
                   OR (b.bloqueur_id = u.id AND b.bloque_id = $1))
         ORDER BY u.prenom, u.nom
         LIMIT 500",
    )
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;

    let mut amis: Vec<AmiPresence> = rows
        .into_iter()
        .map(|r| {
            let pr = sse.presence(r.id);
            AmiPresence {
                ami: MembreLight {
                    id: r.id,
                    nom: r.nom,
                    prenom: r.prenom,
                    slug: r.slug,
                    photo_url: r.photo_url,
                    fonction: r.fonction,
                    pays: r.pays,
                },
                iso2: r.iso2,
                en_ligne: pr.en_ligne,
                vu_at: pr.vu_at,
            }
        })
        .collect();
    // Tri stable : en ligne d'abord, l'ordre alphabétique est gardé dans chaque groupe.
    amis.sort_by_key(|a| !a.en_ligne);

    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(amis), error: None }))
}

#[derive(Debug, Deserialize)]
pub struct RechercheQuery {
    pub q: Option<String>,
}

#[derive(Debug, FromRow, Serialize)]
pub struct ResultatRecherche {
    pub ami_id: Uuid,
    pub message_id: Uuid,
    pub extrait: String,
    pub created_at: DateTime<Utc>,
}

/// GET /api/messagerie/recherche?q= : les messages de MES conversations qui
/// contiennent le texte (« Rechercher un ami ou un message »). 20 au plus,
/// les plus récents d'abord ; rien à travers un blocage.
pub async fn rechercher_messages(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    query: web::Query<RechercheQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let q = query.q.as_deref().map(str::trim).unwrap_or("");
    if q.chars().count() < 2 {
        return Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(Vec::<ResultatRecherche>::new()), error: None }));
    }
    if q.chars().count() > 80 {
        return Err(ApiErreur::Validation("Recherche trop longue (80 caractères au plus)".to_string()));
    }
    // Les jokers de LIKE sont échappés : « 100% » cherche « 100% ».
    let motif = format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
    let resultats = sqlx::query_as::<_, ResultatRecherche>(
        "SELECT CASE WHEN c.utilisateur_a_id = $1 THEN c.utilisateur_b_id ELSE c.utilisateur_a_id END AS ami_id,
                m.id AS message_id,
                left(m.contenu, 120) AS extrait,
                m.created_at
         FROM social.message m
         JOIN social.conversation c ON c.id = m.conversation_id
         WHERE (c.utilisateur_a_id = $1 OR c.utilisateur_b_id = $1)
           AND m.deleted_at IS NULL
           AND m.contenu ILIKE $2 ESCAPE '\\'
           AND NOT EXISTS (SELECT 1 FROM social.blocage b
                WHERE (b.bloqueur_id = c.utilisateur_a_id AND b.bloque_id = c.utilisateur_b_id)
                   OR (b.bloqueur_id = c.utilisateur_b_id AND b.bloque_id = c.utilisateur_a_id))
         ORDER BY m.created_at DESC
         LIMIT 20",
    )
    .bind(moi)
    .bind(motif)
    .fetch_all(pool.get_ref())
    .await?;
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(resultats), error: None }))
}

#[derive(Debug, Deserialize)]
pub struct MessagesQuery {
    pub avant: Option<DateTime<Utc>>,
    pub limite: Option<i64>,
}

/// GET /api/messagerie/conversations/{ami_id}/messages, Historique paginé (FR-023).
pub async fn lister_messages(
    pool: web::Data<PgPool>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    query: web::Query<MessagesQuery>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let ami_id = chemin.into_inner();

    // FR-022 : blocage interdit l'accès
    if blocage_existe(pool.get_ref(), moi, ami_id).await? {
        return Err(ApiErreur::AccesInterdit(
            "Conversation indisponible".to_string(),
        ));
    }

    // Conversation existante (historique lisible même si l'amitié a cessé) ;
    // sinon, on la crée à la volée uniquement si les membres sont amis.
    let conv_id = match trouver_conversation(pool.get_ref(), moi, ami_id).await? {
        Some(id) => id,
        None => {
            if amitie_active(pool.get_ref(), moi, ami_id).await? {
                obtenir_ou_creer_conversation(pool.get_ref(), moi, ami_id).await?
            } else {
                return Err(ApiErreur::AccesInterdit(
                    "Vous n'êtes pas amis avec ce membre".to_string(),
                ));
            }
        }
    };

    let limite = query.limite.unwrap_or(LIMITE_DEFAUT).clamp(1, LIMITE_MAX);

    // Page la plus récente (ou plus ancienne que `avant`), triée du plus récent au plus ancien.
    let rows = sqlx::query_as::<_, MessageRow>(
        "SELECT m.id, m.expediteur_id, m.contenu, m.created_at, m.lu_at, m.deleted_at,
                m.africanite_id, af.defi AS africanite_defi,
                m.genre::text AS genre, m.animal, m.fichier, m.duree_s,
                m.reponse_a_id, c.expediteur_id AS cite_expediteur_id, c.contenu AS cite_contenu,
                c.genre::text AS cite_genre, (c.deleted_at IS NOT NULL) AS cite_supprime
         FROM social.message m
         LEFT JOIN social.africanite af ON af.id = m.africanite_id
         LEFT JOIN social.message c ON c.id = m.reponse_a_id
         WHERE m.conversation_id = $1 AND ($2::timestamptz IS NULL OR m.created_at < $2)
         ORDER BY m.created_at DESC
         LIMIT $3",
    )
    .bind(conv_id)
    .bind(query.avant)
    .bind(limite)
    .fetch_all(pool.get_ref())
    .await?;

    // Réordonner du plus ancien au plus récent dans la page renvoyée.
    let mut messages: Vec<MessageResponse> = rows.iter().rev().map(|r| r.to_response(moi)).collect();

    // Réactions de la page, en une requête. « J'aime pas » : à son auteur seul.
    let ids: Vec<Uuid> = messages.iter().map(|m| m.id).collect();
    let reactions = sqlx::query_as::<_, ReactionMessage>(
        "SELECT message_id, membre_id, animal FROM social.message_reaction
          WHERE message_id = ANY($1) AND (animal <> 'pasaime' OR membre_id = $2)
          ORDER BY created_at",
    )
    .bind(&ids)
    .bind(moi)
    .fetch_all(pool.get_ref())
    .await?;
    for r in reactions {
        if let Some(m) = messages.iter_mut().find(|m| m.id == r.message_id) {
            m.reactions.push(r);
        }
    }

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(messages),
        error: None,
    }))
}

#[derive(Debug, Deserialize)]
pub struct EnvoyerMessageBody {
    #[serde(default)]
    pub contenu: String,
    /// Un des douze animaux, envoyé seul (migration 93).
    #[serde(default)]
    pub animal: Option<String>,
    /// Message cité, de la même conversation (migration 94).
    #[serde(default)]
    pub reponse_a: Option<Uuid>,
}

/// Vérifie qu'on peut écrire à cet ami et rend la conversation (créée au besoin).
async fn conversation_pour_ecrire(pool: &PgPool, moi: Uuid, ami_id: Uuid) -> Result<Uuid, ApiErreur> {
    // FR-022 / R5 : amitié active requise, aucun blocage
    if blocage_existe(pool, moi, ami_id).await? {
        return Err(ApiErreur::AccesInterdit("Messagerie indisponible avec ce membre".to_string()));
    }
    // R5 / D2 : envoi autorisé si amitié active OU si une conversation existe
    // déjà (ex. née d'un contact d'annonce du Marché Africain, sans amitié).
    let conversation_existante = trouver_conversation(pool, moi, ami_id).await?;
    if conversation_existante.is_none() && !amitie_active(pool, moi, ami_id).await? {
        return Err(ApiErreur::AccesInterdit("Vous devez être amis pour démarrer cette conversation".to_string()));
    }
    match conversation_existante {
        Some(id) => Ok(id),
        None => obtenir_ou_creer_conversation(pool, moi, ami_id).await,
    }
}

/// Le message cité doit appartenir à la conversation : sinon, 404.
async fn citation_dans(pool: &PgPool, conv_id: Uuid, message_id: Uuid) -> Result<CitationMessage, ApiErreur> {
    let ligne: Option<(Uuid, String, String, bool)> = sqlx::query_as(
        "SELECT expediteur_id, contenu, genre::text, deleted_at IS NOT NULL
           FROM social.message WHERE id = $1 AND conversation_id = $2",
    )
    .bind(message_id)
    .bind(conv_id)
    .fetch_optional(pool)
    .await?;
    let (expediteur_id, contenu, genre, supprime) =
        ligne.ok_or_else(|| ApiErreur::NonTrouve("Message cité introuvable".to_string()))?;
    Ok(CitationMessage::de(message_id, expediteur_id, Some(&contenu), Some(&genre), supprime))
}

/// POST /api/messagerie/conversations/{ami_id}/ecrit : « … écrit », poussé à
/// l'ami (le navigateur l'envoie au plus toutes les 3 s pendant la frappe).
/// Rien n'est écrit en base.
pub async fn signaler_ecriture(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let ami_id = chemin.into_inner();
    if !blocage_existe(pool.get_ref(), moi, ami_id).await? {
        if let Some(conv_id) = trouver_conversation(pool.get_ref(), moi, ami_id).await? {
            sse.publier(ami_id, &evt_ecrit(conv_id, moi));
        }
    }
    Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(serde_json::json!({})), error: None }))
}

/// Ce qu'un message porte, au-delà de son texte (migration 93).
struct Pieces {
    /// Message cité, déjà vérifié dans la conversation.
    reponse_a: Option<CitationMessage>,
    genre: &'static str,
    animal: Option<String>,
    fichier: Option<String>,
    duree_s: Option<i16>,
}

/// Écrit le message, le pousse aux deux membres, le journalise.
async fn publier_message(
    pool: &PgPool,
    sse: &RegistreSse,
    req: &HttpRequest,
    moi: Uuid,
    ami_id: Uuid,
    conv_id: Uuid,
    contenu: String,
    pieces: Pieces,
) -> Result<MessageResponse, ApiErreur> {
    let longueur = contenu.chars().count();
    let (message_id, created_at): (Uuid, DateTime<Utc>) = sqlx::query_as(
        "INSERT INTO social.message (conversation_id, expediteur_id, contenu, genre, animal, fichier, duree_s, reponse_a_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id, created_at",
    )
    .bind(conv_id)
    .bind(moi)
    .bind(&contenu)
    .bind(pieces.genre)
    .bind(&pieces.animal)
    .bind(&pieces.fichier)
    .bind(pieces.duree_s)
    .bind(pieces.reponse_a.as_ref().map(|c| c.id))
    .fetch_one(pool)
    .await?;

    sqlx::query("UPDATE social.conversation SET dernier_message_at = NOW() WHERE id = $1")
        .bind(conv_id)
        .execute(pool)
        .await?;

    let media = pieces.genre != "texte";
    // L'adresse du fichier est signée pour chacun des deux lecteurs.
    let pour = |lecteur: Uuid| MessageResponse {
        reponse_a: pieces.reponse_a.clone(),
        id: message_id,
        expediteur_id: moi,
        contenu: Some(contenu.clone()),
        supprime: false,
        created_at,
        lu_at: None,
        africanite: None,
        reactions: Vec::new(),
        genre: media.then(|| pieces.genre.to_string()),
        animal: pieces.animal.clone(),
        duree_s: pieces.duree_s,
        media_url: pieces.fichier.as_deref().map(|f| messagerie_media::adresse(message_id, f, lecteur)),
    };
    let pour_ami = pour(ami_id);
    let pour_moi = pour(moi);
    sse.publier(ami_id, &evt_message(conv_id, &pour_ami));
    sse.publier(moi, &evt_message(conv_id, &pour_moi));

    // Audit : métadonnées uniquement, jamais le contenu (Décision 9).
    let ip = audit::extraire_ip(req);
    let ua = audit::extraire_user_agent(req);
    audit::log_action(
        pool,
        Some(moi),
        "CREATE",
        "social",
        "message",
        Some(message_id),
        None,
        Some(serde_json::json!({
            "conversation_id": conv_id,
            "expediteur_id": moi,
            "longueur": longueur,
            "genre": pieces.genre,
        })),
        ip.as_deref(),
        ua.as_deref(),
    )
    .await;

    Ok(pour_moi)
}

/// POST /api/messagerie/conversations/{ami_id}/messages, Envoyer un message
/// (FR-021) : un texte, ou un des douze animaux seul.
pub async fn envoyer_message(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<EnvoyerMessageBody>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let ami_id = chemin.into_inner();
    let body = body.into_inner();

    let pieces = match body.animal.as_deref() {
        Some(a) => {
            if !reaction::ANIMAUX.contains(&a) {
                return Err(ApiErreur::Validation("Animal inconnu".to_string()));
            }
            Pieces { reponse_a: None, genre: "animal", animal: Some(a.to_string()), fichier: None, duree_s: None }
        }
        None => {
            // FR-027 : contenu non vide et ≤ 2000 caractères
            let longueur = body.contenu.chars().count();
            if body.contenu.trim().is_empty() || longueur > CONTENU_MAX {
                return Err(ApiErreur::Validation("Le message doit contenir entre 1 et 2000 caractères".to_string()));
            }
            Pieces { reponse_a: None, genre: "texte", animal: None, fichier: None, duree_s: None }
        }
    };
    let contenu = if pieces.genre == "texte" { body.contenu } else { String::new() };

    let conv_id = conversation_pour_ecrire(pool.get_ref(), moi, ami_id).await?;
    let mut pieces = pieces;
    if let Some(cite) = body.reponse_a {
        pieces.reponse_a = Some(citation_dans(pool.get_ref(), conv_id, cite).await?);
    }
    let message = publier_message(pool.get_ref(), &sse, &req, moi, ami_id, conv_id, contenu, pieces).await?;

    Ok(HttpResponse::Created().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "message": message })),
        error: None,
    }))
}

/// POST /api/messagerie/conversations/{ami_id}/medias, Envoyer une photo ou
/// un message vocal (migration 93). Champs : `genre` (`photo` | `voix`, en
/// premier), `fichier`, `legende` (facultative, photo seulement, 2 000).
pub async fn envoyer_media(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    mut payload: actix_multipart::Multipart,
) -> Result<HttpResponse, ApiErreur> {
    use futures_util::StreamExt as _;
    let moi = utilisateur_courant(&req)?;
    let ami_id = chemin.into_inner();
    let conv_id = conversation_pour_ecrire(pool.get_ref(), moi, ami_id).await?;

    let envoyes: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM social.message
          WHERE expediteur_id = $1 AND genre IN ('photo', 'voix') AND created_at > NOW() - INTERVAL '24 hours'",
    )
    .bind(moi)
    .fetch_one(pool.get_ref())
    .await?;
    if envoyes >= messagerie_media::MEDIAS_PAR_JOUR {
        return Err(ApiErreur::Validation("Vous avez envoyé beaucoup de photos et de messages vocaux aujourd'hui. Réessayez demain.".into()));
    }

    let mut genre = String::new();
    let mut legende = String::new();
    let mut octets: Option<Vec<u8>> = None;
    while let Some(item) = payload.next().await {
        let mut champ = item.map_err(|e| ApiErreur::Upload(format!("Erreur de lecture : {e}")))?;
        let nom = champ.content_disposition().and_then(|c| c.get_name()).unwrap_or("").to_string();
        let max = if nom == "fichier" { publication::PHOTO_POIDS_MAX.max(messagerie_media::VOIX_POIDS_MAX) } else { 8 * 1024 };
        let mut lu = Vec::new();
        while let Some(m) = champ.next().await {
            let m = m.map_err(|e| ApiErreur::Upload(format!("Envoi interrompu : {e}")))?;
            if lu.len() + m.len() > max {
                return Err(ApiErreur::Validation("Fichier trop lourd".into()));
            }
            lu.extend_from_slice(&m);
        }
        match nom.as_str() {
            "genre" => genre = String::from_utf8_lossy(&lu).trim().to_string(),
            "legende" => legende = String::from_utf8_lossy(&lu).trim().to_string(),
            "fichier" => octets = Some(lu),
            _ => {}
        }
    }
    let octets = octets.ok_or_else(|| ApiErreur::Validation("Aucun fichier".into()))?;
    if legende.chars().count() > CONTENU_MAX {
        return Err(ApiErreur::Validation("Légende trop longue".into()));
    }

    let pieces = match genre.as_str() {
        "photo" => {
            let nom = web::block(move || messagerie_media::ranger_photo(&octets))
                .await
                .map_err(|e| ApiErreur::BaseDeDonnees(format!("Traitement interrompu : {e}")))??;
            Pieces { reponse_a: None, genre: "photo", animal: None, fichier: Some(nom), duree_s: None }
        }
        "voix" => {
            legende.clear();
            let (nom, duree) = web::block(move || messagerie_media::ranger_voix(&octets))
                .await
                .map_err(|e| ApiErreur::BaseDeDonnees(format!("Traitement interrompu : {e}")))??;
            Pieces { reponse_a: None, genre: "voix", animal: None, fichier: Some(nom), duree_s: Some(duree) }
        }
        _ => return Err(ApiErreur::Validation("Genre inconnu : photo ou voix".into())),
    };
    let fichier = pieces.fichier.clone();
    match publier_message(pool.get_ref(), &sse, &req, moi, ami_id, conv_id, legende, pieces).await {
        Ok(message) => Ok(HttpResponse::Created().json(ApiResponse {
            success: true,
            data: Some(serde_json::json!({ "message": message })),
            error: None,
        })),
        Err(e) => {
            if let Some(f) = fichier {
                messagerie_media::effacer(&f);
            }
            Err(e)
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SignatureMedia {
    pub l: Option<Uuid>,
    pub exp: Option<i64>,
    pub sig: Option<String>,
}

/// GET /api/messagerie/medias/{id}/{nom}, Le fichier d'un message, pour un
/// membre de la conversation seulement (adresse signée, relue à chaque demande).
pub async fn media(
    req: HttpRequest,
    pool: web::Data<PgPool>,
    chemin: web::Path<(Uuid, String)>,
    q: web::Query<SignatureMedia>,
) -> Result<HttpResponse, ApiErreur> {
    let (id, nom) = chemin.into_inner();
    let refus = || ApiErreur::NonTrouve("Fichier introuvable".into());
    if !messagerie_media::nom_sur(&nom) {
        return Err(refus());
    }
    let (Some(l), Some(exp), Some(sig)) = (q.l, q.exp, q.sig.as_deref()) else { return Err(refus()) };
    if !messagerie_media::signature_valide(id, &nom, l, exp, sig) {
        return Err(refus());
    }
    let permis: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM social.message m
                         JOIN social.conversation c ON c.id = m.conversation_id
                        WHERE m.id = $1 AND m.fichier = $2 AND m.deleted_at IS NULL
                          AND (c.utilisateur_a_id = $3 OR c.utilisateur_b_id = $3))",
    )
    .bind(id)
    .bind(&nom)
    .bind(l)
    .fetch_one(pool.get_ref())
    .await?;
    if !permis {
        return Err(refus());
    }
    let fichier = actix_files::NamedFile::open_async(messagerie_media::dossier().join(&nom)).await.map_err(|_| refus())?;
    let mut reponse = fichier.use_etag(true).use_last_modified(true).into_response(&req);
    let entetes = reponse.headers_mut();
    entetes.insert(actix_web::http::header::CACHE_CONTROL, actix_web::http::header::HeaderValue::from_static("private, max-age=3600"));
    entetes.insert(actix_web::http::header::X_CONTENT_TYPE_OPTIONS, actix_web::http::header::HeaderValue::from_static("nosniff"));
    Ok(reponse)
}

/// POST /api/messagerie/conversations/{ami_id}/lu, Marquer les messages reçus lus (FR-024).
pub async fn marquer_conversation_lue(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let ami_id = chemin.into_inner();

    if let Some(conv_id) = trouver_conversation(pool.get_ref(), moi, ami_id).await? {
        let lus = sqlx::query(
            "UPDATE social.message SET lu_at = NOW()
             WHERE conversation_id = $1 AND expediteur_id = $2
               AND lu_at IS NULL AND deleted_at IS NULL",
        )
        .bind(conv_id)
        .bind(ami_id)
        .execute(pool.get_ref())
        .await?;
        // « Vu » : l'expéditeur l'apprend sans recharger.
        if lus.rows_affected() > 0 {
            sse.publier(ami_id, &evt_messages_lus(conv_id, moi, Utc::now()));
        }

        // Synchronise les autres connexions de l'utilisateur (badge non-lus).
        sse.publier(moi, &evt_non_lus(conv_id, 0));
    }

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "non_lus": 0 })),
        error: None,
    }))
}

#[derive(sqlx::FromRow)]
struct MessageProprietaireRow {
    expediteur_id: Uuid,
    conversation_id: Uuid,
    utilisateur_a_id: Uuid,
    utilisateur_b_id: Uuid,
}

/// DELETE /api/messagerie/messages/{id}, Supprimer un de ses messages (FR-028).
pub async fn supprimer_message(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let message_id = chemin.into_inner();

    let row = sqlx::query_as::<_, MessageProprietaireRow>(
        "SELECT m.expediteur_id, m.conversation_id, c.utilisateur_a_id, c.utilisateur_b_id
         FROM social.message m
         JOIN social.conversation c ON c.id = m.conversation_id
         WHERE m.id = $1",
    )
    .bind(message_id)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Message introuvable".to_string()))?;

    if row.expediteur_id != moi {
        return Err(ApiErreur::AccesInterdit(
            "Vous ne pouvez supprimer que vos propres messages".to_string(),
        ));
    }

    // Le fichier d'une photo ou d'une voix est effacé avec le message.
    let fichier: Option<String> = sqlx::query_scalar(
        "UPDATE social.message SET deleted_at = NOW() WHERE id = $1 AND deleted_at IS NULL RETURNING fichier",
    )
    .bind(message_id)
    .fetch_optional(pool.get_ref())
    .await?
    .flatten();
    if let Some(f) = fichier {
        messagerie_media::effacer(&f);
    }

    // Push aux deux participants.
    let autre = if row.utilisateur_a_id == moi {
        row.utilisateur_b_id
    } else {
        row.utilisateur_a_id
    };
    let evt = evt_message_supprime(row.conversation_id, message_id);
    sse.publier(moi, &evt);
    sse.publier(autre, &evt);

    // Audit : métadonnées uniquement (Décision 9).
    let ip = audit::extraire_ip(&req);
    let ua = audit::extraire_user_agent(&req);
    audit::log_action(
        pool.get_ref(),
        Some(moi),
        "DELETE",
        "social",
        "message",
        Some(message_id),
        None,
        Some(serde_json::json!({ "conversation_id": row.conversation_id })),
        ip.as_deref(),
        ua.as_deref(),
    )
    .await;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "supprime": true })),
        error: None,
    }))
}

/// GET /api/messagerie/non-lus : Compteur global de messages non lus (FR-024).
pub async fn compteur_non_lus(
    pool: web::Data<PgPool>,
    req: HttpRequest,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let total = compter_non_lus_total(pool.get_ref(), moi).await?;

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "total": total })),
        error: None,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ReactionBody {
    /// Un des douze animaux ; absent ou nul = retirer sa réaction.
    pub animal: Option<String>,
}

/// PUT /api/messagerie/messages/{id}/reaction : réagir à un message de sa
/// conversation (fil v2, étape 8). Diffusé aux deux membres par le flux SSE,
/// sans recharger ; « J'aime pas » n'est jamais envoyé à l'autre.
pub async fn reagir_message(
    pool: web::Data<PgPool>,
    sse: web::Data<RegistreSse>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<ReactionBody>,
) -> Result<HttpResponse, ApiErreur> {
    let moi = utilisateur_courant(&req)?;
    let message_id = chemin.into_inner();

    let row = sqlx::query_as::<_, MessageProprietaireRow>(
        "SELECT m.expediteur_id, m.conversation_id, c.utilisateur_a_id, c.utilisateur_b_id
         FROM social.message m
         JOIN social.conversation c ON c.id = m.conversation_id
         WHERE m.id = $1 AND m.deleted_at IS NULL",
    )
    .bind(message_id)
    .fetch_optional(pool.get_ref())
    .await?
    .filter(|r| r.utilisateur_a_id == moi || r.utilisateur_b_id == moi)
    // Hors de sa conversation, le message n'existe pas.
    .ok_or_else(|| ApiErreur::NonTrouve("Message introuvable".to_string()))?;
    let autre = if row.utilisateur_a_id == moi { row.utilisateur_b_id } else { row.utilisateur_a_id };
    if blocage_existe(pool.get_ref(), moi, autre).await? {
        return Err(ApiErreur::AccesInterdit("Conversation indisponible".to_string()));
    }

    let animal = body.animal.as_deref().map(str::trim).filter(|a| !a.is_empty());
    match animal {
        Some(a) => {
            if !crate::services::reaction::animal_connu(a) {
                return Err(ApiErreur::Validation("Animal inconnu".to_string()));
            }
            sqlx::query(
                "INSERT INTO social.message_reaction (message_id, membre_id, animal) VALUES ($1, $2, $3)
                 ON CONFLICT (message_id, membre_id) DO UPDATE SET animal = EXCLUDED.animal, created_at = NOW()",
            )
            .bind(message_id)
            .bind(moi)
            .bind(a)
            .execute(pool.get_ref())
            .await?;
        }
        None => {
            sqlx::query("DELETE FROM social.message_reaction WHERE message_id = $1 AND membre_id = $2")
                .bind(message_id)
                .bind(moi)
                .execute(pool.get_ref())
                .await?;
        }
    }

    sse.publier(moi, &evt_reaction(row.conversation_id, message_id, moi, animal));
    let pour_autre = animal.filter(|a| *a != crate::services::reaction::SECRET);
    sse.publier(autre, &evt_reaction(row.conversation_id, message_id, moi, pour_autre));

    Ok(HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({ "animal": animal })),
        error: None,
    }))
}

// ════════════════════════════════════════════════════════════════
// Traduction d'un message (maquette du fil v2, § 7)
// ════════════════════════════════════════════════════════════════

/// GET /api/messagerie/traduction : le site n'affiche « Traduire » que si
/// le service est ouvert.
pub async fn etat_traduction(traducteur: web::Data<crate::services::traduction::Traducteur>) -> HttpResponse {
    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({
            "ouverte": traducteur.ouverte(),
            "plafond_jour": crate::services::traduction::PLAFOND_JOUR,
        })),
        error: None,
    })
}

#[derive(Debug, Deserialize)]
pub struct TraductionBody {
    /// Code d'une langue active de l'interface (`fr`, `en`, `wo`…).
    pub vers: String,
}

#[derive(FromRow)]
struct MessageATraduire {
    contenu: Option<String>,
    genre: String,
    utilisateur_a_id: Uuid,
    utilisateur_b_id: Uuid,
}

/// POST /api/messagerie/messages/{id}/traduction
///
/// Seul un membre de la conversation peut faire traduire un message, et
/// seulement s'il n'y a pas de blocage. Le texte part chez Anthropic pour
/// cette seule demande ; rien n'est gardé.
pub async fn traduire_message(
    pool: web::Data<PgPool>,
    traducteur: web::Data<crate::services::traduction::Traducteur>,
    req: HttpRequest,
    chemin: web::Path<Uuid>,
    body: web::Json<TraductionBody>,
) -> Result<HttpResponse, ApiErreur> {
    use crate::services::traduction::EchecTraduction;

    let moi = utilisateur_courant(&req)?;
    let message_id = chemin.into_inner();

    let row = sqlx::query_as::<_, MessageATraduire>(
        "SELECT m.contenu, m.genre::text AS genre, c.utilisateur_a_id, c.utilisateur_b_id
         FROM social.message m
         JOIN social.conversation c ON c.id = m.conversation_id
         WHERE m.id = $1 AND m.deleted_at IS NULL",
    )
    .bind(message_id)
    .fetch_optional(pool.get_ref())
    .await?
    .filter(|r| r.utilisateur_a_id == moi || r.utilisateur_b_id == moi)
    // Hors de sa conversation, le message n'existe pas.
    .ok_or_else(|| ApiErreur::NonTrouve("Message introuvable".to_string()))?;
    let autre = if row.utilisateur_a_id == moi { row.utilisateur_b_id } else { row.utilisateur_a_id };
    if blocage_existe(pool.get_ref(), moi, autre).await? {
        return Err(ApiErreur::AccesInterdit("Conversation indisponible".to_string()));
    }
    let texte = row.contenu.as_deref().map(str::trim).filter(|t| !t.is_empty());
    let Some(texte) = texte.filter(|_| row.genre == "texte") else {
        return Err(ApiErreur::Validation("Seul un message écrit se traduit".to_string()));
    };

    let vers: Option<String> = sqlx::query_scalar(
        "SELECT libelle FROM shared.langue WHERE code = $1 AND actif AND deleted_at IS NULL",
    )
    .bind(body.vers.trim())
    .fetch_optional(pool.get_ref())
    .await?;
    let vers = vers.ok_or_else(|| ApiErreur::Validation("Langue inconnue".to_string()))?;

    match traducteur.traduire(moi, texte, &vers).await {
        Ok(t) => Ok(HttpResponse::Ok().json(ApiResponse { success: true, data: Some(t), error: None })),
        Err(EchecTraduction::Plafond) => Err(ApiErreur::LimiteAtteinte(format!(
            "{} traductions par jour au plus : réessayez demain",
            crate::services::traduction::PLAFOND_JOUR
        ))),
        Err(EchecTraduction::Fermee) => Err(ApiErreur::NonTrouve("La traduction n'est pas ouverte".to_string())),
        Err(EchecTraduction::Indisponible) => Err(ApiErreur::Conflit("Traduction impossible pour l'instant".to_string())),
    }
}
