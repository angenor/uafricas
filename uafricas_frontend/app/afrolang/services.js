import * as Vue from 'vue';
import { SALLES, MEMBRES, SUR_LE_SITE, TITRES, MENTORS } from './contenus.js';

// Accès aux données. La page ne parle au serveur que dans ce fichier.
//
//  mode 'demo' : tout reste dans ce navigateur, avec des salles et des personnes d'exemple.
//  mode 'api'  : serveur de la plateforme, sous {api}/afrolang. Routes décrites dans LISEZMOI.md.
//
// Les écrans lisent et modifient ETAT (ce qui est à moi) et lisent COMMUNS (ce que tout le monde voit).
// En mode api, chaque changement d'ETAT devient une requête ; si elle échoue, le changement est annulé et dit à la personne.

const CLE = 'afrolang-demo-1';
// dico, depots, voix, creees, mots, alliances : mes envois ; statut « attente », « publiee » ou « refusee ».
// reservees, gardees, mentors, suivis, collier : listes d'identifiants. avis, votes : mon choix par mot. maLangue, parcours, jours, records : dans ce navigateur.
const etatVide = () => ({
  creees: [], voix: [], dico: [], depots: [], mots: [], alliances: [],
  reservees: [], gardees: [], mentors: [], suivis: [], collier: [],
  avis: {}, votes: {}, gouts: {}, propositions: {}, autresMots: {}, sujets: [], mesLangues: [], demandesRole: [], cousins: [], signalements: [],
  records: {}, maLangue: '', parcours: null, jours: [],
});
const ETAT = Vue.reactive(etatVide());
const COMMUNS = Vue.reactive({ salles: [], mots: [], ressources: [], mentors: [], chiffres: [], titres: [], aRelire: [] });

const ROUTES = { creees: '/salles', voix: '/voix', dico: '/mots', depots: '/ressources', mots: '/academie/chantiers', alliances: '/alliances' };
const LISTES = { reservees: 'reservations', gardees: 'aides', mentors: 'mentorats', suivis: 'suivis', collier: 'perles' };
const LOCAUX = ['records', 'maLangue', 'parcours', 'jours'];
const SILENCIEUX = ['collier', 'suivis']; // ne demandent pas de se connecter

// Ce qui se garde : sans les sons ni les fichiers, trop lourds pour le navigateur.
const gardable = (etat) => JSON.parse(JSON.stringify(etat, (cle, v) => (cle === 'son' || cle === 'brut' ? undefined : v)));
const lireLocal = () => { try { return JSON.parse(localStorage.getItem(CLE)) || {}; } catch { return {}; } };
const garderLocal = (v) => { try { localStorage.setItem(CLE, JSON.stringify(v)); } catch { /* mémoire bloquée ou pleine */ } };

// Compare deux états et rend la liste des requêtes à faire. Aucune autre fonction ne décide d'un envoi.
function changements(avant, apres) {
  const l = [];
  for (const cle of Object.keys(ROUTES)) {
    const a = new Set(avant[cle].map((x) => x.id)), b = new Set(apres[cle].map((x) => x.id));
    for (const x of apres[cle]) if (!a.has(x.id)) l.push({ cle, id: x.id, methode: 'POST', chemin: ROUTES[cle] });
    for (const x of avant[cle]) if (!b.has(x.id)) l.push({ cle, id: x.id, methode: 'DELETE', chemin: `${ROUTES[cle]}/${encodeURIComponent(x.id)}` });
  }
  for (const [cle, nom] of Object.entries(LISTES)) {
    for (const x of apres[cle]) if (!avant[cle].includes(x)) l.push({ cle, id: x, methode: 'PUT', chemin: `/moi/${nom}/${encodeURIComponent(x)}` });
    for (const x of avant[cle]) if (!apres[cle].includes(x)) l.push({ cle, id: x, methode: 'DELETE', chemin: `/moi/${nom}/${encodeURIComponent(x)}` });
  }
  for (const id of Object.keys(apres.propositions)) for (const p of apres.propositions[id].slice((avant.propositions[id] || []).length)) l.push({ cle: 'propositions', id, methode: 'POST', chemin: '/academie/propositions', corps: { notion: id, forme: p.f, raison: p.r } });
  for (const id of Object.keys(apres.avis)) if ((avant.avis[id] || '') !== (apres.avis[id] || '')) l.push({ cle: 'avis', id, methode: 'PUT', chemin: `/mots/${encodeURIComponent(id)}/avis`, corps: { avis: apres.avis[id] || null } });
  for (const id of Object.keys(apres.gouts || {})) if (((avant.gouts || {})[id] || '') !== (apres.gouts[id] || '')) l.push({ cle: 'gouts', id, methode: 'PUT', chemin: `/ressources/${encodeURIComponent(id)}/gout`, corps: { gout: apres.gouts[id] || null } });
  for (const id of Object.keys(apres.votes)) if (avant.votes[id] !== apres.votes[id]) l.push({ cle: 'votes', id, methode: 'PUT', chemin: `/academie/votes/${encodeURIComponent(id)}`, corps: { forme: apres.votes[id] } });
  return l;
}

