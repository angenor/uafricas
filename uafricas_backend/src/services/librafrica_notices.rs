//! Lire une notice dans un dépôt ouvert, à partir du lien que l'auteur donne
//! (Librafrica, étape 11).
//!
//! **Des notices, jamais un fichier.** L'adresse demandée est toujours
//! reconstruite ici, vers une page de notice d'un dépôt connu : un lien vers un
//! PDF n'est pas suivi, une réponse qui n'est ni du JSON ni du HTML est jetée, et
//! rien n'est écrit sur le disque. Un membre ne peut donc pas faire appeler une
//! adresse de son choix par le serveur.
//!
//! Les pages des dépôts portent des balises prévues pour cette lecture
//! (`citation_title`, `DC.title`, `eprints.title`…). theses.fr et les DOI
//! répondent en JSON.

use serde::Serialize;
use serde_json::Value;

const POIDS_MAX: usize = 2 * 1024 * 1024;
const REDIRECTIONS: usize = 4;

#[derive(Serialize, Debug, Default, PartialEq, Clone)]
pub struct Notice {
    pub source: String,
    pub lien: String,
    pub titre: String,
    pub auteurs: String,
    pub annee: Option<i32>,
    #[serde(rename = "type")]
    pub type_cle: Option<String>,
    pub etablissement: Option<String>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Cible {
    Theses(String),
    Doi(String),
    /// Adresse de la notice, nom du dépôt.
    Page(String, &'static str),
}

/// Les dépôts dont on lit la page, et le nom qu'on leur donne.
const DEPOTS: &[(&str, &str)] = &[
    ("dicames.online", "DICAMES"), ("orbi.uliege.be", "ORBi"), ("matheo.uliege.be", "MatheO"), ("archipel.uqam.ca", "Archipel"),
    ("papyrus.bib.umontreal.ca", "Papyrus"), ("umontreal.scholaris.ca", "Papyrus"),
    ("dumas.ccsd.cnrs.fr", "DUMAS"), ("hal.science", "HAL"), ("theses.hal.science", "HAL"), ("shs.hal.science", "HAL"),
];

fn depot(hote: &str) -> Option<&'static str> {
    let h = hote.strip_prefix("www.").unwrap_or(hote);
    DEPOTS.iter().find(|(d, _)| *d == h).map(|(_, n)| *n)
}

/// Hôte et chemin d'une adresse https sans port, sans identifiant.
fn couper(url: &str) -> Option<(String, &str)> {
    let reste = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let fin = reste.find(['/', '?', '#']).unwrap_or(reste.len());
    let hote = &reste[..fin];
    (!hote.is_empty() && hote.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')).then(|| (hote.to_ascii_lowercase(), &reste[fin..]))
}

fn sur(s: &str) -> bool {
    !s.is_empty() && s.len() <= 200 && !s.contains("..") && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._/()".contains(&b))
}

fn doi(s: &str) -> Option<Cible> {
    let d = s.split(['?', '#']).next()?.trim_matches('/');
    (d.starts_with("10.") && d.contains('/') && sur(d)).then(|| Cible::Doi(d.to_string()))
}

/// Ce que l'on demandera pour ce lien ; `None` : dépôt inconnu.
pub fn cible(saisie: &str) -> Option<Cible> {
    let s = saisie.trim();
    if let Some(d) = doi(s.strip_prefix("doi:").unwrap_or(s).trim()) {
        return Some(d);
    }
    let (hote, chemin) = couper(s)?;
    let p = chemin.split(['?', '#']).next()?.trim_matches('/');
    let morceaux: Vec<&str> = p.split('/').collect();
    match hote.strip_prefix("www.").unwrap_or(&hote) {
        "doi.org" | "dx.doi.org" => doi(p),
        "theses.fr" => {
            let id = morceaux.first()?.trim_end_matches(".html").to_uppercase();
            (id.len() >= 8 && id.len() <= 20 && id.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(Cible::Theses(id))
        }
        "hdl.handle.net" => match *morceaux.first()? {
            "20.500.12177" if sur(p) => Some(Cible::Page(format!("https://dicames.online/jspui/handle/{p}"), "DICAMES")),
            "2268" if sur(p) => Some(Cible::Page(format!("https://orbi.uliege.be/handle/{p}"), "ORBi")),
            "1866" if sur(p) => Some(Cible::Page(format!("https://umontreal.scholaris.ca/handle/{p}"), "Papyrus")),
            _ => None,
        },
        h => {
            let nom = depot(h)?;
            if !sur(p) {
                return None;
            }
            let page = match nom {
                // « tel-01234567v2/document » → la notice, jamais le document.
                "HAL" | "DUMAS" => morceaux.iter().find(|m| m.contains('-') && m.bytes().last().is_some_and(|b| b.is_ascii_digit()))?.to_string(),
                "Archipel" => morceaux.first().filter(|m| m.bytes().all(|b| b.is_ascii_digit()))?.to_string() + "/",
                _ => {
                    // « bitstream/2268/1000/1/x.pdf » et « handle/2268/1000 » mènent à la même notice.
                    if let Some(i) = morceaux.iter().position(|m| matches!(*m, "handle" | "bitstream")) {
                        let (a, b) = (morceaux.get(i + 1)?, morceaux.get(i + 2)?);
                        let avant = if nom == "DICAMES" { "jspui/" } else { "" };
                        format!("{avant}handle/{a}/{b}")
                    } else if morceaux[0] == "items" && morceaux.len() == 2 {
                        p.to_string()
                    } else {
                        return None;
                    }
                }
            };
            Some(Cible::Page(format!("https://{h}/{page}"), nom))
        }
    }
}

// ── Demander ────────────────────────────────────────────────────────────────

/// Une adresse d'un dépôt connu, lue avec `curl` (déjà dans l'image). Les
/// redirections sont suivies une par une, vers un dépôt connu seulement.
async fn demander(url: String, attendu: &'static [&'static str]) -> Option<String> {
    tokio::task::spawn_blocking(move || {
        let mut url = url;
        for _ in 0..REDIRECTIONS {
            let sortie = std::process::Command::new("curl")
                .args(["-sS", "--proto", "=https", "--max-time", "20", "--max-filesize"])
                .arg(POIDS_MAX.to_string())
                .args(["-A", "Librafrica/1.0 (lecture de notice)", "-H", "Accept: application/json, text/html", "-w", "\n%{http_code}\t%{content_type}\t%{redirect_url}"])
                .arg("--")
                .arg(&url)
                .output()
                .ok()?;
            let tout = String::from_utf8_lossy(&sortie.stdout).into_owned();
            let (corps, fin) = tout.rsplit_once('\n')?;
            let mut f = fin.split('\t');
            let (code, genre, suite) = (f.next()?, f.next()?.to_ascii_lowercase(), f.next().unwrap_or(""));
            if code.starts_with('3') {
                let suivante = suite.replacen("http://", "https://", 1);
                couper(&suivante).and_then(|(h, _)| depot(&h))?;
                url = suivante;
                continue;
            }
            return (code == "200" && corps.len() <= POIDS_MAX && attendu.iter().any(|a| genre.contains(a))).then(|| corps.to_string());
        }
        None
    })
    .await
    .ok()
    .flatten()
}

async fn json(url: String) -> Option<Value> {
    serde_json::from_str(&demander(url, &["json"]).await?).ok()
}

/// La notice de ce lien, ou `None` : introuvable, ou dépôt qui ne répond pas.
pub async fn lire(c: &Cible) -> Option<Notice> {
    let n = match c {
        Cible::Theses(id) => de_theses(&json(format!("https://theses.fr/api/v1/theses/these/{id}")).await?, id),
        Cible::Doi(d) => match json(format!("https://api.crossref.org/works/{d}")).await {
            Some(v) => de_crossref(&v, d),
            None => de_datacite(&json(format!("https://api.datacite.org/dois/{d}")).await?, d),
        },
        Cible::Page(url, nom) => de_page(&demander(url.clone(), &["html"]).await?, url, nom),
    };
    (!n.titre.is_empty()).then_some(n)
}

// ── Comprendre ──────────────────────────────────────────────────────────────

fn court(s: &str, max: usize) -> String {
    let mut sans = String::new();
    let mut balise = false;
    for c in s.chars() {
        match c {
            '<' => balise = true,
            '>' if balise => balise = false,
            _ if !balise => sans.push(c),
            _ => {}
        }
    }
    sans.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

/// « Wade, Aboubacry » → « Aboubacry Wade ».
fn a_l_endroit(nom: &str) -> String {
    match nom.split_once(',') {
        Some((n, p)) if !p.contains(',') && !p.trim().is_empty() => format!("{} {}", p.trim(), n.trim()),
        _ => nom.trim().to_string(),
    }
}

/// La première suite de quatre chiffres qui est une année.
fn annee(s: &str) -> Option<i32> {
    s.split(|c: char| !c.is_ascii_digit()).filter(|m| m.len() == 4).filter_map(|m| m.parse().ok()).find(|a| (1500..=2100).contains(a))
}

fn type_de(s: &str) -> Option<String> {
    let s = s.to_lowercase();
    let t = if s.contains("master") || s.contains("mémoire") || s == "mem" {
        "master"
    } else if s.contains("phd") || s.contains("doctora") || s.contains("thèse") || s == "these" || s == "thesis" || s == "dissertation" {
        "doctorat"
    } else if s.contains("chapter") || s.contains("chapitre") {
        "chapitre"
    } else if s.contains("article") {
        "article"
    } else if s == "book" || s == "monograph" || s == "ouvrage" {
        "ouvrage"
    } else {
        return None;
    };
    Some(t.into())
}

fn texte<'a>(v: &'a Value, chemin: &str) -> &'a str {
    v.pointer(chemin).and_then(Value::as_str).unwrap_or("")
}

fn noms(v: Option<&Value>, prenom: &str, nom: &str, entier: &str) -> String {
    let l: Vec<String> = v
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|a| {
            let c = format!("{} {}", a[prenom].as_str().unwrap_or(""), a[nom].as_str().unwrap_or(""));
            if c.trim().is_empty() { a_l_endroit(a[entier].as_str().unwrap_or("")) } else { c.trim().to_string() }
        })
        .filter(|s| !s.is_empty())
        .collect();
    court(&l.join(", "), 300)
}

