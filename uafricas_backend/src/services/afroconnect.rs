//! Règles d'Afroconnect (`Bouillons/afroconnect-v1`, migrations 121 et suivantes),
//! sans base ni réseau : ce qu'un texte public peut contenir, ce qu'on montre
//! d'un nom, la réponse à la question secrète, la forme d'un portrait dessiné.

use serde_json::Value;

/// Ce qu'on lit d'un avis en public : actif, publié, et dont l'auteur a donné
/// signe de vie depuis moins de six mois. Alias `a`.
pub const AVIS_VISIBLE: &str = "a.est_public AND a.etat = 'actif' AND a.deleted_at IS NULL AND a.pause_at IS NULL AND a.nouvelles_at > NOW() - INTERVAL '6 months'";

pub const LIENS: [&str; 11] = [
    "famille", "racines", "amis", "camarades", "collegues", "voisins",
    "coequipiers", "voyageurs", "bienfaiteurs", "rencontres", "autres",
];

pub const NATURES: [&str; 3] = ["recherche", "merci", "rencontre"];

/// Les décors dessinés (`public/afroconnect/scenes`).
pub const DECORS: [&str; 54] = [
    "arbre", "archi", "awale", "bouclier", "brousse", "bus", "cacao", "camera", "cercle", "chaine", "coeur",
    "conte", "cortege", "cote", "desert", "eclipse", "ecole", "eolienne", "espace", "feux", "foot", "guitare",
    "houe", "labo", "lanterne", "lettre", "libre", "livres", "maisons", "marche", "micro", "mont", "monts",
    "palabre", "photo", "pirogue", "plat", "podium", "pompe", "pyram", "quartier", "rails", "reseau", "rire",
    "satellite", "sax", "soin", "tele", "the", "tisse", "trone", "troupe", "ville", "zai",
];

/// Minuscules sans accent, un espace entre les mots.
pub fn plat(s: &str) -> String {
    use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};
    let brut: String = s
        .nfd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    brut.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn est_blanc(s: Option<&str>) -> bool {
    s.is_none_or(|v| v.trim().is_empty())
}

/// Le nom montré à tous : le titre d'un merci ou d'une rencontre ; sinon le
/// prénom suivi de l'initiale du nom. Sans prénom, le surnom. Un avis ancien
/// qui n'a qu'un seul nom le garde : sans lui, plus rien ne le désigne.
pub fn nom_public(titre: Option<&str>, prenom: Option<&str>, surnom: Option<&str>, nom: &str) -> String {
    if let Some(t) = titre.map(str::trim).filter(|t| !t.is_empty()) {
        return t.to_string();
    }
    let nom = nom.trim();
    if let Some(p) = prenom.map(str::trim).filter(|p| !p.is_empty()) {
        if nom.is_empty() || plat(nom) == plat(p) || surnom.is_some_and(|s| plat(s) == plat(nom)) {
            return p.to_string();
        }
        return match nom.chars().next() {
            Some(i) => format!("{p} {}.", i.to_uppercase()),
            None => p.to_string(),
        };
    }
    if let Some(s) = surnom.map(str::trim).filter(|s| !s.is_empty()) {
        return s.to_string();
    }
    nom.to_string()
}

/// Un texte public ne porte ni numéro, ni courriel, ni adresse de site : les
/// coordonnées ne s'échangent que par la messagerie, après un double accord.
pub fn porte_des_coordonnees(texte: &str) -> bool {
    let t = texte.to_lowercase();
    if t.contains("http://") || t.contains("https://") || t.contains("www.") || t.contains("wa.me") {
        return true;
    }
    if t.split_whitespace().any(|m| {
        let m = m.trim_matches(|c: char| !c.is_alphanumeric());
        m.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.'))
    }) {
        return true;
    }
    // Huit chiffres qui se suivent, espaces, points, tirets et parenthèses
    // compris : un numéro. « 1994 à 1998 » n'en est pas un, le mot coupe la suite.
    let (mut chiffres, mut annees) = (0usize, 0usize);
    let mut groupe = String::new();
    let est_annee = |g: &str| g.len() == 4 && g.parse::<i32>().is_ok_and(|n| (1900..=2099).contains(&n));
    for c in t.chars().chain(std::iter::once('|')) {
        if c.is_ascii_digit() {
            chiffres += 1;
            groupe.push(c);
        } else {
            if est_annee(&groupe) {
                annees += 1;
            }
            groupe.clear();
            if !(c == ' ' || c == '.' || c == '-' || c == '(' || c == ')' || c == '+' || c == '/' || c == '\u{a0}') {
                if chiffres - annees * 4 >= 8 {
                    return true;
                }
                chiffres = 0;
                annees = 0;
            }
        }
    }
    false
}

