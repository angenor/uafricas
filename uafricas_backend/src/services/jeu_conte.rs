//! Contes du terroir, la veillée du griot (feature 027).
//!
//! Cinq règles tiennent ce fichier :
//!
//! 1. **Le conte ne change jamais** (FR-015) : un pari enregistre un choix et
//!    révèle la vraie suite ; rien ici ne choisit un fragment selon le pari.
//! 2. **Deux secrets** (FR-012, FR-014, research R4) : les fragments
//!    `apres_pari` et le rang de la vraie suite ne partent qu'après le choix ;
//!    la position d'un détail qu'après sa trouvaille. La tolérance ne part
//!    jamais.
//! 3. **Rien de déduit n'est stocké** (R11) : scène courante, carnet et nombre
//!    de contes terminés se recalculent à chaque lecture.
//! 4. **Le quiz final est une partie ordinaire** (R2), de cadre `conte`, jouée
//!    par les routes existantes des parties. Ce service ne fait que la créer et
//!    lire son issue.
//! 5. **Tout gain passe par `crediter`** avec une clé d'idempotence : relire un
//!    conte sans faire mieux ne rapporte rien (FR-020).
//!
//! La mécanique de visée est celle des visites guidées (feature 023) :
//! `jeu_visite::distance` et ses deux seuils, dans le repère du plan médian
//! de la scène (R6).

use std::collections::{BTreeMap, HashMap, HashSet};

use sqlx::PgConnection;
use uuid::Uuid;

use crate::errors::ApiErreur;
use crate::models::jeu_conte::*;
use crate::services::jeu::{self as moteur, SERVABLE_CONTE_SQL};
use crate::services::jeu_conte_relecture::{derniere_approbation, exiger_servable};
use crate::services::jeu_tour;
use crate::services::jeu_visite::{distance, zone_du_pays, SEUIL_INDICE_RENFORCE, SEUIL_PASSER};

/// Taille de la série du quiz final (FR-017).
pub const QUIZ_MIN: usize = 3;
pub const QUIZ_MAX: usize = 5;

// ─── Chargements ─────────────────────────────────────────────────────────────

async fn conte_par_id(conn: &mut PgConnection, id: Uuid) -> Result<ConteRow, ApiErreur> {
    sqlx::query_as::<_, ConteRow>(&format!("SELECT {CONTE_COLONNES} FROM jeu.conte c WHERE c.id = $1"))
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))
}

async fn scenes_de(conn: &mut PgConnection, conte_id: Uuid) -> Result<Vec<SceneRow>, sqlx::Error> {
    sqlx::query_as::<_, SceneRow>(&format!(
        "SELECT {SCENE_COLONNES} FROM jeu.scene_conte s
          WHERE s.conte_id = $1 AND s.deleted_at IS NULL
          ORDER BY s.ordre"
    ))
    .bind(conte_id)
    .fetch_all(conn)
    .await
}