fn non_vide(s: String) -> Option<String> {
    (!s.is_empty()).then_some(s)
}

fn de_theses(v: &Value, id: &str) -> Notice {
    let titre = [texte(v, "/titrePrincipal"), texte(v, "/titres/fr")].into_iter().find(|s| !s.is_empty()).unwrap_or("");
    Notice {
        source: "theses.fr".into(),
        lien: format!("https://theses.fr/{id}"),
        titre: court(titre, 500),
        auteurs: noms(v.get("auteurs"), "prenom", "nom", "nom"),
        annee: annee(texte(v, "/dateSoutenance")),
        type_cle: Some("doctorat".into()),
        etablissement: [texte(v, "/etabSoutenance/nom"), texte(v, "/etabSoutenanceN")].into_iter().find(|s| !s.is_empty()).map(|s| court(s, 200)),
    }
}

fn de_crossref(v: &Value, d: &str) -> Notice {
    let m = &v["message"];
    Notice {
        source: "Crossref".into(),
        lien: format!("https://doi.org/{d}"),
        titre: court(texte(m, "/title/0"), 500),
        auteurs: noms(m.get("author"), "given", "family", "name"),
        annee: m.pointer("/issued/date-parts/0/0").and_then(Value::as_i64).map(|a| a as i32),
        type_cle: type_de(texte(m, "/type")),
        etablissement: non_vide(court([texte(m, "/container-title/0"), texte(m, "/publisher")].into_iter().find(|s| !s.is_empty()).unwrap_or(""), 200)),
    }
}