/// La réponse secrète ramenée à l'essentiel : ni accent, ni majuscule, ni
/// article en tête. C'est cette forme qu'on hache et qu'on compare.
pub fn reponse_normalisee(s: &str) -> String {
    let p = plat(s);
    for article in ["le ", "la ", "les ", "l ", "un ", "une ", "des ", "du ", "de la ", "nos ", "notre ", "mes ", "mon ", "ma ", "the ", "a ", "an ", "our ", "my "] {
        if let Some(reste) = p.strip_prefix(article)
            && !reste.is_empty()
        {
            return reste.to_string();
        }
    }
    p
}

/// La réponse et, si elle est assez longue, ses formes privées d'une lettre :
/// deux mots à une lettre près en partagent toujours une.
fn formes(reponse: &str) -> Vec<String> {
    let mot = reponse_normalisee(reponse);
    let lettres: Vec<char> = mot.chars().collect();
    let mut f = vec![mot];
    if lettres.len() >= 4 {
        for i in 0..lettres.len() {
            f.push(lettres.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, c)| c).collect());
        }
    }
    f.sort();
    f.dedup();
    f
}

/// Ce qu'on garde de la réponse secrète : une empreinte par forme, scellée par
/// la clé du serveur et propre à l'avis. La réponse elle-même n'est écrite nulle part.
pub fn hacher_reponse(secret: &str, avis: uuid::Uuid, reponse: &str) -> String {
    let cle = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret.as_bytes());
    let mut v: Vec<String> = formes(reponse)
        .into_iter()
        .map(|f| {
            let s = ring::hmac::sign(&cle, format!("afroconnect:{avis}:{f}").as_bytes());
            s.as_ref()[..16].iter().map(|o| format!("{o:02x}")).collect()
        })
        .collect();
    // Triées : l'ordre dirait laquelle est le mot entier.
    v.sort();
    v.join(",")
}

/// Juste, à une lettre près.
pub fn reponse_juste(secret: &str, avis: uuid::Uuid, gardee: &str, reponse: &str) -> bool {
    if reponse_normalisee(reponse).is_empty() {
        return false;
    }
    let essai = hacher_reponse(secret, avis, reponse);
    let gardees: Vec<&str> = gardee.split(',').collect();
    essai.split(',').any(|e| gardees.contains(&e))
}

/// Un portrait dessiné : des petits nombres, chacun dans sa plage. Tout autre
/// champ est jeté, une valeur hors plage refuse le portrait.
pub fn portrait_valide(v: &Value) -> Option<Value> {
    const PLAGES: [(&str, i64); 12] = [
        ("s", 4), ("h", 11), ("t", 5), ("f", 5), ("c", 3), ("d", 13),
        ("m", 1), ("e", 1), ("n", 1), ("l", 1), ("b", 1), ("w", 1),
    ];
    let o = v.as_object()?;
    let mut sortie = serde_json::Map::new();
    for (cle, max) in PLAGES {
        let n = o.get(cle).and_then(Value::as_i64).unwrap_or(0);
        if !(0..=max).contains(&n) {
            return None;
        }
        sortie.insert(cle.into(), n.into());
    }
    Some(Value::Object(sortie))
}

pub fn decor_connu(d: &str) -> bool {
    DECORS.contains(&d)
}

/// Texte saisi : coupé aux blancs, borné, vide = absent.
pub fn propre(s: Option<String>, max: usize) -> Option<String> {
    let t: String = s?.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(max).collect();
    if est_blanc(Some(&t)) { None } else { Some(t) }
}

// ── Ma route : deux étapes se croisent-elles ? ──────────────────────────────