const SERVICES = {
  mode: 'demo', api: '', jeton: '', photo: gardable(etatVide()), file: Promise.resolve(),
  surErreur: () => {}, surConnexion: () => {},

  async demarrer({ mode = 'demo', api = '', jeton = '', surErreur, surConnexion, rafraichir } = {}) {
    Object.assign(this, { mode, api, jeton, rafraichir: rafraichir || null, surErreur: surErreur || this.surErreur, surConnexion: surConnexion || this.surConnexion });
    const local = lireLocal();
    if (mode !== 'api') { Object.assign(ETAT, etatVide(), local); Object.assign(COMMUNS, { salles: SALLES, mentors: MENTORS, chiffres: SUR_LE_SITE, titres: TITRES }); this.photo = gardable(ETAT); return; }
    const [commun, moi] = await Promise.all([this.appeler('GET', ''), jeton ? this.appeler('GET', '/moi') : {}]);
    Object.assign(MEMBRES, commun.membres || {});
    for (const k of Object.keys(COMMUNS)) COMMUNS[k] = (k === 'aRelire' ? moi[k] : commun[k]) || [];
    COMMUNS.salles = COMMUNS.salles.map((s) => ({ ...s, dans: Math.round((s.debut - Date.now()) / 6e4) }));
    const { aRelire, ...mien } = moi;
    Object.assign(ETAT, etatVide(), Object.fromEntries(LOCAUX.filter((k) => k in local).map((k) => [k, local[k]])), mien);
    this.photo = gardable(ETAT);
    // Ce qui a été fait avant de se connecter part maintenant.
    if (jeton) { for (const k of [...Object.keys(ROUTES), ...Object.keys(LISTES)]) for (const x of local[k] || []) if (!ETAT[k].some((y) => (y.id ?? y) === (x.id ?? x))) ETAT[k].push(x); for (const k of ['avis', 'votes']) ETAT[k] = { ...local[k], ...ETAT[k] }; }
  },

  async appeler(methode, chemin, corps, renouvele) {
    const formulaire = typeof FormData !== 'undefined' && corps instanceof FormData;
    const reponse = await fetch(`${this.api}/afrolang/espace${chemin}`, {
      method: methode, headers: { ...(corps && !formulaire ? { 'Content-Type': 'application/json' } : {}), ...(this.jeton ? { Authorization: `Bearer ${this.jeton}` } : {}) },
      body: corps ? (formulaire ? corps : JSON.stringify(corps)) : undefined,
    }).catch(() => { throw new Error('Pas de connexion. Réessayez dans un instant.'); });
    if (reponse.status === 401 && this.jeton && !renouvele && this.rafraichir) {
      const neuf = await this.rafraichir();
      if (neuf) { this.jeton = neuf; return this.appeler(methode, chemin, corps, true); }
    }
    const retour = await reponse.json().catch(() => null);
    if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(/^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /, '') || 'Le service ne répond pas. Réessayez dans un instant.');
    return retour.data || {};
  },

  // Un envoi avec un son ou un fichier part en formulaire : champ « donnees » (JSON) et champ « fichier ».
  async corps(x) {
    const f = x.brut || (x.son ? await fetch(x.son).then((r) => r.blob()).catch(() => null) : null), d = gardable(x);
    if (!f) return d; const c = new FormData(); c.append('donnees', JSON.stringify(d)); c.append('fichier', f); return c;
  },

  // Appelé à chaque changement d'ETAT.
  suivre() {
    const apres = gardable(ETAT), l = changements(this.photo, apres);
    if (this.mode !== 'api' || !this.jeton) { garderLocal(apres); if (this.mode === 'api' && l.some((x) => !SILENCIEUX.includes(x.cle))) this.surConnexion(); this.photo = apres; return; }
    garderLocal(Object.fromEntries(LOCAUX.map((k) => [k, apres[k]])));
    const avant = this.photo; this.photo = apres;
    for (const x of l) this.file = this.file.then(() => this.envoyer(x, avant));
  },
  async envoyer(x, avant) {
    const liste = ETAT[x.cle], objet = ROUTES[x.cle] && x.methode === 'POST' ? liste.find((y) => y.id === x.id) : null;
    if (ROUTES[x.cle] && x.methode === 'POST' && !objet) return; // retiré avant d'être parti
    try {
      const rendu = await this.appeler(x.methode, x.chemin, objet ? await this.corps(objet) : x.corps);
      if (objet) { const p = this.photo[x.cle].find((y) => y.id === x.id); Object.assign(objet, rendu); if (p) Object.assign(p, rendu); }
    } catch (e) { this.annuler(x, avant); this.surErreur(e.message); }
  },
  annuler(x, avant) {
    if (x.cle === 'propositions') ETAT.propositions[x.id] = avant.propositions[x.id] || [];
    else if (x.cle === 'avis' || x.cle === 'votes' || x.cle === 'gouts') ETAT[x.cle][x.id] = avant[x.cle][x.id] || '';
    else if (x.methode === 'DELETE') { const y = avant[x.cle].find((z) => (z.id ?? z) === x.id); if (y) ETAT[x.cle].push(y); } else { const i = ETAT[x.cle].findIndex((z) => (z.id ?? z) === x.id); if (i >= 0) ETAT[x.cle].splice(i, 1); }
    this.photo = gardable(ETAT);
  },

  // Relecture, administrateurs seulement. Le serveur revérifie ce droit.
  async decider(cle, id, statut) {
    if (this.mode === 'api') await this.appeler('PUT', `${ROUTES[cle]}/${encodeURIComponent(id)}/statut`, { statut });
    const m = ETAT[cle].find((x) => x.id === id); if (m) m.statut = statut;
    COMMUNS.aRelire = COMMUNS.aRelire.filter((x) => x.sorte !== cle || x.id !== id);
  },
  effacer() { try { localStorage.removeItem(CLE); } catch { /* rien à effacer */ } Object.assign(ETAT, etatVide()); },
};
Vue.watch(ETAT, () => SERVICES.suivre(), { deep: true });

export { CLE, etatVide, ETAT, COMMUNS, ROUTES, LISTES, LOCAUX, SILENCIEUX, gardable, lireLocal, garderLocal, changements, SERVICES };
