import { COMPTE_EXEMPLE, EXEMPLES_EXPERTS, EXEMPLES_BESOINS } from './exemples.js';

// Accès aux données. La page ne parle au serveur que dans ce fichier.
//
//  mode 'demo' : contenu fictif (donnees/exemples.js), actions gardées dans ce navigateur.
//  mode 'api'  : serveur de la plateforme. À relier pendant l'intégration.

const CLE = 'diapertise-demo-3';

// expert : ma fiche. propositions : mes échanges. besoins : mes annonces. gardes : annonces mises de côté.
// reactions : { fiche: 'aime' ou 'non' }. commentaires : ceux que j'ai écrits.
const memoireVide = () => ({
  expert: null, propositions: [], besoins: [], gardes: [], signalements: 0, reactions: {}, commentaires: [], aVerifier: [],
  pont: { lien: 'afrodescendant', ville: 'Montréal', envie: 'distance', pays: 'Côte d’Ivoire' },
});

function creerServices(mode, adresseApi, obtenirJeton, rafraichir) {
  return mode === 'api' ? servicesApi(adresseApi, obtenirJeton, rafraichir) : servicesDemo();
}

function servicesDemo() {
  return {
    compte: COMPTE_EXEMPLE,
    async charger() {
      let garde = {};
      try { garde = JSON.parse(localStorage.getItem(CLE)) || {}; } catch { /* mémoire bloquée ou abîmée : on repart de zéro */ }
      return { contenu: { experts: EXEMPLES_EXPERTS, besoins: EXEMPLES_BESOINS }, memoire: { ...memoireVide(), ...garde } };
    },
    garder(memoire) { try { localStorage.setItem(CLE, JSON.stringify(memoire)); } catch { /* on continue sans garder */ } },
    effacer() { try { localStorage.removeItem(CLE); } catch { /* rien à effacer */ } },
    async envoyer() { return {}; },
    async envoyerCv(fichier) { return fichier.name; },
  };
}

const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;
const CLE_PONT = 'afrodiapertise-pont';

function servicesApi(adresseApi, obtenirJeton, rafraichir) {
  const base = adresseApi.replace(/\/api$/, '');
  const photo = (x) => { if (x && typeof x === 'object') x.photo = !x.photo ? '/afrodiapertise/images/compte.svg' : x.photo.startsWith('/uploads/') ? base + x.photo : x.photo; };
  const photos = (fiche) => { if (!fiche) return; photo(fiche); (fiche.commentaires || []).forEach(photo); (fiche.candidats || []).forEach(photo); };
  // corps : un objet (JSON) ou un FormData (fichier).
  const demander = async (methode, adresse, corps, jetonNeuf) => {
    const jeton = jetonNeuf || obtenirJeton(), fichier = corps instanceof FormData;
    const reponse = await fetch(adresseApi + adresse, {
      method: methode,
      headers: { ...(corps && !fichier ? { 'Content-Type': 'application/json' } : {}), ...(jeton ? { Authorization: 'Bearer ' + jeton } : {}) },
      body: fichier ? corps : corps ? JSON.stringify(corps) : undefined,
    }).catch(() => { throw new Error('Pas de connexion. Réessayez dans un instant.'); });
    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {
      const neuf = await rafraichir();
      if (neuf) return demander(methode, adresse, corps, neuf);
    }
    const retour = await reponse.json().catch(() => null);
    if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(PREFIXES_ERREUR, '') || 'Le service ne répond pas. Réessayez dans un instant.');
    return retour.data || {};
  };
  const appeler = (methode, chemin, corps) => demander(methode, '/afrodiapertise' + chemin, corps);
  return {
    async charger() {
      const [contenu, moi] = await Promise.all([appeler('GET', ''), obtenirJeton() ? appeler('GET', '/moi') : {}]);
      const tout = { experts: [], besoins: [], ...contenu }, memoire = { ...memoireVide(), ...moi };
      // « aimes » comprend mon propre « J'aime » : la page l'ajoute elle-même, on l'enlève ici.
      [...tout.experts, ...tout.besoins, ...memoire.besoins].forEach((x) => { if (memoire.reactions[x.id] === 'aime') x.aimes -= 1; });
      [...tout.experts, ...tout.besoins, ...memoire.besoins, memoire.expert, ...(memoire.aVerifier || []).map((v) => v.fiche)].forEach(photos);
      try { Object.assign(memoire.pont, JSON.parse(localStorage.getItem(CLE_PONT)) || {}); } catch { /* mémoire bloquée : le pont par défaut */ }
      return { contenu: tout, memoire };
    },
    garder(memoire) { try { localStorage.setItem(CLE_PONT, JSON.stringify(memoire.pont)); } catch { /* on continue sans garder */ } },
    effacer() {},
    envoyer: appeler,
    // Route actuelle de Diapertise : elle reçoit le PDF et rend son adresse.
    async envoyerCv(fichier) { const f = new FormData(); f.append('cv', fichier); return (await demander('POST', '/experts/cv', f)).cv_url; },
  };
}

export { CLE, memoireVide, creerServices, servicesDemo, servicesApi };