/// Les types d'étape (enum `retrouve_amis.type_parcours`), dans l'ordre du site.
pub const ETAPES: [&str; 8] = ["naissance", "ecole", "universite", "travail", "origine", "loisir", "evenement", "ville_residence"];

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct Etape {
    pub utilisateur_id: uuid::Uuid,
    pub type_entree: String,
    pub nom: String,
    pub ville: Option<String>,
    pub pays: Option<String>,
    pub debut: Option<i32>,
    pub fin: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Genre {
    /// Même lieu, à deux moments différents ou sans année.
    Suite,
    /// Même ville, mêmes années.
    Epoque,
    /// Même établissement, même club, même événement.
    Meme,
}

/// Ce que deux routes ont en commun : jamais plus que cela ne sort du serveur.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Repere {
    pub etape: String,
    pub genre: Genre,
    /// L'établissement, seulement s'il est commun.
    pub nom: Option<String>,
    pub ville: Option<String>,
    /// Le pays du lieu commun (ISO2 minuscule), jamais celui où vit l'autre.
    pub pays: Option<String>,
    pub debut: Option<i32>,
    pub fin: Option<i32>,
    #[serde(skip)]
    pub points: i32,
}

/// Deux noms d'un même établissement : égaux, ou l'un contenu dans l'autre.
pub fn proches(a: &str, b: &str) -> bool {
    let (a, b) = (plat(a), plat(b));
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let (court, long) = if a.len() <= b.len() { (&a, &b) } else { (&b, &a) };
    a == b || (court.len() >= 5 && format!(" {long} ").contains(&format!(" {court} ")))
}

pub fn croiser(x: &Etape, y: &Etape, cette_annee: i32) -> Option<Repere> {
    let ici = |e: &Etape| plat(e.ville.as_deref().unwrap_or_default());
    let meme_ville = !ici(x).is_empty() && ici(x) == ici(y) && x.pays == y.pays;
    let fin = |e: &Etape| e.fin.or(if e.type_entree == "ville_residence" { Some(cette_annee) } else { e.debut });
    let rep = |genre, nom: bool, debut, fin, points| {
        Some(Repere { etape: x.type_entree.clone(), genre, nom: nom.then(|| x.nom.clone()), ville: meme_ville.then(|| x.ville.clone()).flatten(), pays: meme_ville.then(|| x.pays.as_deref().map(str::to_lowercase)).flatten(), debut, fin, points })
    };
    let (kx, ky) = (x.type_entree.as_str(), y.type_entree.as_str());
    // Un loisir ou un événement ne se croise qu'avec son pareil.
    if ["loisir", "evenement"].contains(&kx) || ["loisir", "evenement"].contains(&ky) {
        if kx != ky || !proches(&x.nom, &y.nom) {
            return None;
        }
        return match kx {
            "loisir" => rep(Genre::Meme, true, None, None, if meme_ville { 78 } else { 38 }),
            _ if x.debut.is_some() && x.debut == y.debut => rep(Genre::Meme, true, x.debut, x.debut, 82),
            _ => None,
        };
    }
    if !meme_ville {
        return None;
    }
    // Le lieu d'origine ne parle qu'au lieu d'origine, et sans date.
    if kx == "origine" || ky == "origine" {
        return if kx == ky { rep(Genre::Epoque, false, None, None, 42) } else { None };
    }
    let nom = !["naissance", "ville_residence"].contains(&kx) && !["naissance", "ville_residence"].contains(&ky) && proches(&x.nom, &y.nom);
    if let (Some(a), Some(b), Some(fa), Some(fb)) = (x.debut, y.debut, fin(x), fin(y)) {
        let (d, f) = (a.max(b), fa.min(fb));
        if f >= d {
            let n = (f - d).clamp(1, 9);
            return if nom { rep(Genre::Meme, true, Some(d), Some(f), 70 + n) } else { rep(Genre::Epoque, false, Some(d), Some(f), 40 + n) };
        }
    }
    rep(Genre::Suite, nom, None, None, if nom { 20 } else { 8 })
}

/// Ce que pèsent des amis en commun, dans les demi-points de `reperes`. Un seul
/// ne suffit pas à proposer quelqu'un (`AMIS_SEULS`) ; cinq valent un même lieu.
fn force_amis(n: i64) -> i32 {
    match n {
        ..=0 => 0,
        1 => 2,
        2 => 3,
        3 | 4 => 4,
        _ => 6,
    }
}

/// Sans aucun lieu en commun, il faut au moins ce nombre d'amis partagés.
pub const AMIS_SEULS: i64 = 2;