/// Pays de plusieurs contes, le principal d'abord.
async fn pays_des_contes(
    conn: &mut PgConnection,
    conte_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<PaysConte>>, sqlx::Error> {
    let lignes: Vec<(Uuid, String, String, bool)> = sqlx::query_as(
        "SELECT cp.conte_id, UPPER(p.code_iso2), p.nom, cp.principal
           FROM jeu.conte_pays cp JOIN shared.pays p ON p.id = cp.pays_id
          WHERE cp.conte_id = ANY($1)
          ORDER BY cp.conte_id, cp.principal DESC, p.nom",
    )
    .bind(conte_ids)
    .fetch_all(conn)
    .await?;
    let mut par_conte: HashMap<Uuid, Vec<PaysConte>> = HashMap::new();
    for (conte_id, iso, nom, principal) in lignes {
        par_conte.entry(conte_id).or_default().push(PaysConte { iso, nom, principal });
    }
    Ok(par_conte)
}

async fn fragments_de(conn: &mut PgConnection, scene_id: Uuid) -> Result<Vec<FragmentRow>, sqlx::Error> {
    sqlx::query_as::<_, FragmentRow>(&format!(
        "SELECT {FRAGMENT_COLONNES} FROM jeu.fragment_conte f {FRAGMENT_CASES_JOINTURE}
          WHERE f.scene_id = $1 ORDER BY f.ordre"
    ))
    .bind(scene_id)
    .fetch_all(conn)
    .await
}

async fn placements_de(conn: &mut PgConnection, scene_id: Uuid) -> Result<Vec<PlacementRow>, sqlx::Error> {
    sqlx::query_as::<_, PlacementRow>(&format!(
        "SELECT {PLACEMENT_COLONNES}
           FROM jeu.scene_personnage sp
           JOIN jeu.personnage_conte pe ON pe.id = sp.personnage_id AND pe.deleted_at IS NULL
          WHERE sp.scene_id = $1
          ORDER BY sp.u"
    ))
    .bind(scene_id)
    .fetch_all(conn)
    .await
}

async fn pari_de(conn: &mut PgConnection, scene_id: Uuid) -> Result<Option<PariRow>, sqlx::Error> {
    sqlx::query_as::<_, PariRow>(
        "SELECT id, question, suites, bonne_suite FROM jeu.pari_conte WHERE scene_id = $1",
    )
    .bind(scene_id)
    .fetch_optional(conn)
    .await
}

async fn details_de(conn: &mut PgConnection, scene_id: Uuid) -> Result<Vec<DetailRow>, sqlx::Error> {
    sqlx::query_as::<_, DetailRow>(&format!(
        "SELECT {DETAIL_COLONNES} FROM jeu.detail_conte d WHERE d.scene_id = $1 ORDER BY d.ordre, d.id"
    ))
    .bind(scene_id)
    .fetch_all(conn)
    .await
}

fn fragment_servi(f: &FragmentRow) -> Fragment {
    Fragment {
        ordre: f.ordre,
        moment: f.moment.clone(),
        texte: f.texte.clone(),
        texte_langue: f.texte_langue.clone(),
        audio_url: f.audio_url.clone(),
        audio_langue_url: f.audio_langue_url.clone(),
        cases: f
            .cases_url
            .iter()
            .enumerate()
            .map(|(i, url)| CaseConte {
                url: url.clone(),
                largeur: f.cases_largeur.get(i).copied().unwrap_or(1),
                hauteur: f.cases_hauteur.get(i).copied().unwrap_or(1),
                alt: f.cases_alt.get(i).cloned().unwrap_or_default(),
            })
            .collect(),
    }
}

fn personnage_servi(p: &PlacementRow) -> Personnage {
    Personnage {
        id: p.id,
        nom: p.nom.clone(),
        nom_langue: p.nom_langue.clone(),
        langue: p.langue.clone(),
        trait_: p.trait_.clone(),
        symbolique: p.symbolique.clone(),
        tradition: p.tradition.clone(),
        silhouette_url: p.silhouette_url.clone(),
        largeur: p.largeur,
        hauteur: p.hauteur,
        u: p.u,
        v: p.v,
        echelle: p.echelle,
        miroir: p.miroir,
    }
}

/// Crédits d'une scène : décor, silhouettes présentes, voix.
fn credits_scene(s: &SceneRow, placements: &[PlacementRow], fragments: &[FragmentRow]) -> Vec<Credit> {
    let mut credits = Vec::new();
    if let Some(auteur) = s.credit_auteur.clone().filter(|a| !a.trim().is_empty()) {
        credits.push(Credit {
            objet: "decor".into(),
            libelle: format!("Décor : {}", s.titre),
            auteur,
            licence: s.licence.clone(),
            source: s.credit_source_url.clone(),
        });
    }
    for p in placements {
        if let (Some(_), Some(auteur)) = (&p.silhouette_url, p.credit_auteur.clone()) {
            credits.push(Credit {
                objet: "silhouette".into(),
                libelle: format!("Silhouette : {}", p.nom),
                auteur,
                licence: p.licence.clone(),
                source: p.credit_source_url.clone(),
            });
        }
    }
    let mut cases_vues = HashSet::new();
    for f in fragments {
        for (i, auteur) in f.cases_credit.iter().enumerate() {
            if !auteur.trim().is_empty() && cases_vues.insert(auteur.clone()) {
                credits.push(Credit {
                    objet: "cases".into(),
                    libelle: "Cases illustrées".into(),
                    auteur: auteur.clone(),
                    licence: f.cases_licence.get(i).filter(|l| !l.is_empty()).cloned(),
                    source: None,
                });
            }
        }
    }
    let mut voix_vues = HashSet::new();
    for f in fragments {
        if f.audio_url.is_some() || f.audio_langue_url.is_some() {
            if let Some(auteur) = f.credit_voix.clone() {
                if voix_vues.insert(auteur.clone()) {
                    credits.push(Credit {
                        objet: "voix".into(),
                        libelle: "Voix".into(),
                        auteur,
                        licence: f.licence_voix.clone(),
                        source: None,
                    });
                }
            }
        }
    }
    credits
}

// ─── Lecture d'un membre ─────────────────────────────────────────────────────

async fn lecture_verrouillee(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<LectureRow, ApiErreur> {
    let l = sqlx::query_as::<_, LectureRow>(&format!(
        "SELECT {LECTURE_COLONNES} FROM jeu.lecture_conte l WHERE l.id = $1 FOR UPDATE"
    ))
    .bind(lecture_id)
    .fetch_optional(conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Lecture introuvable".into()))?;
    if l.utilisateur_id != utilisateur_id {
        return Err(ApiErreur::AccesInterdit("Cette lecture n'est pas la vôtre".into()));
    }
    Ok(l)
}

async fn lecture_en_cours(
    conn: &mut PgConnection,
    conte_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<Option<LectureRow>, sqlx::Error> {
    sqlx::query_as::<_, LectureRow>(&format!(
        "SELECT {LECTURE_COLONNES} FROM jeu.lecture_conte l
          WHERE l.conte_id = $1 AND l.utilisateur_id = $2 AND l.etat = 'en_cours'"
    ))
    .bind(conte_id)
    .bind(utilisateur_id)
    .fetch_optional(conn)
    .await
}

async fn scenes_franchies(conn: &mut PgConnection, lecture_id: Uuid) -> Result<HashSet<Uuid>, sqlx::Error> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT scene_id FROM jeu.scene_lecture WHERE lecture_id = $1 AND franchie_at IS NOT NULL",
    )
    .bind(lecture_id)
    .fetch_all(conn)
    .await?;
    Ok(ids.into_iter().collect())
}

/// La série du quiz d'un conte : d'abord les épreuves dérivées du conte, dans
/// l'ordre des formes, puis les épreuves saisies liées à la main ; toutes
/// servables, sans doublon, `QUIZ_MAX` au plus (R2).
pub async fn serie_quiz(conn: &mut PgConnection, conte_id: Uuid) -> Result<Vec<Uuid>, sqlx::Error> {
    let derivees: Vec<Uuid> = sqlx::query_scalar(&format!(
        "SELECT e.id {SERVABLE_CONTE_SQL}
            AND e.type_source = 'conte' AND e.source_id = $1
          ORDER BY array_position(ARRAY['conte_ordre_scenes', 'conte_paires_personnages',
                                        'conte_morale', 'conte_peuple_carte']::text[], e.forme::text),
                   e.created_at"
    ))
    .bind(conte_id)
    .fetch_all(&mut *conn)
    .await?;
    let liees: Vec<Uuid> = sqlx::query_scalar(&format!(
        "SELECT e.id {SERVABLE_CONTE_SQL}
            AND e.id IN (SELECT ce.epreuve_id FROM jeu.conte_epreuve ce WHERE ce.conte_id = $1)
          ORDER BY (SELECT ce.ordre FROM jeu.conte_epreuve ce WHERE ce.conte_id = $1 AND ce.epreuve_id = e.id)"
    ))
    .bind(conte_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut serie = Vec::new();
    for id in derivees.into_iter().chain(liees) {
        if !serie.contains(&id) && serie.len() < QUIZ_MAX {
            serie.push(id);
        }
    }
    Ok(serie)
}

/// Ouvre une lecture, ou reprend celle qui est en cours. Fige la série du quiz
/// dans une partie de cadre `conte`.
pub async fn ouvrir_ou_reprendre(
    conn: &mut PgConnection,
    conte_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<LectureRow, ApiErreur> {
    exiger_servable(&mut *conn, conte_id).await?;

    if let Some(l) = lecture_en_cours(&mut *conn, conte_id, utilisateur_id).await? {
        return Ok(l);
    }

    let serie = serie_quiz(&mut *conn, conte_id).await?;
    if serie.len() < QUIZ_MIN {
        return Err(ApiErreur::Conflit("Ce conte n'a pas encore son quiz".into()));
    }

    sqlx::query("INSERT INTO jeu.joueur (utilisateur_id) VALUES ($1) ON CONFLICT (utilisateur_id) DO NOTHING")
        .bind(utilisateur_id)
        .execute(&mut *conn)
        .await?;

    // Course entre deux onglets : l'index unique partiel garde une seule
    // lecture en cours ; le perdant relit celle du gagnant.
    let cree: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO jeu.lecture_conte (utilisateur_id, conte_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(utilisateur_id)
    .bind(conte_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(lecture_id) = cree else {
        return lecture_en_cours(&mut *conn, conte_id, utilisateur_id)
            .await?
            .ok_or_else(|| ApiErreur::Conflit("Conte déjà ouvert ailleurs, réessayez".into()));
    };

    let partie_id: Uuid = sqlx::query_scalar(
        "INSERT INTO jeu.partie (utilisateur_id, module_code, cadre, epreuve_ids)
         VALUES ($1, 'contes', 'conte', $2) RETURNING id",
    )
    .bind(utilisateur_id)
    .bind(&serie)
    .fetch_one(&mut *conn)
    .await?;
    sqlx::query("UPDATE jeu.lecture_conte SET partie_id = $2 WHERE id = $1")
        .bind(lecture_id)
        .bind(partie_id)
        .execute(&mut *conn)
        .await?;

    lecture_verrouillee(&mut *conn, lecture_id, utilisateur_id).await
}

/// Rang (1…n) de la première scène non franchie, `n + 1` si toutes le sont.
fn rang_courant(scenes: &[SceneRow], franchies: &HashSet<Uuid>) -> i64 {
    scenes
        .iter()
        .position(|s| !franchies.contains(&s.id))
        .map(|i| i as i64 + 1)
        .unwrap_or(scenes.len() as i64 + 1)
}

pub async fn etat_lecture(conn: &mut PgConnection, l: &LectureRow) -> Result<EtatLecture, ApiErreur> {
    let conte = conte_par_id(&mut *conn, l.conte_id).await?;
    let scenes = scenes_de(&mut *conn, l.conte_id).await?;
    let franchies = scenes_franchies(&mut *conn, l.id).await?;
    let (total_quiz, termine): (i64, bool) = match l.partie_id {
        Some(p) => sqlx::query_as(
            "SELECT cardinality(epreuve_ids)::bigint, etat <> 'en_cours' FROM jeu.partie WHERE id = $1",
        )
        .bind(p)
        .fetch_optional(&mut *conn)
        .await?
        .unwrap_or((0, true)),
        None => (0, true),
    };
    Ok(EtatLecture {
        lecture_id: l.id,
        conte_id: l.conte_id,
        slug: conte.slug,
        etat: l.etat.clone(),
        scene_courante: rang_courant(&scenes, &franchies),
        total: scenes.len() as i64,
        partie_id: l.partie_id,
        quiz: QuizEtat { total: total_quiz, termine },
    })
}

/// Ce qu'un membre en lecture a déjà fait dans une scène.
struct SuiviScene {
    pari_choix: Option<i16>,
    details: HashMap<Uuid, String>,
    essais_manques: i16,
}

async fn suivi_scene(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    scene_id: Uuid,
    pari: Option<&PariRow>,
) -> Result<SuiviScene, sqlx::Error> {
    let pari_choix = match pari {
        Some(p) => sqlx::query_scalar("SELECT choix FROM jeu.pari_lecture WHERE lecture_id = $1 AND pari_id = $2")
            .bind(lecture_id)
            .bind(p.id)
            .fetch_optional(&mut *conn)
            .await?,
        None => None,
    };
    let details: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT dl.detail_id, dl.issue FROM jeu.detail_lecture dl
           JOIN jeu.detail_conte d ON d.id = dl.detail_id
          WHERE dl.lecture_id = $1 AND d.scene_id = $2",
    )
    .bind(lecture_id)
    .bind(scene_id)
    .fetch_all(&mut *conn)
    .await?;
    let essais_manques: i16 = sqlx::query_scalar(
        "SELECT essais_manques FROM jeu.scene_lecture WHERE lecture_id = $1 AND scene_id = $2",
    )
    .bind(lecture_id)
    .bind(scene_id)
    .fetch_optional(&mut *conn)
    .await?
    .unwrap_or(0);
    Ok(SuiviScene { pari_choix, details: details.into_iter().collect(), essais_manques })
}

/// Compose une scène pour l'écran. Sans `suivi` (veillée), tout est servi
/// sauf les détails cachés ; avec `suivi` (lecture), les secrets restent
/// cachés jusqu'au geste du joueur.
async fn composer_scene(
    conn: &mut PgConnection,
    s: &SceneRow,
    total: i64,
    suivi: Option<(&SuiviScene, bool)>,
) -> Result<SceneServie, ApiErreur> {
    let fragments = fragments_de(&mut *conn, s.id).await?;
    let placements = placements_de(&mut *conn, s.id).await?;
    let pari = pari_de(&mut *conn, s.id).await?;
    let credits = credits_scene(s, &placements, &fragments);

    let pari_fait = match (&suivi, &pari) {
        (Some((sv, _)), Some(_)) => sv.pari_choix.is_some(),
        _ => true,
    };
    let fragments_servis = fragments
        .iter()
        .filter(|f| pari_fait || f.moment != "apres_pari")
        .map(fragment_servi)
        .collect();

    let pari_servi = pari.as_ref().map(|p| PariServi {
        question: p.question.clone(),
        suites: p.suites.clone(),
        vraie: if pari_fait { Some(p.bonne_suite) } else { None },
        mon_choix: suivi.as_ref().and_then(|(sv, _)| sv.pari_choix),
    });

    let (details, essais_manques, peut_passer, franchie) = match suivi {
        Some((sv, franchie)) => {
            let lignes = details_de(&mut *conn, s.id).await?;
            let servis = lignes
                .into_iter()
                .map(|d| {
                    let issue = sv.details.get(&d.id).map(String::as_str);
                    let revele = issue.is_some();
                    DetailServi {
                        id: d.id,
                        indice: d.indice,
                        indice_renforce: if sv.essais_manques >= SEUIL_INDICE_RENFORCE || revele {
                            d.indice_renforce
                        } else {
                            None
                        },
                        trouve: issue == Some("trouve"),
                        passe: issue == Some("passe"),
                        position: revele.then_some(Position { u: d.u, v: d.v }),
                        libelle: revele.then_some(d.libelle),
                        explication: revele.then_some(d.explication),
                    }
                })
                .collect();
            (Some(servis), Some(sv.essais_manques), Some(sv.essais_manques >= SEUIL_PASSER), franchie)
        }
        None => (None, None, None, false),
    };

    Ok(SceneServie {
        id: s.id,
        rang: s.ordre,
        total,
        titre: s.titre.clone(),
        texte_alternatif: s.texte_alternatif.clone(),
        couches: Couches { fond: s.fond_url.clone(), milieu: s.milieu_url.clone(), avant: s.avant_url.clone() },
        largeur: s.largeur,
        hauteur: s.hauteur,
        personnages: placements.iter().map(personnage_servi).collect(),
        fragments: fragments_servis,
        savez_vous: s.savez_vous.clone().filter(|t| !t.trim().is_empty()).map(|texte| SavezVous {
            texte,
            mot: s.savez_vous_mot.clone(),
            traduction: s.savez_vous_traduction.clone(),
        }),
        pari: pari_servi,
        details,
        essais_manques,
        peut_passer,
        franchie,
        credits,
    })
}

/// GET …/lectures/{lid}/scenes/{rang} : une scène franchie ou la scène
/// courante, jamais au-delà (la suivante trahirait la suite d'un pari).
pub async fn scene_membre(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    rang: i64,
    utilisateur_id: Uuid,
) -> Result<SceneServie, ApiErreur> {
    let l = lecture_verrouillee(&mut *conn, lecture_id, utilisateur_id).await?;
    let scenes = scenes_de(&mut *conn, l.conte_id).await?;
    let franchies = scenes_franchies(&mut *conn, l.id).await?;
    let courant = rang_courant(&scenes, &franchies);
    if rang < 1 || rang > scenes.len() as i64 {
        return Err(ApiErreur::NonTrouve("Scène introuvable".into()));
    }
    if rang > courant {
        return Err(ApiErreur::Conflit("Cette scène n'est pas encore ouverte".into()));
    }
    let s = &scenes[(rang - 1) as usize];
    sqlx::query("INSERT INTO jeu.scene_lecture (lecture_id, scene_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(l.id)
        .bind(s.id)
        .execute(&mut *conn)
        .await?;
    let pari = pari_de(&mut *conn, s.id).await?;
    let suivi = suivi_scene(&mut *conn, l.id, s.id, pari.as_ref()).await?;
    composer_scene(&mut *conn, s, scenes.len() as i64, Some((&suivi, franchies.contains(&s.id)))).await
}

/// La lecture en cours et la scène demandée, qui doit être la scène courante.
async fn exiger_scene_courante(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    scene_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<(LectureRow, SceneRow), ApiErreur> {
    let l = lecture_verrouillee(&mut *conn, lecture_id, utilisateur_id).await?;
    if l.etat != "en_cours" {
        return Err(ApiErreur::Conflit("Ce conte est terminé".into()));
    }
    let scenes = scenes_de(&mut *conn, l.conte_id).await?;
    let franchies = scenes_franchies(&mut *conn, l.id).await?;
    let courante = scenes
        .into_iter()
        .find(|s| !franchies.contains(&s.id))
        .ok_or_else(|| ApiErreur::Conflit("Toutes les scènes sont franchies : jouez le quiz".into()))?;
    if courante.id != scene_id {
        return Err(ApiErreur::Conflit("Cette scène n'est pas la scène en cours".into()));
    }
    sqlx::query("INSERT INTO jeu.scene_lecture (lecture_id, scene_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        .bind(l.id)
        .bind(scene_id)
        .execute(&mut *conn)
        .await?;
    Ok((l, courante))
}

// ─── Pari ────────────────────────────────────────────────────────────────────

/// Enregistre le choix du joueur et révèle la vraie suite. Le premier choix
/// est définitif : un second envoi reçoit la même révélation, `deja_fait`.
pub async fn parier(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    scene_id: Uuid,
    choix: i16,
    utilisateur_id: Uuid,
) -> Result<RevelationPari, ApiErreur> {
    let l = lecture_verrouillee(&mut *conn, lecture_id, utilisateur_id).await?;
    let pari = pari_de(&mut *conn, scene_id)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Cette scène n'a pas de pari".into()))?;
    let scene_du_conte: bool =
        sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM jeu.scene_conte WHERE id = $1 AND conte_id = $2)")
            .bind(scene_id)
            .bind(l.conte_id)
            .fetch_one(&mut *conn)
            .await?;
    if !scene_du_conte {
        return Err(ApiErreur::NonTrouve("Scène introuvable".into()));
    }

    let deja: Option<i16> =
        sqlx::query_scalar("SELECT choix FROM jeu.pari_lecture WHERE lecture_id = $1 AND pari_id = $2")
            .bind(l.id)
            .bind(pari.id)
            .fetch_optional(&mut *conn)
            .await?;
    let (mon_choix, deja_fait) = match deja {
        Some(c) => (c, true),
        None => {
            // Un pari se fait sur la scène en cours, pas en avance.
            exiger_scene_courante(&mut *conn, lecture_id, scene_id, utilisateur_id).await?;
            if choix < 1 || choix as usize > pari.suites.len() {
                return Err(ApiErreur::Validation("Choix hors des suites proposées".into()));
            }
            sqlx::query(
                "INSERT INTO jeu.pari_lecture (lecture_id, pari_id, choix, juste) VALUES ($1, $2, $3, $4)
                 ON CONFLICT DO NOTHING",
            )
            .bind(l.id)
            .bind(pari.id)
            .bind(choix)
            .bind(choix == pari.bonne_suite)
            .execute(&mut *conn)
            .await?;
            (choix, false)
        }
    };

    let fragments_apres = fragments_de(&mut *conn, scene_id)
        .await?
        .iter()
        .filter(|f| f.moment == "apres_pari")
        .map(fragment_servi)
        .collect();
    Ok(RevelationPari {
        juste: mon_choix == pari.bonne_suite,
        vraie: pari.bonne_suite,
        suite: pari.suites[(pari.bonne_suite - 1) as usize].clone(),
        deja_fait,
        mon_choix,
        fragments_apres,
    })
}

// ─── Viser, passer ───────────────────────────────────────────────────────────

/// Une visée sur le plan médian : le détail non traité le plus proche dans sa
/// tolérance est trouvé ; sinon la visée compte comme manquée.
pub async fn viser(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    scene_id: Uuid,
    u: f32,
    v: f32,
    utilisateur_id: Uuid,
) -> Result<ResultatVisee, ApiErreur> {
    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) || u.is_nan() || v.is_nan() {
        return Err(ApiErreur::Validation("Visée hors de la scène".into()));
    }
    let (l, scene) = exiger_scene_courante(&mut *conn, lecture_id, scene_id, utilisateur_id).await?;
    let essais: i16 = sqlx::query_scalar(
        "SELECT essais_manques FROM jeu.scene_lecture WHERE lecture_id = $1 AND scene_id = $2 FOR UPDATE",
    )
    .bind(l.id)
    .bind(scene_id)
    .fetch_one(&mut *conn)
    .await?;
    if essais >= SEUIL_PASSER {
        return Err(ApiErreur::Conflit(
            "Plus de visée possible dans cette scène : passez le détail ou continuez".into(),
        ));
    }

    let details = details_de(&mut *conn, scene_id).await?;
    let traites: HashSet<Uuid> = sqlx::query_scalar("SELECT detail_id FROM jeu.detail_lecture WHERE lecture_id = $1")
        .bind(l.id)
        .fetch_all(&mut *conn)
        .await?
        .into_iter()
        .collect();
    let touche = details
        .into_iter()
        .filter(|d| !traites.contains(&d.id))
        .map(|d| {
            let dist = distance("photo", scene.largeur, scene.hauteur, d.u, d.v, u, v);
            (d, dist)
        })
        .filter(|(d, dist)| *dist <= d.tolerance as f64)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(d, _)| d);

    match touche {
        Some(d) => {
            sqlx::query(
                "INSERT INTO jeu.detail_lecture (lecture_id, detail_id, issue) VALUES ($1, $2, 'trouve')
                 ON CONFLICT DO NOTHING",
            )
            .bind(l.id)
            .bind(d.id)
            .execute(&mut *conn)
            .await?;
            Ok(ResultatVisee {
                trouve: true,
                detail: Some(DetailRevele {
                    id: d.id,
                    libelle: d.libelle,
                    explication: d.explication,
                    position: Position { u: d.u, v: d.v },
                }),
                essais_manques: essais,
                peut_passer: essais >= SEUIL_PASSER,
            })
        }
        None => {
            let essais = essais + 1;
            sqlx::query("UPDATE jeu.scene_lecture SET essais_manques = $3 WHERE lecture_id = $1 AND scene_id = $2")
                .bind(l.id)
                .bind(scene_id)
                .bind(essais)
                .execute(&mut *conn)
                .await?;
            Ok(ResultatVisee { trouve: false, detail: None, essais_manques: essais, peut_passer: essais >= SEUIL_PASSER })
        }
    }
}

/// Passe un détail après `SEUIL_PASSER` visées manquées : il compte comme
/// manqué, et sa position est révélée.
pub async fn passer_detail(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    detail_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<DetailRevele, ApiErreur> {
    let d = sqlx::query_as::<_, DetailRow>(&format!("SELECT {DETAIL_COLONNES} FROM jeu.detail_conte d WHERE d.id = $1"))
        .bind(detail_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or_else(|| ApiErreur::NonTrouve("Détail introuvable".into()))?;
    let (l, _) = exiger_scene_courante(&mut *conn, lecture_id, d.scene_id, utilisateur_id).await?;
    let essais: i16 = sqlx::query_scalar(
        "SELECT essais_manques FROM jeu.scene_lecture WHERE lecture_id = $1 AND scene_id = $2",
    )
    .bind(l.id)
    .bind(d.scene_id)
    .fetch_one(&mut *conn)
    .await?;
    if essais < SEUIL_PASSER {
        return Err(ApiErreur::Conflit("Cherchez encore un peu avant de passer".into()));
    }
    sqlx::query(
        "INSERT INTO jeu.detail_lecture (lecture_id, detail_id, issue) VALUES ($1, $2, 'passe')
         ON CONFLICT DO NOTHING",
    )
    .bind(l.id)
    .bind(d.id)
    .execute(&mut *conn)
    .await?;
    Ok(DetailRevele { id: d.id, libelle: d.libelle, explication: d.explication, position: Position { u: d.u, v: d.v } })
}

// ─── Franchir, terminer ──────────────────────────────────────────────────────

pub async fn franchir(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    scene_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<EtatLecture, ApiErreur> {
    let (l, _) = exiger_scene_courante(&mut *conn, lecture_id, scene_id, utilisateur_id).await?;
    let pari = pari_de(&mut *conn, scene_id).await?;
    let suivi = suivi_scene(&mut *conn, l.id, scene_id, pari.as_ref()).await?;
    if pari.is_some() && suivi.pari_choix.is_none() {
        return Err(ApiErreur::Conflit("Faites d'abord votre pari sur la suite".into()));
    }
    let details = details_de(&mut *conn, scene_id).await?;
    if details.iter().any(|d| !suivi.details.contains_key(&d.id)) {
        return Err(ApiErreur::Conflit("Trouvez d'abord les détails de cette scène".into()));
    }
    sqlx::query(
        "UPDATE jeu.scene_lecture SET franchie_at = NOW()
          WHERE lecture_id = $1 AND scene_id = $2 AND franchie_at IS NULL",
    )
    .bind(l.id)
    .bind(scene_id)
    .execute(&mut *conn)
    .await?;
    etat_lecture(&mut *conn, &l).await
}

/// Morale, proverbe, formule de clôture, variantes et crédits de tout le conte.
pub async fn fin_conte(conn: &mut PgConnection, conte: &ConteRow) -> Result<FinConte, ApiErreur> {
    let proverbe = match conte.proverbe_id {
        Some(id) => sqlx::query_as::<_, (Uuid, String, Option<String>)>(
            "SELECT id, contenu, groupe_ethnique FROM culture.codimoi
              WHERE id = $1 AND etat = 'publie' AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&mut *conn)
        .await?
        .map(|(id, contenu, peuple)| ProverbeLie { id, contenu, peuple }),
        None => None,
    };

    let variantes_lignes: Vec<(Uuid, String, String, String)> = sqlx::query_as(
        "SELECT id, peuple, resume, source FROM jeu.variante_conte WHERE conte_id = $1 ORDER BY ordre, id",
    )
    .bind(conte.id)
    .fetch_all(&mut *conn)
    .await?;
    let ids: Vec<Uuid> = variantes_lignes.iter().map(|v| v.0).collect();
    let pays_variantes: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT vp.variante_id, UPPER(p.code_iso2), p.nom
           FROM jeu.variante_pays vp JOIN shared.pays p ON p.id = vp.pays_id
          WHERE vp.variante_id = ANY($1) ORDER BY p.nom",
    )
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await?;
    let variantes = variantes_lignes
        .into_iter()
        .map(|(id, peuple, resume, source)| Variante {
            peuple,
            resume,
            source,
            pays: pays_variantes
                .iter()
                .filter(|(v, _, _)| *v == id)
                .map(|(_, iso, nom)| PaysConte { iso: iso.clone(), nom: nom.clone(), principal: false })
                .collect(),
        })
        .collect();

    let mut credits = Vec::new();
    for s in scenes_de(&mut *conn, conte.id).await? {
        let placements = placements_de(&mut *conn, s.id).await?;
        let fragments = fragments_de(&mut *conn, s.id).await?;
        for c in credits_scene(&s, &placements, &fragments) {
            if !credits.iter().any(|x: &Credit| x.objet == c.objet && x.auteur == c.auteur && x.libelle == c.libelle) {
                credits.push(c);
            }
        }
    }
    let pays = pays_des_contes(&mut *conn, &[conte.id]).await?.remove(&conte.id).unwrap_or_default();

    Ok(FinConte {
        morale: conte.morale.clone(),
        proverbe,
        formule_cloture: conte.formule_cloture.clone(),
        formule_cloture_langue: conte.formule_cloture_langue.clone(),
        pays,
        variantes,
        credits,
    })
}

/// Clôt la lecture : étoiles, primes idempotentes, bilan.
///
/// Rejouable : une lecture déjà terminée renvoie son bilan sans rien
/// créditer. Renvoie aussi `true` si cet appel est la PREMIÈRE complétion du
/// conte par le membre (pour l'engagement, après le COMMIT).
pub async fn terminer(
    conn: &mut PgConnection,
    lecture_id: Uuid,
    utilisateur_id: Uuid,
) -> Result<(BilanConte, bool), ApiErreur> {
    let mut l = lecture_verrouillee(&mut *conn, lecture_id, utilisateur_id).await?;
    let conte = conte_par_id(&mut *conn, l.conte_id).await?;
    let mut premiere = false;
    let mut gain = GainConte { prime_completion: 0, prime_etoiles: 0, total: 0 };

    if l.etat == "en_cours" {
        let scenes = scenes_de(&mut *conn, l.conte_id).await?;
        let franchies = scenes_franchies(&mut *conn, l.id).await?;
        if scenes.iter().any(|s| !franchies.contains(&s.id)) {
            return Err(ApiErreur::Conflit("Il reste des scènes à écouter".into()));
        }
        let (taille_serie, partie_close): (i64, bool) = match l.partie_id {
            Some(p) => sqlx::query_as(
                "SELECT cardinality(epreuve_ids)::bigint, etat <> 'en_cours' FROM jeu.partie WHERE id = $1",
            )
            .bind(p)
            .fetch_one(&mut *conn)
            .await?,
            None => (0, true),
        };
        if !partie_close {
            return Err(ApiErreur::Conflit("Terminez d'abord le quiz du conte".into()));
        }

        // Quiz : une épreuve injouable sort du compte ; une épreuve non
        // présentée (quiz abandonné) compte comme manquée.
        let (bonnes_quiz, injouables): (i64, i64) = match l.partie_id {
            Some(p) => sqlx::query_as(
                "SELECT COUNT(*) FILTER (WHERE issue = 'bonne'), COUNT(*) FILTER (WHERE issue = 'injouable')
                   FROM jeu.reponse WHERE partie_id = $1",
            )
            .bind(p)
            .fetch_one(&mut *conn)
            .await?,
            None => (0, 0),
        };
        // Détails : passés = manqués.
        let (details_total, details_trouves): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(d.id), COUNT(dl.detail_id) FILTER (WHERE dl.issue = 'trouve')
               FROM jeu.detail_conte d
               JOIN jeu.scene_conte s ON s.id = d.scene_id AND s.deleted_at IS NULL
               LEFT JOIN jeu.detail_lecture dl ON dl.detail_id = d.id AND dl.lecture_id = $2
              WHERE s.conte_id = $1",
        )
        .bind(l.conte_id)
        .bind(l.id)
        .fetch_one(&mut *conn)
        .await?;
        let (paris_faits, paris_justes): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*), COUNT(*) FILTER (WHERE juste) FROM jeu.pari_lecture WHERE lecture_id = $1",
        )
        .bind(l.id)
        .fetch_one(&mut *conn)
        .await?;

        let comptees = (taille_serie - injouables).max(0) + details_total;
        let bonnes = bonnes_quiz + details_trouves;
        let etoiles = if comptees == 0 { 3 } else { jeu_tour::etoiles(bonnes, comptees) };

        premiere = !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM jeu.lecture_conte
                            WHERE utilisateur_id = $1 AND conte_id = $2 AND etat = 'terminee')",
        )
        .bind(utilisateur_id)
        .bind(l.conte_id)
        .fetch_one(&mut *conn)
        .await?;

        sqlx::query(
            "UPDATE jeu.lecture_conte
                SET etat = 'terminee', terminee_at = NOW(), etoiles = $2, bonnes = $3, comptees = $4,
                    paris_justes = $5, paris_faits = $6
              WHERE id = $1",
        )
        .bind(l.id)
        .bind(etoiles)
        .bind(bonnes as i16)
        .bind(comptees as i16)
        .bind(paris_justes as i16)
        .bind(paris_faits as i16)
        .execute(&mut *conn)
        .await?;
        l.etat = "terminee".into();
        l.etoiles = Some(etoiles);
        l.bonnes = Some(bonnes as i16);
        l.comptees = Some(comptees as i16);
        l.paris_justes = Some(paris_justes as i16);
        l.paris_faits = Some(paris_faits as i16);

        let (prime, prime_etoile): (i16, i16) =
            sqlx::query_as("SELECT prime_conte, prime_etoile_conte FROM jeu.regles WHERE id")
                .fetch_one(&mut *conn)
                .await?;
        let cle = format!("conte:{utilisateur_id}:{}", l.conte_id);
        if moteur::crediter(&mut *conn, utilisateur_id, prime as i32, "conte", l.conte_id, Some("contes"), &cle).await? {
            gain.prime_completion = prime as i32;
        }
        for k in 1..=etoiles {
            let cle = format!("conte:{utilisateur_id}:{}:{k}", l.conte_id);
            if moteur::crediter(&mut *conn, utilisateur_id, prime_etoile as i32, "conte", l.conte_id, Some("contes"), &cle)
                .await?
            {
                gain.prime_etoiles += prime_etoile as i32;
            }
        }
        gain.total = gain.prime_completion + gain.prime_etoiles;
    }

    let meilleures: i16 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(etoiles), 0)::smallint FROM jeu.lecture_conte
          WHERE utilisateur_id = $1 AND conte_id = $2 AND etat = 'terminee'",
    )
    .bind(utilisateur_id)
    .bind(l.conte_id)
    .fetch_one(&mut *conn)
    .await?;
    let fin = fin_conte(&mut *conn, &conte).await?;

    Ok((
        BilanConte {
            conte_id: conte.id,
            slug: conte.slug,
            titre: conte.titre,
            etoiles: l.etoiles.unwrap_or(0),
            bonnes: l.bonnes.unwrap_or(0),
            comptees: l.comptees.unwrap_or(0),
            paris_justes: l.paris_justes.unwrap_or(0),
            paris_faits: l.paris_faits.unwrap_or(0),
            gain,
            premiere_completion: premiere,
            meilleures_etoiles: meilleures,
            fin,
        },
        premiere,
    ))
}

