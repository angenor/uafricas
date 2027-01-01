// ════════════════════════════════════════════════════════════════════════════
// Service : Matching inter-arbres
// Normalisation phonétique, scoring, matching rapide et profond
// ════════════════════════════════════════════════════════════════════════════

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

// ─── Normalisation phonétique africaine ─────────────────────────────────

/// Normalise un nom pour le matching : lowercase, suppression diacritiques,
/// collapse des variantes phonétiques africaines courantes.
pub fn normaliser_nom(nom: &str) -> String {
    let mut s = nom.to_lowercase();

    // Suppression des diacritiques courants
    s = s
        .replace('é', "e")
        .replace('è', "e")
        .replace('ê', "e")
        .replace('ë', "e")
        .replace('à', "a")
        .replace('â', "a")
        .replace('ä', "a")
        .replace('ô', "o")
        .replace('ö', "o")
        .replace('ù', "u")
        .replace('û', "u")
        .replace('ü', "u")
        .replace('ï', "i")
        .replace('î', "i")
        .replace('ç', "c")
        .replace('ñ', "n");

    // Variantes phonétiques africaines
    s = s
        .replace("ou", "u")
        .replace("dy", "di")
        .replace("ey", "e")
        .replace("ph", "f")
        .replace("th", "t");

    // Double consonnes → simple
    let consonnes = [
        "ll", "ss", "tt", "dd", "nn", "mm", "rr", "pp", "bb", "ff", "gg", "kk",
    ];
    for double in consonnes {
        let simple = &double[..1];
        s = s.replace(double, simple);
    }

    // Suppression du h muet final
    if s.ends_with('h') && s.len() > 1 {
        s.pop();
    }

    // Trim et suppression des espaces multiples
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Remet le nom comparé en accord avec le nom affiché. À appeler dès qu'un nom
/// ou un prénom a pu changer. Si le nom comparé change, les suggestions encore
/// sans réponse reposaient sur l'ancien : elles sont retirées (`deleted_at`,
/// rien n'est effacé) et la comparaison suivante les refait si elles tiennent
/// toujours. Une réponse déjà donnée par un membre n'est jamais touchée.
/// Renvoie vrai si le nom comparé a changé.
pub async fn actualiser_nom_compare(conn: &mut PgConnection, personne_id: Uuid) -> Result<bool, sqlx::Error> {
    let actuel: Option<(String, Option<String>, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT nom, prenoms, nom_normalise, prenoms_normalise
         FROM arbre_genealogique.personnes
         WHERE id = $1 AND deleted_at IS NULL
         FOR UPDATE",
    )
    .bind(personne_id)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((nom, prenoms, ancien_nom, anciens_prenoms)) = actuel else {
        return Ok(false);
    };

    let nom_normalise = normaliser_nom(nom.trim());
    let prenoms_normalise = normaliser_nom(prenoms.as_deref().unwrap_or(""));
    if ancien_nom.as_deref() == Some(nom_normalise.as_str())
        && anciens_prenoms.as_deref() == Some(prenoms_normalise.as_str())
    {
        return Ok(false);
    }

    sqlx::query(
        "UPDATE arbre_genealogique.personnes
         SET nom_normalise = $1, prenoms_normalise = $2
         WHERE id = $3",
    )
    .bind(&nom_normalise)
    .bind(&prenoms_normalise)
    .bind(personne_id)
    .execute(&mut *conn)
    .await?;

    sqlx::query(
        "UPDATE arbre_genealogique.suggestions_correspondance sc
         SET deleted_at = NOW()
         FROM arbre_genealogique.rattachements r
         WHERE r.personne_id = $1
           AND r.id IN (sc.rattachement_a_id, sc.rattachement_b_id)
           AND sc.statut = 'en_attente' AND sc.deleted_at IS NULL",
    )
    .bind(personne_id)
    .execute(&mut *conn)
    .await?;

    Ok(true)
}

// ─── Qui peut être rapproché ────────────────────────────────────────────

/// Condition SQL commune au rapprochement, à la recherche et aux branches.
/// `a` : arbre, `p` : personne. Trois règles, toutes obligatoires :
/// l'arbre n'est pas privé, la personne n'est pas masquée, et elle est disparue.
/// Sans date de décès, une personne est tenue pour vivante jusqu'à 110 ans.
pub fn sql_partageable(a: &str, p: &str) -> String {
    format!(
        "({a}.deleted_at IS NULL AND {a}.arbre_prive IS NOT TRUE
          AND {p}.visible_matching IS NOT FALSE
          AND ({p}.deces_annee IS NOT NULL OR {p}.deces_mois IS NOT NULL OR {p}.deces_jour IS NOT NULL
               OR NULLIF(TRIM({p}.deces_lieu), '') IS NOT NULL
               OR {p}.naissance_annee <= EXTRACT(YEAR FROM NOW())::INT - 110))"
    )
}