/// Le meilleur repère de chaque type dans chaque ville (deux villes partagées
/// laissent deux traces sur la carte), puis le niveau : 3 très probable, 2
/// probable, 1 possible. Un type ne compte qu'une fois dans le niveau.
pub fn reperes(mienne: &[Etape], sienne: &[Etape], amis: i64, cette_annee: i32) -> (Vec<Repere>, u8) {
    let ou = |r: &Repere| plat(r.ville.as_deref().or(r.nom.as_deref()).unwrap_or_default());
    let mut garde: Vec<Repere> = Vec::new();
    for x in mienne {
        for r in sienne.iter().filter_map(|y| croiser(x, y, cette_annee)) {
            match garde.iter_mut().find(|g| g.etape == r.etape && ou(g) == ou(&r)) {
                Some(g) if g.points >= r.points => {}
                Some(g) => *g = r,
                None => garde.push(r),
            }
        }
    }
    garde.sort_by_key(|r| std::cmp::Reverse(r.points));
    // En demi-points : même lieu 6, même époque 4, passage à un autre moment 1.
    let premier = |i: usize| !garde[..i].iter().any(|g| g.etape == garde[i].etape);
    let force = force_amis(amis)
        + (0..garde.len()).filter(|i| premier(*i)).map(|i| match garde[i].genre { Genre::Meme => 6, Genre::Epoque => 4, Genre::Suite => 1 }).sum::<i32>();
    (garde, if force >= 10 { 3 } else if force >= 6 { 2 } else { 1 })
}

/// Le nom d'une personne croisée, propre à qui le demande : il ne dit rien du
/// membre et ne sert à personne d'autre.
pub fn cle_croisee(secret: &str, moi: uuid::Uuid, autre: uuid::Uuid) -> String {
    let cle = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret.as_bytes());
    let s = ring::hmac::sign(&cle, format!("afroconnect:croisee:{moi}:{autre}").as_bytes());
    s.as_ref()[..16].iter().map(|o| format!("{o:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn le_nom_de_famille_ne_sort_pas() {
        assert_eq!(nom_public(None, Some("Mariama"), None, "Koné"), "Mariama K.");
        assert_eq!(nom_public(None, None, Some("Mari"), "Koné"), "Mari");
        assert_eq!(nom_public(None, Some("Kwame"), None, "Kwame"), "Kwame");
        assert_eq!(nom_public(Some("La dame au thermos"), None, None, "x"), "La dame au thermos");
        assert_eq!(nom_public(None, None, None, "Diallo"), "Diallo");
        assert_eq!(nom_public(None, Some("Awa"), None, "élodie"), "Awa É.");
    }

    #[test]
    fn coordonnees_reconnues() {
        for t in ["appelle le 07 12 34 56 78", "+225-07-12-34-56-78", "moi@exemple.org", "voir www.site.ci", "https://x.y", "0712345678."] {
            assert!(porte_des_coordonnees(t), "{t}");
        }
        for t in ["Tu m’as prêté ton livre en 1994.", "de 1994 à 1998", "1994-1998", "On était 12, classe 5 B, bus 47", "à 8 h 30 le 12/05/1994", "@Awa te cherche"] {
            assert!(!porte_des_coordonnees(t), "{t}");
        }
    }

    #[test]
    fn reponse_secrete() {
        assert_eq!(reponse_normalisee(" Nos Billes ! "), "billes");
        assert_eq!(reponse_normalisee("L’Éléphant"), "elephant");
        assert_eq!(reponse_normalisee("la"), "la");
        let id = uuid::Uuid::new_v4();
        let h = hacher_reponse("cle", id, "Nos billes");
        assert!(!h.contains("bille"));
        for juste in ["billes", "les Billes", "bille", "biles", "billez"] {
            assert!(reponse_juste("cle", id, &h, juste), "{juste}");
        }
        for faux in ["", "ballon", "la cour", "b"] {
            assert!(!reponse_juste("cle", id, &h, faux), "{faux}");
        }
        assert!(!reponse_juste("cle", uuid::Uuid::new_v4(), &h, "billes"));
        assert!(!reponse_juste("cle", id, &hacher_reponse("cle", id, "bus"), "bis"));
    }

    #[test]
    fn portrait() {
        assert!(portrait_valide(&json!({"s": 9})).is_none());
        let p = portrait_valide(&json!({"s": 2, "h": 11, "x": "<script>"})).unwrap();
        assert_eq!(p["h"], 11);
        assert!(p.get("x").is_none());
    }

    /// La migration, le serveur et le navigateur se tiennent.
    #[test]
    fn liens_de_la_migration() {
        let sql = include_str!("../../doc/bd/schemas/121_afroconnect.sql");
        for l in LIENS {
            assert!(sql.contains(&format!("'{l}'")), "{l}");
        }
    }
}