// ─── Lecture publique : liste, présentation, veillée ─────────────────────────

#[derive(sqlx::FromRow)]
struct ConteListeRow {
    id: Uuid,
    slug: String,
    titre: String,
    accroche: Option<String>,
    vignette_url: Option<String>,
    peuple: Option<String>,
    langue: Option<String>,
    region: Option<String>,
    duree_minutes: i16,
    nombre_scenes: i64,
    mes_etoiles: Option<i16>,
}

const LISTE_SQL: &str = "
    SELECT c.id, c.slug, c.titre, c.accroche, c.vignette_url, c.peuple, c.langue, c.region, c.duree_minutes,
           (SELECT COUNT(*) FROM jeu.scene_conte s WHERE s.conte_id = c.id AND s.deleted_at IS NULL) AS nombre_scenes,
           (SELECT MAX(l.etoiles) FROM jeu.lecture_conte l
             WHERE l.conte_id = c.id AND l.utilisateur_id = $1 AND l.etat = 'terminee') AS mes_etoiles
      FROM jeu.conte c
     WHERE jeu.conte_servable(c.id)";

/// Région d'un conte : celle saisie, sinon celle de son pays principal.
fn region_du_conte(region: &Option<String>, pays: &[PaysConte]) -> Option<String> {
    region.clone().or_else(|| {
        pays.iter().find(|p| p.principal).or(pays.first()).and_then(|p| zone_du_pays(&p.iso)).map(str::to_string)
    })
}

