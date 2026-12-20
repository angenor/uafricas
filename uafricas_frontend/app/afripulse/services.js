import { COMPTE_EXEMPLE, AVIS_EXEMPLES } from './reference.js';

// Accès aux données. La page ne parle au serveur que dans ce fichier.
//
//  mode 'demo' : les actions du visiteur sont gardées dans ce navigateur.
//  mode 'api'  : serveur de la plateforme. À relier pendant l'intégration.

const CLE = 'afripulse-demo-1';

// depart : pays où l'on vit. passeport : s'il est différent. origine : pays d'origine (diaspora).
// visites, reves, tampons, aimes : codes de pays. voyages : circuits gardés.
// tarifs : prix d'une semaine, fixés par l'administrateur (vide : pas encore en vente). payer : comment régler.
// promotions : mises en avant ; statut « attente » (paiement attendu), « active » ou « refusee », de debut à fin.
// contributions : mes envois ; statut « attente », « publiee » ou « refusee ».
const memoireVide = () => ({
  depart: '', passeport: '', objet: 'touriste', origine: '', mois: new Date().getMonth(),
  visites: [], reves: [], tampons: [], aimes: [], rappels: [], voyages: [], contributions: [], avis: [], invite: false,
  reactions: {}, commentaires: [], profil: 'citoyen',
  tarifs: { avant: '', pub: '', devise: 'FCFA', payer: '' }, promotions: [],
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
      return { communs: { avis: AVIS_EXEMPLES, contributions: [], commentaires: [], promotions: [] }, memoire: { ...memoireVide(), ...garde } };
    },
    garder(memoire) { try { localStorage.setItem(CLE, JSON.stringify(memoire)); return true; } catch { return false; } },
    effacer() { try { localStorage.removeItem(CLE); } catch { /* rien à effacer */ } },
    async envoyer() { return {}; },
  };
}

const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;

function servicesApi(adresseApi, obtenirJeton, rafraichir) {
  const appeler = async (methode, chemin, corps, jetonNeuf) => {
    const jeton = jetonNeuf || obtenirJeton();
    const reponse = await fetch(adresseApi + '/afripulse' + chemin, {
      method: methode,
      headers: { ...(corps ? { 'Content-Type': 'application/json' } : {}), ...(jeton ? { Authorization: 'Bearer ' + jeton } : {}) },
      body: corps ? JSON.stringify(corps) : undefined,
    }).catch(() => { throw new Error('Pas de connexion. Réessayez dans un instant.'); });
    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {
      const neuf = await rafraichir();
      if (neuf) return appeler(methode, chemin, corps, neuf);
    }
    const retour = await reponse.json().catch(() => null);
    if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(PREFIXES_ERREUR, '') || 'Le service ne répond pas. Réessayez dans un instant.');
    return retour.data || {};
  };
  // Dans le navigateur, on garde seulement les choix de voyage, même sans compte. Le reste vient toujours du serveur.
  const CHOIX = ['depart', 'passeport', 'objet', 'origine', 'mois', 'invite', 'profil'];
  const locale = servicesDemo();
  return {
    // Trois lectures : ce que tout le monde voit, ce qui est à moi, et (administrateur) ce qui attend une décision.
    async charger() {
      const [{ memoire }, commun, moi] = await Promise.all([locale.charger(), appeler('GET', ''), obtenirJeton() ? appeler('GET', '/moi') : {}]);
      const { aRelire = {}, ...mien } = moi;
      const communs = Object.fromEntries(['avis', 'contributions', 'commentaires', 'promotions'].map((k) => [k, [...(aRelire[k] || []), ...(commun[k] || [])]]));
      return { communs, memoire: { ...memoire, ...(commun.tarifs ? { tarifs: commun.tarifs } : {}), ...mien } };
    },
    garder: (memoire) => locale.garder(Object.fromEntries(CHOIX.map((k) => [k, memoire[k]]))),
    effacer: locale.effacer,
    envoyer: appeler,
  };
}

export { CLE, memoireVide, creerServices, servicesDemo, servicesApi };