// ─── Points communs ─────────────────────────────────────────────────────

/// Points communs exigés, en plus du nom, avant de proposer un rapprochement.
/// Un nom seul ne suffit jamais : dans bien des régions, des milliers de
/// personnes portent le même.
pub const POINTS_COMMUNS_MIN: i32 = 2;

/// Expressions SQL (BOOLEAN) des points communs entre deux personnes.
pub struct PointsCommuns {
    pub lieu: String,
    pub epoque: String,
    pub parent: String,
    pub conjoint: String,
    pub enfant: String,
}

/// Expression SQL (INT, de 0 à 5) : nombre de points communs entre deux personnes,
/// sans compter le nom. Un point chacun pour : le lieu (naissance ou décès),
/// l'époque (naissance à 3 ans près ou décès à 2 ans près), un parent, un
/// conjoint, un enfant. Une donnée absente ne compte jamais. Un proche ne compte
/// que s'il est lui-même partageable : un vivant n'est jamais comparé.
/// Deux prénoms connus et sans ressemblance donnent 0 : ainsi, deux épouses du
/// même homme ne sont pas prises l'une pour l'autre.
/// `aa`, `ra`, `pa` : arbre, rattachement et personne d'un côté ; `ab`, `rb`, `pb` de l'autre.
pub fn sql_points_communs(aa: &str, ra: &str, pa: &str, ab: &str, rb: &str, pb: &str) -> String {
    let PointsCommuns { lieu, epoque, parent, conjoint, enfant } = sql_detail_points(aa, ra, pa, ab, rb, pb);
    format!(
        "(CASE WHEN NULLIF({pa}.prenoms_normalise, '') IS NOT NULL AND NULLIF({pb}.prenoms_normalise, '') IS NOT NULL
                AND similarity({pa}.prenoms_normalise, {pb}.prenoms_normalise) < 0.3 THEN 0 ELSE 1 END
          * (({lieu})::INT + ({epoque})::INT + ({parent})::INT + ({conjoint})::INT + ({enfant})::INT))"
    )
}