/// Les contes servables, filtrés. `utilisateur_id` : pour `mes_etoiles`.
pub async fn lister(
    conn: &mut PgConnection,
    utilisateur_id: Option<Uuid>,
    pays: Option<&str>,
    region: Option<&str>,
    langue: Option<&str>,
) -> Result<ListeContes, ApiErreur> {
    let lignes = sqlx::query_as::<_, ConteListeRow>(&format!("{LISTE_SQL} ORDER BY c.titre"))
        .bind(utilisateur_id)
        .fetch_all(&mut *conn)
        .await?;
    let ids: Vec<Uuid> = lignes.iter().map(|l| l.id).collect();
    let mut pays_par_conte = pays_des_contes(&mut *conn, &ids).await?;

    let mut par_pays = BTreeMap::new();
    let mut langues: Vec<String> = Vec::new();
    for l in &lignes {
        for p in pays_par_conte.get(&l.id).map(Vec::as_slice).unwrap_or(&[]) {
            *par_pays.entry(p.iso.clone()).or_insert(0i64) += 1;
        }
        if let Some(lg) = &l.langue {
            if !langues.contains(lg) {
                langues.push(lg.clone());
            }
        }
    }
    langues.sort();

    let contes = lignes
        .into_iter()
        .map(|l| {
            let pays_conte = pays_par_conte.remove(&l.id).unwrap_or_default();
            ConteListe {
                region: region_du_conte(&l.region, &pays_conte),
                id: l.id,
                slug: l.slug,
                titre: l.titre,
                accroche: l.accroche,
                vignette_url: l.vignette_url,
                peuple: l.peuple,
                langue: l.langue,
                pays: pays_conte,
                duree_minutes: l.duree_minutes,
                nombre_scenes: l.nombre_scenes,
                mes_etoiles: l.mes_etoiles,
            }
        })
        .filter(|c| pays.map(|p| c.pays.iter().any(|x| x.iso.eq_ignore_ascii_case(p))).unwrap_or(true))
        .filter(|c| region.map(|r| c.region.as_deref() == Some(r)).unwrap_or(true))
        .filter(|c| langue.map(|lg| c.langue.as_deref().map(|x| x.eq_ignore_ascii_case(lg)) == Some(true)).unwrap_or(true))
        .collect();
    Ok(ListeContes { par_pays, langues, contes })
}

