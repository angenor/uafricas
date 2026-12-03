//! Silhouettes de pays (feature 021) : une image PNG de la forme d'un pays,
//! générée par le serveur à la dérivation.
//!
//! Pourquoi une image et pas le tracé SVG : un tracé se retrouve dans la
//! carte du client par simple comparaison de texte, et donnerait la réponse
//! avant la réponse. Une image rastérisée, cadrée sur son pays et nommée au
//! hasard, ne le permet pas.
//!
//! Les contours viennent de `@svg-maps/world` (licence CC BY 4.0), recopiés
//! dans `constants/contours_afrique.json`. Ils n'emploient que `m`
//! (coordonnées relatives, lignes implicites) et `z`, avec des nombres parfois
//! en notation exponentielle (`-10e-4`). Après un `z`, le point courant
//! revient au DÉPART du sous-tracé : le `m` suivant en part.

use std::collections::HashMap;
use std::sync::OnceLock;

use image::{Rgba, RgbaImage};
use uuid::Uuid;

const CONTOURS_JSON: &str = include_str!("../constants/contours_afrique.json");
/// Côté de l'image, en pixels.
const COTE: u32 = 256;
/// Marge autour de la forme.
const MARGE: f64 = 16.0;
/// Suréchantillonnage, pour des bords lissés.
const SUR: u32 = 4;
/// Couleur de la silhouette (chocolat de la charte).
const COULEUR: [u8; 3] = [0xA5, 0x4A, 0x1C];

fn contours() -> &'static HashMap<String, String> {
    static CONTOURS: OnceLock<HashMap<String, String>> = OnceLock::new();
    CONTOURS.get_or_init(|| {
        let mut carte: HashMap<String, String> = serde_json::from_str(CONTOURS_JSON).unwrap_or_default();
        carte.remove("_source");
        carte
    })
}

type Polygone = Vec<(f64, f64)>;

/// Lit les nombres et les commandes d'un tracé. Un nombre commence par un
/// signe, un chiffre ou un point ; un `-` qui ne suit pas un `e` ouvre un
/// nouveau nombre, de même qu'un second point.
fn jetons(d: &str) -> Vec<Result<f64, char>> {
    let mut sortie = Vec::new();
    let octets: Vec<char> = d.chars().collect();
    let mut i = 0;
    while i < octets.len() {
        let c = octets[i];
        if c == 'm' || c == 'M' || c == 'z' || c == 'Z' || c == 'l' || c == 'L' {
            sortie.push(Err(c));
            i += 1;
        } else if c == '-' || c == '+' || c == '.' || c.is_ascii_digit() {
            let debut = i;
            let mut point = c == '.';
            i += 1;
            while i < octets.len() {
                let d = octets[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if d == '.' && !point {
                    point = true;
                    i += 1;
                } else if (d == 'e' || d == 'E')
                    && i + 1 < octets.len()
                    && (octets[i + 1].is_ascii_digit() || octets[i + 1] == '-' || octets[i + 1] == '+')
                {
                    i += 2;
                    while i < octets.len() && octets[i].is_ascii_digit() {
                        i += 1;
                    }
                    break;
                } else {
                    break;
                }
            }
            let texte: String = octets[debut..i].iter().collect();
            if let Ok(v) = texte.parse::<f64>() {
                sortie.push(Ok(v));
            }
        } else {
            i += 1;
        }
    }
    sortie
}

/// Polygones d'un tracé (`m`/`M`, lignes implicites, `l`/`L`, `z`).
fn polygones(d: &str) -> Vec<Polygone> {
    let mut polys: Vec<Polygone> = Vec::new();
    let mut courant: Polygone = Vec::new();
    let (mut x, mut y) = (0.0_f64, 0.0_f64);
    let (mut depart_x, mut depart_y) = (0.0_f64, 0.0_f64);
    let mut relatif = true;
    let mut premier_du_m = false;
    let mut nombres: Vec<f64> = Vec::new();

    let mut pousser = |courant: &mut Polygone, polys: &mut Vec<Polygone>| {
        if courant.len() >= 3 {
            polys.push(std::mem::take(courant));
        } else {
            courant.clear();
        }
    };

    for jeton in jetons(d) {
        match jeton {
            Err(c) => {
                nombres.clear();
                match c {
                    'm' | 'M' => {
                        pousser(&mut courant, &mut polys);
                        relatif = c == 'm';
                        premier_du_m = true;
                    }
                    'l' | 'L' => {
                        relatif = c == 'l';
                        premier_du_m = false;
                    }
                    _ => {
                        // z : on ferme, et le point courant revient au départ.
                        pousser(&mut courant, &mut polys);
                        x = depart_x;
                        y = depart_y;
                    }
                }
            }
            Ok(v) => {
                nombres.push(v);
                if nombres.len() == 2 {
                    let (dx, dy) = (nombres[0], nombres[1]);
                    nombres.clear();
                    if relatif {
                        x += dx;
                        y += dy;
                    } else {
                        x = dx;
                        y = dy;
                    }
                    if premier_du_m {
                        depart_x = x;
                        depart_y = y;
                        premier_du_m = false;
                    }
                    courant.push((x, y));
                }
            }
        }
    }
    pousser(&mut courant, &mut polys);
    polys
}

/// Remplit les polygones (règle pair-impair) dans une image cadrée sur eux.
/// Aire d'un polygone (formule du lacet).
fn aire(p: &Polygone) -> f64 {
    let n = p.len();
    (0..n).map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1).sum::<f64>().abs() / 2.0
}