/// Le détail des mêmes points, un par un : c'est tout ce qu'un membre voit de
/// l'autre famille avant les deux accords.
pub fn sql_detail_points(aa: &str, ra: &str, pa: &str, ab: &str, rb: &str, pb: &str) -> PointsCommuns {
    // Seule la première partie du lieu compte : « Sikasso, Mali » se compare à « Sikasso ».
    let lieu = |col: &str| {
        let net = |p: &str| {
            format!("NULLIF(TRIM(TRANSLATE(LOWER(SPLIT_PART({p}.{col}, ',', 1)), 'éèêëàâäôöùûüïîç', 'eeeeaaaoouuuiic')), '')")
        };
        format!("COALESCE(similarity({}, {}) >= 0.6, FALSE)", net(pa), net(pb))
    };
    let proche = |moi: &str, lui: &str, types: &str| {
        format!(
            "EXISTS (
                SELECT 1
                FROM arbre_genealogique.liens_familiaux la
                JOIN arbre_genealogique.rattachements xa ON xa.id = la.{lui} AND xa.deleted_at IS NULL
                JOIN arbre_genealogique.personnes qa ON qa.id = xa.personne_id AND qa.deleted_at IS NULL
                JOIN arbre_genealogique.liens_familiaux lb ON lb.{moi} = {rb}.id
                     AND lb.deleted_at IS NULL AND lb.type_lien IN ({types})
                JOIN arbre_genealogique.rattachements xb ON xb.id = lb.{lui} AND xb.deleted_at IS NULL
                JOIN arbre_genealogique.personnes qb ON qb.id = xb.personne_id AND qb.deleted_at IS NULL
                WHERE la.{moi} = {ra}.id AND la.deleted_at IS NULL AND la.type_lien IN ({types})
                  AND {part_a} AND {part_b}
                  AND NULLIF(qa.prenoms_normalise, '') IS NOT NULL
                  AND similarity(qa.prenoms_normalise, qb.prenoms_normalise) >= 0.6
                  AND similarity(qa.nom_normalise, qb.nom_normalise) >= 0.5
                  AND (qa.genre IS NULL OR qb.genre IS NULL OR qa.genre = qb.genre
                       OR 'non_precise' IN (qa.genre, qb.genre)))",
            part_a = sql_partageable(aa, "qa"),
            part_b = sql_partageable(ab, "qb"),
        )
    };
    const PARENTE: &str = "'pere', 'mere', 'parent'";
    const SOURCE: &str = "rattachement_source_id";
    const CIBLE: &str = "rattachement_cible_id";
    // Un couple est rangé dans un ordre quelconque : les quatre sens sont comparés.
    let conjoint = {
        let cote = |r: &str, l: &str, x: &str| {
            format!(
                "JOIN arbre_genealogique.rattachements {x} ON {x}.deleted_at IS NULL AND {x}.id <> {r}.id
                      AND {x}.id IN ({l}.{SOURCE}, {l}.{CIBLE})"
            )
        };
        format!(
            "EXISTS (
                SELECT 1
                FROM arbre_genealogique.liens_familiaux la
                {xa}
                JOIN arbre_genealogique.personnes qa ON qa.id = xa.personne_id AND qa.deleted_at IS NULL
                JOIN arbre_genealogique.liens_familiaux lb ON lb.deleted_at IS NULL AND lb.type_lien = 'conjoint'
                     AND {rb}.id IN (lb.{SOURCE}, lb.{CIBLE})
                {xb}
                JOIN arbre_genealogique.personnes qb ON qb.id = xb.personne_id AND qb.deleted_at IS NULL
                WHERE la.deleted_at IS NULL AND la.type_lien = 'conjoint'
                  AND {ra}.id IN (la.{SOURCE}, la.{CIBLE})
                  AND {part_a} AND {part_b}
                  AND NULLIF(qa.prenoms_normalise, '') IS NOT NULL
                  AND similarity(qa.prenoms_normalise, qb.prenoms_normalise) >= 0.6
                  AND similarity(qa.nom_normalise, qb.nom_normalise) >= 0.5)",
            xa = cote(ra, "la", "xa"),
            xb = cote(rb, "lb", "xb"),
            part_a = sql_partageable(aa, "qa"),
            part_b = sql_partageable(ab, "qb"),
        )
    };
    PointsCommuns {
        lieu: format!("({} OR {})", lieu("naissance_lieu"), lieu("deces_lieu")),
        epoque: format!(
            "COALESCE(ABS({pa}.naissance_annee - {pb}.naissance_annee) <= 3
                      OR ABS({pa}.deces_annee - {pb}.deces_annee) <= 2, FALSE)"
        ),
        parent: proche(CIBLE, SOURCE, PARENTE),
        conjoint,
        enfant: proche(SOURCE, CIBLE, PARENTE),
    }
}

// ─── Score de compatibilité des dates ───────────────────────────────────

/// Calcule le score de compatibilité entre deux années de naissance/décès.
/// Utilise une gaussienne (sigma=5 ans) : même année = 1.0, ±5 ans = 0.61
pub fn calculer_score_date(annee_a: Option<i16>, annee_b: Option<i16>) -> f32 {
    match (annee_a, annee_b) {
        (None, None) => 0.5,     // Neutre, pas de pénalité
        (None, _) | (_, None) => 0.4, // Légère pénalité pour donnée manquante
        (Some(a), Some(b)) => {
            let diff = (a as f32 - b as f32).powi(2);
            (-diff / 50.0).exp() // sigma=5 → 2*sigma²=50
        }
    }
}

// ─── Matching rapide (synchrone, nom exact) ─────────────────────────────

/// Recherche les correspondances exactes sur nom+prenoms normalisés
/// dans les arbres des autres utilisateurs. Retourné dans la réponse de création.
pub async fn matching_rapide(
    pool: &PgPool,
    nom_normalise: &str,
    prenoms_normalise: &str,
    arbre_id: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let resultats: Vec<(Uuid,)> = sqlx::query_as(&format!(
        "SELECT p.id FROM arbre_genealogique.personnes p
         JOIN arbre_genealogique.rattachements r ON r.personne_id = p.id
         JOIN arbre_genealogique.arbres a ON a.id = r.arbre_id
         WHERE r.arbre_id != $1 AND {partageable}
           AND r.deleted_at IS NULL AND p.deleted_at IS NULL
           AND p.nom_normalise = $2
           AND p.prenoms_normalise = $3
         LIMIT 10",
        partageable = sql_partageable("a", "p"),
    ))
    .bind(arbre_id)
    .bind(nom_normalise)
    .bind(prenoms_normalise)
    .fetch_all(pool)
    .await?;

    Ok(resultats.into_iter().map(|(id,)| id).collect())
}