/// Présentation d'un conte servable avant de le commencer : provenance et
/// relecture, ni scène ni crédit de décor.
pub async fn presentation(
    conn: &mut PgConnection,
    slug: &str,
    utilisateur_id: Option<Uuid>,
) -> Result<ContePresentation, ApiErreur> {
    let c = sqlx::query_as::<_, ConteRow>(&format!(
        "SELECT {CONTE_COLONNES} FROM jeu.conte c
          WHERE c.slug = $1 AND c.deleted_at IS NULL AND jeu.conte_servable(c.id)"
    ))
    .bind(slug)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))?;

    let nombre_scenes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM jeu.scene_conte WHERE conte_id = $1 AND deleted_at IS NULL")
            .bind(c.id)
            .fetch_one(&mut *conn)
            .await?;
    let nombre_quiz = serie_quiz(&mut *conn, c.id).await?.len() as i64;
    let pays = pays_des_contes(&mut *conn, &[c.id]).await?.remove(&c.id).unwrap_or_default();
    let relecture = derniere_approbation(&mut *conn, c.id).await?;

    let mut ma_lecture = None;
    let mut terminee = false;
    if let Some(uid) = utilisateur_id {
        if let Some(l) = lecture_en_cours(&mut *conn, c.id, uid).await? {
            let franchies = scenes_franchies(&mut *conn, l.id).await?.len() as i64;
            ma_lecture = Some(LectureResumee { id: l.id, etat: l.etat, scenes_franchies: franchies });
        }
        terminee = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM jeu.lecture_conte
                            WHERE conte_id = $1 AND utilisateur_id = $2 AND etat = 'terminee')",
        )
        .bind(c.id)
        .bind(uid)
        .fetch_one(&mut *conn)
        .await?;
    }

    Ok(ContePresentation {
        id: c.id,
        slug: c.slug,
        titre: c.titre,
        accroche: c.accroche,
        couverture_url: c.couverture_url,
        vignette_url: c.vignette_url,
        duree_minutes: c.duree_minutes,
        nombre_scenes,
        nombre_quiz,
        provenance: Provenance {
            peuple: c.peuple,
            langue: c.langue,
            region: region_du_conte(&c.region, &pays),
            pays,
            type_source: c.type_source,
            references_sources: c.references_sources,
            auteur_reecriture: c.auteur_reecriture,
            conteur: c.conteur,
            collecteur: c.collecteur,
            date_collecte: c.date_collecte,
            licence_texte: c.licence_texte,
            contexte_recit: c.contexte_recit,
            formule_ouverture: c.formule_ouverture,
            formule_ouverture_langue: c.formule_ouverture_langue,
            formule_cloture: c.formule_cloture,
            formule_cloture_langue: c.formule_cloture_langue,
        },
        relecture,
        ma_lecture,
        terminee,
    })
}