fn de_datacite(v: &Value, d: &str) -> Notice {
    let m = &v["data"]["attributes"];
    Notice {
        source: "DataCite".into(),
        lien: format!("https://doi.org/{d}"),
        titre: court(texte(m, "/titles/0/title"), 500),
        auteurs: noms(m.get("creators"), "givenName", "familyName", "name"),
        annee: m["publicationYear"].as_i64().map(|a| a as i32),
        type_cle: type_de(texte(m, "/types/resourceType")).or_else(|| type_de(texte(m, "/types/resourceTypeGeneral"))),
        etablissement: non_vide(court(m["publisher"].as_str().unwrap_or(texte(m, "/publisher/name")), 200)),
    }
}

fn entites(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    let mut reste = s;
    while let Some(i) = reste.find('&') {
        r.push_str(&reste[..i]);
        reste = &reste[i..];
        let lu = reste.find(';').filter(|f| *f <= 10).and_then(|f| {
            let c = match &reste[1..f] {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                "nbsp" => ' ',
                n => {
                    let n = n.strip_prefix('#')?;
                    let k = match n.strip_prefix(['x', 'X']) {
                        Some(h) => u32::from_str_radix(h, 16).ok()?,
                        None => n.parse().ok()?,
                    };
                    char::from_u32(k)?
                }
            };
            Some((c, f + 1))
        });
        match lu {
            Some((c, n)) => {
                r.push(c);
                reste = &reste[n..];
            }
            None => {
                r.push('&');
                reste = &reste[1..];
            }
        }
    }
    r + reste
}

/// Les couples (nom en minuscules, contenu) des balises `<meta>`.
fn metas(html: &str) -> Vec<(String, String)> {
    fn attribut(b: &str, nom: &str) -> Option<String> {
        let mut depuis = 0;
        while let Some(i) = b[depuis..].find(nom).map(|i| i + depuis) {
            let suite = &b[i + nom.len()..];
            let avant = b[..i].chars().next_back().is_none_or(|c| c.is_whitespace());
            if avant && let Some(q) = suite.strip_prefix('=') {
                let g = q.chars().next()?;
                if g == '"' || g == '\'' {
                    return Some(entites(&q[1..1 + q[1..].find(g)?]));
                }
            }
            depuis = i + nom.len();
        }
        None
    }
    html.split("<meta ").skip(1).filter_map(|b| {
        // Un « > » peut se trouver dans le contenu : l'attribut s'arrête à son guillemet.
        Some((attribut(b, "name")?.to_lowercase(), attribut(b, "content")?.trim().to_string()))
    }).collect()
}