// ─── Ouverture d'un arbre ───────────────────────────────────────────────

/// Compare chaque personne d'un arbre que son propriétaire vient d'ouvrir. Tant
/// qu'il était fermé, aucune comparaison n'avait eu lieu. Chaque appel revérifie
/// que l'arbre est ouvert : s'il est refermé en route, le reste ne donne rien.
/// Les noms corrigés avant que `modifier_personne` ne tienne le nom comparé à
/// jour sont remis d'accord ici, avant toute comparaison.
pub async fn relancer_arbre(pool: &PgPool, arbre_id: Uuid) -> Result<u64, sqlx::Error> {
    let rattachements: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, personne_id FROM arbre_genealogique.rattachements WHERE arbre_id = $1 AND deleted_at IS NULL",
    )
    .bind(arbre_id)
    .fetch_all(pool)
    .await?;
    for (_, personne_id) in &rattachements {
        let mut tx = pool.begin().await?;
        actualiser_nom_compare(&mut tx, *personne_id).await?;
        tx.commit().await?;
    }
    let mut total = 0;
    for (rattachement_id, _) in rattachements {
        total += matching_profond(pool, rattachement_id, arbre_id).await?;
    }
    Ok(total)
}

/// Compare à nouveau une personne et ses proches directs. Un lien ajouté, un
/// prénom ou un décès précisé peut fournir le point commun qui manquait.
pub async fn relancer_autour(pool: &PgPool, rattachement_id: Uuid, arbre_id: Uuid) -> Result<u64, sqlx::Error> {
    let autour: Vec<Uuid> = sqlx::query_scalar(
        "SELECT $1::UUID
         UNION
         SELECT CASE WHEN rattachement_source_id = $1 THEN rattachement_cible_id ELSE rattachement_source_id END
         FROM arbre_genealogique.liens_familiaux
         WHERE arbre_id = $2 AND deleted_at IS NULL
           AND $1 IN (rattachement_source_id, rattachement_cible_id)",
    )
    .bind(rattachement_id)
    .bind(arbre_id)
    .fetch_all(pool)
    .await?;
    let mut total = 0;
    for id in autour {
        total += matching_profond(pool, id, arbre_id).await?;
    }
    Ok(total)
}

// ─── Matching profond (asynchrone, trigram + scoring) ────────────────────