/// Une page de la veillée (FR-024) : la scène `rang` entière (suite des paris
/// comprise, détails cachés exclus), ou la fin du conte quand `rang = n + 1`.
///
/// Ouverte à tous pour un conte servable. Le membre qui a TERMINÉ un conte
/// peut aussi le réécouter s'il a été modifié depuis, tant qu'il n'est pas
/// retiré. Rien n'est écrit : écouter n'est pas jouer.
pub async fn veillee(
    conn: &mut PgConnection,
    slug: &str,
    rang: i64,
    utilisateur_id: Option<Uuid>,
) -> Result<PageVeillee, ApiErreur> {
    let c = sqlx::query_as::<_, ConteRow>(&format!(
        "SELECT {CONTE_COLONNES} FROM jeu.conte c
          WHERE c.slug = $1 AND c.deleted_at IS NULL
            AND (jeu.conte_servable(c.id)
                 OR (c.etat <> 'retire' AND EXISTS (
                        SELECT 1 FROM jeu.lecture_conte l
                         WHERE l.conte_id = c.id AND l.utilisateur_id = $2 AND l.etat = 'terminee')))"
    ))
    .bind(slug)
    .bind(utilisateur_id)
    .fetch_optional(&mut *conn)
    .await?
    .ok_or_else(|| ApiErreur::NonTrouve("Conte introuvable".into()))?;

    let scenes = scenes_de(&mut *conn, c.id).await?;
    let total = scenes.len() as i64;
    if rang < 1 || rang > total + 1 {
        return Err(ApiErreur::NonTrouve("Scène introuvable".into()));
    }
    if rang == total + 1 {
        return Ok(PageVeillee { rang, total, scene: None, fin: Some(fin_conte(&mut *conn, &c).await?) });
    }
    let scene = composer_scene(&mut *conn, &scenes[(rang - 1) as usize], total, None).await?;
    Ok(PageVeillee { rang, total, scene: Some(scene), fin: None })
}