fn de_page(html: &str, url: &str, nom: &str) -> Notice {
    let m = metas(html);
    let tous = |cles: &[&str]| -> Vec<&str> {
        cles.iter().map(|c| m.iter().filter(|(n, v)| n == c && !v.is_empty()).map(|(_, v)| v.as_str()).collect::<Vec<_>>()).find(|l| !l.is_empty()).unwrap_or_default()
    };
    let un = |cles: &[&str]| tous(cles).first().copied().unwrap_or("");
    let auteurs: Vec<String> = tous(&["citation_author", "dc.creator", "eprints.creators_name"]).into_iter().map(a_l_endroit).collect();
    Notice {
        source: nom.into(),
        lien: url.trim_end_matches('/').into(),
        titre: court(un(&["citation_title", "dc.title", "eprints.title"]), 500),
        auteurs: court(&auteurs.join(", "), 300),
        annee: annee(un(&["citation_publication_date", "citation_date", "dcterms.issued", "eprints.date", "dc.date.issued", "dc.date"])),
        type_cle: tous(&["dc.type", "eprints.type", "dcterms.type"]).into_iter().find_map(type_de),
        etablissement: non_vide(court(un(&["citation_dissertation_institution", "dc.publisher", "eprints.institution", "citation_publisher"]), 200)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn librafrica_un_lien_mene_a_la_notice_jamais_au_fichier() {
        let page = |s: &str| match cible(s) { Some(Cible::Page(u, _)) => u, x => format!("{x:?}") };
        assert_eq!(page("https://theses.hal.science/tel-04483590v1/document"), "https://theses.hal.science/tel-04483590v1");
        assert_eq!(page("https://orbi.uliege.be/bitstream/2268/1000/1/Anabaptisme.pdf"), "https://orbi.uliege.be/handle/2268/1000");
        assert_eq!(page("http://hdl.handle.net/1866/28023"), "https://umontreal.scholaris.ca/handle/1866/28023");
        assert_eq!(page("https://archipel.uqam.ca/5000/1/M12345.pdf"), "https://archipel.uqam.ca/5000/");
        assert_eq!(page("https://dicames.online/jspui/handle/20.500.12177/7584?mode=full"), "https://dicames.online/jspui/handle/20.500.12177/7584");
        assert_eq!(cible("https://www.theses.fr/2015LEMA3001"), Some(Cible::Theses("2015LEMA3001".into())));
        assert_eq!(cible("doi:10.4000/x.12"), Some(Cible::Doi("10.4000/x.12".into())));
        assert_eq!(cible("https://doi.org/10.4000/x.12"), Some(Cible::Doi("10.4000/x.12".into())));
    }

    #[test]
    fn librafrica_une_adresse_inconnue_n_est_pas_appelee() {
        for s in ["https://exemple.org/handle/1/2", "https://127.0.0.1/handle/1/2", "https://orbi.uliege.be@exemple.org/handle/1/2", "https://orbi.uliege.be:8443/handle/1/2",
            "https://orbi.uliege.be.exemple.org/handle/1/2", "file:///etc/passwd", "https://dicames.online/", "https://orbi.uliege.be/handle/../../x", "10.1/x y", "https://theses.fr/a/b", ""] {
            assert_eq!(cible(s), None, "{s}");
        }
    }

    #[test]
    fn librafrica_une_page_de_depot_se_lit() {
        let n = de_page(r#"<head><meta content="Terre &amp; eau &#x2019;d&#39;ici > 2 ha" name="citation_title"/><meta name="citation_author" content="Owono Avouzoa, Thérèse"><meta name="citation_author" content="Kofi Awa">
            <meta name="DCTERMS.issued" content="2002-04" /><meta name="DC.type" content="Thesis" xml:lang="fr"/><meta name="citation_dissertation_institution" content="ESSTIC"/></head>"#, "https://dicames.online/x/", "DICAMES");
        assert_eq!(n.titre, "Terre & eau ’d'ici > 2 ha");
        assert_eq!((n.auteurs.as_str(), n.annee, n.type_cle.as_deref()), ("Thérèse Owono Avouzoa, Kofi Awa", Some(2002), Some("doctorat")));
        assert_eq!(n.etablissement.as_deref(), Some("ESSTIC"));
        assert_eq!(de_page("<html></html>", "https://dicames.online/x", "DICAMES").titre, "");
    }
}
