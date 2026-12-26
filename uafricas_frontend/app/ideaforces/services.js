const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;

import { EXEMPLES_IDEES, EXEMPLES_RESULTATS, EXEMPLES_SUJETS, CONSULTATION, CONCOURS, GAGNANTS, RECOMPENSES, EXEMPLES_AVIS, EXEMPLES_BAROMETRE, partDuPays, EXEMPLES_NOTES, COMPTE_EXEMPLE, appreciationExemple, EXEMPLES_CONTRIBUTIONS, preparerExemple } from './exemples.js';

// Accès aux données. La page ne parle au serveur que dans ce fichier.
//
//  mode 'demo' : contenu fictif (donnees/exemples.js), actions gardées dans ce navigateur.
//  mode 'api'  : serveur de la plateforme. Les routes sont décrites dans LISEZMOI.md.

const CONTENU_VIDE = {
  idees: [], sujets: [], resultats: [], avis: [], notes: [], recompenses: [],
  consultation: null, concours: null,
  gagnants: { concours: { question: '', podium: [] }, consultation: { question: '', podium: [] } },
  barometre: {}, barometrePays: null, contributions: [], appreciations: {},
};
const memoireVide = () => ({
  idees: [], animaux: {}, signales: [], caches: {}, syntheses: {}, notesUsagers: {}, contributions: [], institution: null, fil: [], soutient: [], commentaires: [], avis: '', barometre: null,
  sponsors: [], comite: null, indices: {}, suivis: [], documents: [],
});

// obtenirJeton : fonction qui rend le jeton de la personne connectée.
function creerServices(mode, adresseApi, obtenirJeton, rafraichir) {
  return mode === 'api' ? servicesApi(adresseApi, obtenirJeton, rafraichir) : servicesDemo();
}

function servicesDemo() {
  return {
    compte: COMPTE_EXEMPLE,
    contenu: {
      idees: EXEMPLES_IDEES.map((i) => ({ ...i, date: Date.now() - i.jours * 864e5 })),
      sujets: EXEMPLES_SUJETS, resultats: EXEMPLES_RESULTATS, avis: EXEMPLES_AVIS, notes: EXEMPLES_NOTES, recompenses: RECOMPENSES,
      consultation: CONSULTATION, concours: CONCOURS, gagnants: GAGNANTS,
      barometre: EXEMPLES_BAROMETRE, barometrePays: null,
      // Seulement dans la démonstration : répartit les réponses d'une région entre ses pays.
      partDuPays, appreciation: appreciationExemple, contributions: EXEMPLES_CONTRIBUTIONS,
    },
    async charger() { return {}; },
    async envoyer() { return {}; },
    async preparer(texte) { await new Promise((suite) => setTimeout(suite, 700)); return preparerExemple(texte); },
  };
}

function servicesApi(adresseApi, obtenirJeton, rafraichir) {
  const origine = adresseApi.replace(/\/api$/, '');
  const absolue = (adresse) => (adresse && adresse.startsWith('/uploads/') ? origine + adresse : adresse || '');
  const appeler = async (methode, chemin, corps, jetonNeuf) => {
    const jeton = jetonNeuf || obtenirJeton();
    const reponse = await fetch(adresseApi + '/ideaforces' + chemin, {
      method: methode,
      headers: { ...(corps ? { 'Content-Type': 'application/json' } : {}), ...(jeton ? { Authorization: 'Bearer ' + jeton } : {}) },
      body: corps ? JSON.stringify(corps) : undefined,
    }).catch(() => { throw new Error('Pas de connexion. Réessayez dans un instant.'); });
    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {
      const neuf = await rafraichir();
      if (neuf) return appeler(methode, chemin, corps, neuf);
    }
    const retour = await reponse.json().catch(() => null);
    if (!reponse.ok || !retour?.success) throw new Error(typeof retour?.error === 'string' && retour.error.replace(PREFIXES_ERREUR, '') || 'Le service ne répond pas. Réessayez dans un instant.');
    return retour.data || {};
  };
  // Le serveur envoie des dates ISO : la page compte en millisecondes.
  const dater = (liste) => (liste || []).map((e) => ({ ...e, date: Date.parse(e.date), ...(e.image ? { image: absolue(e.image) } : {}) }));
  // Les totaux du serveur comprennent la personne connectée. La page ajoute sa voix elle-même : on la retire ici.
  const sansMoi = (liste, champs, moi) => liste.map((e) => ({ ...e, ...Object.fromEntries(Object.entries(champs).map(([champ, cle]) => [champ, (e[champ] || 0) - moi[cle].includes(e.id)])) }));

  return {
    contenu: CONTENU_VIDE,
    // L'agent IA est appelé par le serveur : la clé du fournisseur ne vient jamais dans la page.
    preparer: (texte) => appeler('POST', '/idees/preparer', { texte }),
    async charger() {
      const [public_, moi] = await Promise.all([appeler('GET', ''), obtenirJeton() ? appeler('GET', '/moi') : {}]);
      const honneur = (g) => ({ ...g, podium: (g?.podium || []).map((p) => ({ ...p, photo: absolue(p.photo) })) });
      const { comite: membres = null, indices = {}, documents = [], ...contenu } = public_;
      const comite = membres && membres.map((m) => ({ ...m, photo: absolue(m.photo) }));
      if (contenu.gagnants) contenu.gagnants = { concours: honneur(contenu.gagnants.concours), consultation: honneur(contenu.gagnants.consultation) };
      const memoire = { ...memoireVide(), ...moi, idees: dater(moi.idees), commentaires: [], comite, indices, documents };
      const sansMaVoix = (liste) => sansMoi(liste, { soutiens: 'soutient' }, memoire).map((i) => ({ ...i, aime: (i.aime || 0) - ((memoire.animaux[i.id] || 'pasaime') !== 'pasaime' ? 1 : 0) }));
      memoire.idees = sansMaVoix(memoire.idees);
      const miennes = new Set(memoire.idees.map((i) => i.id));
      const idees = dater(contenu.idees).filter((i) => !miennes.has(i.id)).map((i) => ({ ...i, reponses: i.reponses || {}, commentaires: i.commentaires || [] }));
      return {
        memoire,
        contenu: {
          ...CONTENU_VIDE, ...contenu, sujets: dater(contenu.sujets),
          idees: sansMaVoix(idees),
          avis: sansMoi(contenu.avis || [], { votes: 'soutient' }, memoire),
        },
      };
    },
    envoyer: appeler,
  };
}

export { CONTENU_VIDE, memoireVide, creerServices };