// ─── Signalement (FR-032, R10) ───────────────────────────────────────────────

pub const MOTIFS_SIGNALEMENT_CONTE: &[&str] = &["sacre", "inexact", "irrespectueux", "droits", "autre"];

/// Un membre signale un conte. Un seul signalement par membre et par conte ;
/// jamais de retrait automatique : l'administration le lit dans sa file et
/// décide (renvoi en relecture ou retrait).
pub async fn signaler(
    conn: &mut PgConnection,
    conte_id: Uuid,
    utilisateur_id: Uuid,
    motif: &str,
    texte: Option<&str>,
) -> Result<(), ApiErreur> {
    if !MOTIFS_SIGNALEMENT_CONTE.contains(&motif) {
        return Err(ApiErreur::Validation("Motif : sacré, inexact, irrespectueux, droits ou autre".into()));
    }
    let texte = texte.map(str::trim).filter(|t| !t.is_empty());
    if texte.map(|t| t.chars().count() > 500).unwrap_or(false) {
        return Err(ApiErreur::Validation("500 caractères au plus".into()));
    }
    let visible: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jeu.conte WHERE id = $1 AND deleted_at IS NULL AND etat <> 'retire')",
    )
    .bind(conte_id)
    .fetch_one(&mut *conn)
    .await?;
    if !visible {
        return Err(ApiErreur::NonTrouve("Conte introuvable".into()));
    }
    let cree = sqlx::query(
        "INSERT INTO jeu.signalement_conte (conte_id, utilisateur_id, motif, texte) VALUES ($1, $2, $3, $4)
         ON CONFLICT (conte_id, utilisateur_id) DO NOTHING",
    )
    .bind(conte_id)
    .bind(utilisateur_id)
    .bind(motif)
    .bind(texte)
    .execute(&mut *conn)
    .await?
    .rows_affected();
    if cree == 0 {
        return Err(ApiErreur::Conflit("Vous avez déjà signalé ce conte : l'équipe l'examine".into()));
    }
    Ok(())
}