fn rasteriser(polys: &[Polygone]) -> Option<RgbaImage> {
    // Cadrage sur les sous-tracés significatifs : un îlot lointain (les îles
    // du Prince-Édouard pour l'Afrique du Sud) écraserait la forme. Les îlots
    // restent dessinés s'ils tombent dans le cadre. Un archipel de taille
    // comparable (Cap-Vert, Comores) garde toutes ses îles.
    let plus_grande = polys.iter().map(aire).fold(0.0, f64::max);
    let points = polys.iter().filter(|p| aire(p) >= plus_grande * 0.02).flatten();
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(x, y) in points {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
    }
    if !(x1 > x0 && y1 > y0) {
        return None;
    }
    let grand = COTE * SUR;
    let utile = (COTE as f64 - 2.0 * MARGE) * SUR as f64;
    let echelle = utile / (x1 - x0).max(y1 - y0);
    // Centrée dans l'image.
    let ox = (grand as f64 - (x1 - x0) * echelle) / 2.0;
    let oy = (grand as f64 - (y1 - y0) * echelle) / 2.0;
    let aretes: Vec<((f64, f64), (f64, f64))> = polys
        .iter()
        .flat_map(|p| {
            let n = p.len();
            (0..n).map(move |i| (p[i], p[(i + 1) % n]))
        })
        .map(|((ax, ay), (bx, by))| {
            (
                ((ax - x0) * echelle + ox, (ay - y0) * echelle + oy),
                ((bx - x0) * echelle + ox, (by - y0) * echelle + oy),
            )
        })
        .collect();

    // Couverture suréchantillonnée, puis moyenne par pixel final.
    let mut couverture = vec![0u32; (COTE * COTE) as usize];
    let mut croisements: Vec<f64> = Vec::new();
    for ligne in 0..grand {
        let yc = ligne as f64 + 0.5;
        croisements.clear();
        for &((ax, ay), (bx, by)) in &aretes {
            if (ay <= yc && by > yc) || (by <= yc && ay > yc) {
                croisements.push(ax + (yc - ay) / (by - ay) * (bx - ax));
            }
        }
        croisements.sort_by(|a, b| a.total_cmp(b));
        for paire in croisements.chunks_exact(2) {
            let debut = (paire[0] - 0.5).ceil().max(0.0) as u32;
            let fin = ((paire[1] - 0.5).floor() as i64).min(grand as i64 - 1);
            if fin < debut as i64 {
                continue;
            }
            for colonne in debut..=fin as u32 {
                couverture[((ligne / SUR) * COTE + colonne / SUR) as usize] += 1;
            }
        }
    }

    let total = SUR * SUR;
    let mut img = RgbaImage::new(COTE, COTE);
    for (i, &c) in couverture.iter().enumerate() {
        let alpha = (c.min(total) * 255 / total) as u8;
        img.put_pixel(i as u32 % COTE, i as u32 / COTE, Rgba([COULEUR[0], COULEUR[1], COULEUR[2], alpha]));
    }
    Some(img)
}

/// Génère la silhouette d'un pays (ISO2) sous `uploads/jeu/images/`, avec un
/// nom de fichier aléatoire, et renvoie son URL. `None` si le pays n'a pas de
/// contour ou si l'écriture échoue.
pub fn generer(upload_dir: &str, iso: &str) -> Option<String> {
    let d = contours().get(&iso.trim().to_lowercase())?;
    let img = rasteriser(&polygones(d))?;
    let dossier = std::path::Path::new(upload_dir).join("jeu/images");
    std::fs::create_dir_all(&dossier).ok()?;
    let nom = format!("{}.png", Uuid::new_v4());
    img.save(dossier.join(&nom)).ok()?;
    Some(format!("/uploads/jeu/images/{nom}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposant_et_signe() {
        let j: Vec<f64> = jetons("m 1,-10e-4 0.5-0.25 .5.5").into_iter().filter_map(Result::ok).collect();
        assert_eq!(j, vec![1.0, -0.001, 0.5, -0.25, 0.5, 0.5]);
    }

    #[test]
    fn m_apres_z_part_du_depart() {
        // Carré de départ (10,10), puis un second sous-tracé relatif au départ.
        let p = polygones("m 10,10 5,0 0,5 -5,0 z m 20,0 1,0 0,1 -1,0 z");
        assert_eq!(p.len(), 2);
        assert_eq!(p[1][0], (30.0, 10.0));
    }

    #[test]
    fn les_55_pays_se_rasterisent() {
        for iso in crate::constants::afripulse_pays_autorises::PAYS_AFRICAINS_ISO2 {
            let d = contours().get(*iso).unwrap_or_else(|| panic!("contour manquant : {iso}"));
            let img = rasteriser(&polygones(d)).unwrap_or_else(|| panic!("vide : {iso}"));
            let pleins = img.pixels().filter(|p| p.0[3] > 128).count();
            assert!(pleins > 300, "{iso} : {pleins} pixels pleins");
        }
    }
}