/// Exécute le matching profond pour une personne nouvellement créée.
/// Compare contre toutes les personnes des autres arbres via pg_trgm.
/// Insère les résultats dans suggestions_correspondance.
pub async fn matching_profond(
    pool: &PgPool,
    rattachement_id: Uuid,
    arbre_id: Uuid,
) -> Result<u64, sqlx::Error> {
    // Récupérer les données normalisées de la personne
    let personne: Option<(String, String, Option<i16>, Option<String>, Option<String>)> = sqlx::query_as(&format!(
        "SELECT p.nom_normalise, COALESCE(p.prenoms_normalise, ''),
                p.naissance_annee, p.naissance_lieu, p.genre
         FROM arbre_genealogique.personnes p
         JOIN arbre_genealogique.rattachements r ON r.personne_id = p.id
         JOIN arbre_genealogique.arbres a ON a.id = r.arbre_id
         WHERE r.id = $1 AND r.deleted_at IS NULL AND p.deleted_at IS NULL
           AND {partageable}",
        partageable = sql_partageable("a", "p"),
    ))
    .bind(rattachement_id)
    .fetch_optional(pool)
    .await?;

    let Some((nom_norm, prenoms_norm, naissance_annee, naissance_lieu, genre)) = personne else {
        return Ok(0);
    };

    // Matching via pg_trgm avec score composite
    // Score = nom(35%) + prenoms(20%) + date(15%) + lieu(20%) + genre(10%)
    let inseres = sqlx::query(&format!(
        "INSERT INTO arbre_genealogique.suggestions_correspondance
            (rattachement_a_id, rattachement_b_id, score, score_nom, score_prenoms, score_date, score_lieu, score_genre)
         SELECT
            $1 AS rattachement_a_id,
            r2.id AS rattachement_b_id,
            (
                0.35 * similarity(p2.nom_normalise, $2)
                + 0.20 * COALESCE(similarity(p2.prenoms_normalise, $3), 0.0)
                + 0.15 * CASE
                    WHEN p2.naissance_annee IS NULL OR $4::SMALLINT IS NULL THEN 0.4
                    ELSE EXP(-POWER(p2.naissance_annee - $4::SMALLINT, 2) / 50.0)
                  END
                + 0.20 * CASE
                    WHEN p2.naissance_lieu IS NULL OR $5::VARCHAR IS NULL THEN 0.5
                    ELSE similarity(LOWER(p2.naissance_lieu), LOWER($5::VARCHAR))
                  END
                + 0.10 * CASE
                    WHEN p2.genre IS NULL OR $6::VARCHAR IS NULL THEN 0.5
                    WHEN p2.genre = $6::VARCHAR THEN 1.0
                    ELSE 0.0
                  END
            ) AS score,
            similarity(p2.nom_normalise, $2) AS score_nom,
            COALESCE(similarity(p2.prenoms_normalise, $3), 0.0) AS score_prenoms,
            CASE
                WHEN p2.naissance_annee IS NULL OR $4::SMALLINT IS NULL THEN 0.4
                ELSE EXP(-POWER(p2.naissance_annee - $4::SMALLINT, 2) / 50.0)
            END AS score_date,
            CASE
                WHEN p2.naissance_lieu IS NULL OR $5::VARCHAR IS NULL THEN 0.5
                ELSE similarity(LOWER(p2.naissance_lieu), LOWER($5::VARCHAR))
            END AS score_lieu,
            CASE
                WHEN p2.genre IS NULL OR $6::VARCHAR IS NULL THEN 0.5
                WHEN p2.genre = $6::VARCHAR THEN 1.0
                ELSE 0.0
            END AS score_genre
         FROM arbre_genealogique.personnes p2
         JOIN arbre_genealogique.rattachements r2 ON r2.personne_id = p2.id
         JOIN arbre_genealogique.arbres a2 ON a2.id = r2.arbre_id
         JOIN arbre_genealogique.rattachements r1 ON r1.id = $1
         JOIN arbre_genealogique.personnes p1 ON p1.id = r1.personne_id
         JOIN arbre_genealogique.arbres a1 ON a1.id = r1.arbre_id
         WHERE r2.arbre_id != $7 AND {partageable}
           AND r2.deleted_at IS NULL AND p2.deleted_at IS NULL
           AND p2.nom_normalise IS NOT NULL
           AND p2.nom_normalise % $2  -- GIN trigram pre-filter
           AND (
                0.35 * similarity(p2.nom_normalise, $2)
                + 0.20 * COALESCE(similarity(p2.prenoms_normalise, $3), 0.0)
                + 0.15 * CASE
                    WHEN p2.naissance_annee IS NULL OR $4::SMALLINT IS NULL THEN 0.4
                    ELSE EXP(-POWER(p2.naissance_annee - $4::SMALLINT, 2) / 50.0)
                  END
                + 0.20 * CASE
                    WHEN p2.naissance_lieu IS NULL OR $5::VARCHAR IS NULL THEN 0.5
                    ELSE similarity(LOWER(p2.naissance_lieu), LOWER($5::VARCHAR))
                  END
                + 0.10 * CASE
                    WHEN p2.genre IS NULL OR $6::VARCHAR IS NULL THEN 0.5
                    WHEN p2.genre = $6::VARCHAR THEN 1.0
                    ELSE 0.0
                  END
            ) >= 0.55  -- Seuil minimum 55%
           -- Un nom seul ne suffit jamais
           AND {points} >= {POINTS_COMMUNS_MIN}
           -- Exclure les paires déjà suggérées
           AND NOT EXISTS (
               SELECT 1 FROM arbre_genealogique.suggestions_correspondance sc
               WHERE (
                   (sc.rattachement_a_id = $1 AND sc.rattachement_b_id = r2.id)
                   OR (sc.rattachement_a_id = r2.id AND sc.rattachement_b_id = $1)
               )
               AND sc.deleted_at IS NULL
           )
         ORDER BY score DESC
         LIMIT 20
         ON CONFLICT DO NOTHING",
        partageable = sql_partageable("a2", "p2"),
        points = sql_points_communs("a1", "r1", "p1", "a2", "r2", "p2"),
    ))
    .bind(rattachement_id)  // $1
    .bind(&nom_norm)        // $2
    .bind(&prenoms_norm)    // $3
    .bind(naissance_annee)  // $4
    .bind(&naissance_lieu)  // $5
    .bind(&genre)           // $6
    .bind(arbre_id)         // $7
    .execute(pool)
    .await?;

    Ok(inseres.rows_affected())
}