// ─── Carnet (FR-030, US4) ────────────────────────────────────────────────────

/// Le carnet du membre : un conte par entrée, sa meilleure note et la date de
/// sa première lecture complète. Rien n'est stocké : tout se lit dans les
/// lectures terminées.
pub async fn carnet(conn: &mut PgConnection, utilisateur_id: Uuid) -> Result<CarnetContes, ApiErreur> {
    let entrees = sqlx::query_as::<_, EntreeCarnet>(
        "SELECT c.id AS conte_id, c.slug, c.titre, c.vignette_url, c.peuple, c.morale,
                MIN(l.terminee_at) AS premiere_completion,
                COALESCE(MAX(l.etoiles), 0)::smallint AS meilleures_etoiles,
                (c.etat = 'retire') AS retire,
                (c.etat = 'retire' AND c.motif_retrait = 'source') AS retire_source
           FROM jeu.lecture_conte l
           JOIN jeu.conte c ON c.id = l.conte_id AND c.deleted_at IS NULL
          WHERE l.utilisateur_id = $1 AND l.etat = 'terminee'
          GROUP BY c.id
          ORDER BY MIN(l.terminee_at) DESC",
    )
    .bind(utilisateur_id)
    .fetch_all(&mut *conn)
    .await?;
    let contes_disponibles: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM jeu.conte c WHERE c.deleted_at IS NULL AND jeu.conte_servable(c.id)")
            .fetch_one(&mut *conn)
            .await?;
    Ok(CarnetContes { entrees, contes_disponibles })
}