#[cfg(test)]
mod tests_route {
    use super::*;

    fn e(t: &str, nom: &str, ville: &str, debut: i32, fin: i32) -> Etape {
        let an = |n: i32| (n > 0).then_some(n);
        Etape { utilisateur_id: uuid::Uuid::nil(), type_entree: t.into(), nom: nom.into(), ville: Some(ville.into()), pays: Some("CI".into()), debut: an(debut), fin: an(fin) }
    }

    #[test]
    fn croisements() {
        let x = e("ecole", "École Tata 2", "Bouaké", 1990, 1996);
        let g = |y: &Etape| croiser(&x, y, 2026).map(|r| r.genre);
        assert_eq!(g(&e("ecole", "ecole tata 2", "BOUAKE", 1995, 1999)), Some(Genre::Meme));
        assert_eq!(g(&e("travail", "Gare", "Bouaké", 1994, 1995)), Some(Genre::Epoque));
        assert_eq!(g(&e("travail", "Gare", "Bouaké", 2004, 2005)), Some(Genre::Suite));
        assert_eq!(g(&e("ecole", "École Tata 2", "Abidjan", 1990, 1996)), None);
        assert_eq!(g(&e("origine", "", "Bouaké", 0, 0)), None);
        // Le nom d'un autre établissement ne sort jamais.
        let r = croiser(&x, &e("ecole", "Lycée classique", "Bouaké", 1991, 1993), 2026).unwrap();
        assert!(r.nom.is_none() && r.debut == Some(1991) && r.fin == Some(1993));
        let fete = e("evenement", "FESPACO", "Ouagadougou", 1997, 0);
        assert!(croiser(&fete, &e("evenement", "Fespaco", "Ouagadougou", 1999, 0), 2026).is_none());
        assert!(croiser(&fete, &e("evenement", "Fespaco", "Ouagadougou", 1997, 0), 2026).is_some());
    }

    #[test]
    fn niveaux() {
        let r = [e("ecole", "École Tata 2", "Bouaké", 1990, 1996), e("naissance", "", "Bouaké", 1984, 1996), e("loisir", "Football", "Bouaké", 0, 0)];
        let n = |a: &[Etape], b: &[Etape], amis| reperes(a, b, amis, 2026).1;
        let (gare, plus_tard) = ([e("travail", "Gare", "Bouaké", 1994, 1995)], [e("travail", "Gare", "Bouaké", 2010, 2011)]);
        assert_eq!(n(&r, &r, 0), 3);
        assert_eq!(n(&r[..1], &r[..1], 0), 2);
        assert_eq!(n(&r[..1], &plus_tard, 0), 1);
        // Les amis en commun renforcent un croisement, sans faire une certitude.
        assert_eq!((n(&r[..1], &gare, 0), n(&r[..1], &gare, 1)), (1, 2));
        assert_eq!((n(&r[..1], &r[..1], 2), n(&r[..1], &r[..1], 3)), (2, 3));
        assert_eq!((n(&[], &[], 2), n(&[], &[], 5), n(&[], &[], 50)), (1, 2, 2));
        // Deux villes partagées laissent deux traces, mais ne comptent qu'une fois.
        let v = [e("travail", "", "Bouaké", 1990, 1995), e("travail", "", "Paris", 2000, 2005)];
        let (traces, niveau) = reperes(&v, &v, 0, 2026);
        assert_eq!((traces.len(), niveau), (2, n(&v[..1], &v[..1], 0)));
        assert_eq!(traces[0].pays.as_deref(), Some("ci"));
        let (a, b) = (uuid::Uuid::new_v4(), uuid::Uuid::new_v4());
        assert_ne!(cle_croisee("s", a, b), cle_croisee("s", b, a));
    }
}
