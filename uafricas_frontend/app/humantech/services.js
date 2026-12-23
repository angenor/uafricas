import { EXEMPLES_PERSONNES, EXEMPLES_DEMANDES, COMPTE_EXEMPLE } from './exemples.js';

// Accès aux données. La page n'appelle jamais le réseau ailleurs que dans ce fichier.
//
//  mode 'demo' : profils fictifs, demandes gardées dans ce navigateur seulement.
//  mode 'api'  : serveur de la plateforme.
//                [EXISTE]  route déjà en service sur africans-world.org
//                [À CRÉER] route à développer côté serveur (voir LISEZMOI.md)
//
// obtenirJeton : fonction qui rend le jeton de la personne connectée.

function creerServices(mode, obtenirJeton, adresseApi = '/api', rafraichir = null) {
  return mode === 'api' ? servicesApi(obtenirJeton, adresseApi, rafraichir) : servicesDemo();
}

function servicesDemo() {
  const CLE = 'humantech-demo';
  const lire = () => {
    try { return JSON.parse(localStorage.getItem(CLE)) || {}; } catch { return {}; }
  };
  const ajouter = (liste, element) => {
    const tout = lire();
    tout[liste] = [element, ...(tout[liste] || [])];
    try { localStorage.setItem(CLE, JSON.stringify(tout)); } catch { /* stockage bloqué : on continue sans garder */ }
  };
  const recits = [];
  const nouveau = (donnees) => ({ ...donnees, id: 'local-' + Date.now(), date: new Date().toISOString() });

  return {
    compte: COMPTE_EXEMPLE,
    async listerPersonnes() { return EXEMPLES_PERSONNES; },
    async listerDemandes() {
      const exemples = EXEMPLES_DEMANDES.map((d) => ({ ...d, date: new Date(Date.now() - d.jours * 864e5).toISOString() }));
      const { demandes = [], reponses = [] } = lire();
      return [...demandes, ...exemples].map((d) => ({
        ...d,
        reponses: d.reponses + reponses.filter((r) => r.demande === d.id).length,
      }));
    },
    async maFiche() { return (lire().inscriptions || [])[0] || null; },
    async inscrire(fiche) { ajouter('inscriptions', nouveau({ ...fiche, statut: 'en_attente' })); },
    async publierDemande(demande) { ajouter('demandes', nouveau({ ...demande, auteur: 'Vous', reponses: 0 })); },
    async repondre(demande, message) { ajouter('reponses', nouveau({ demande, message })); },
    async demanderRencontre(rencontre) { ajouter('rencontres', nouveau(rencontre)); },
    // L'enregistrement reste en mémoire : il disparaît quand on ferme la page.
    async mesRecits() { return recits; },
    async envoyerRecit({ fichier, ...recit }) { recits.unshift(nouveau({ ...recit, statut: 'en_attente' })); },
    async signaler(demande, motif) { ajouter('signalements', nouveau({ demande, motif })); },
    effacer() { recits.length = 0; try { localStorage.removeItem(CLE); } catch { /* rien à effacer */ } },
  };
}

const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;

function servicesApi(obtenirJeton, adresseApi, rafraichir) {
  const base = adresseApi.replace(/\/api$/, '');
  const absolue = (adresse) => (adresse && adresse.startsWith('/') ? base + adresse : adresse);
  const appeler = async (chemin, corps, jetonNeuf) => {
    const jeton = jetonNeuf || obtenirJeton();
    const fichier = corps instanceof FormData;   // un envoi avec fichier part tel quel, le reste en JSON
    const reponse = await fetch(adresseApi + chemin, {
      method: corps ? 'POST' : 'GET',
      headers: {
        ...(corps && !fichier ? { 'Content-Type': 'application/json' } : {}),
        ...(jeton ? { Authorization: 'Bearer ' + jeton } : {}),
      },
      body: fichier ? corps : corps && JSON.stringify(corps),
    });
    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {
      const neuf = await rafraichir();
      if (neuf) return appeler(chemin, corps, neuf);
    }
    const resultat = await reponse.json().catch(() => null);
    if (!reponse.ok || !resultat?.success) {
      const erreur = new Error(resultat?.error?.replace(PREFIXES_ERREUR, '') || 'Le service ne répond pas. Réessayez plus tard.');
      erreur.statut = reponse.status;
      throw erreur;
    }
    return resultat.data;
  };
  // Pour les routes qui répondent 404 quand il n'y a rien, ou qui n'existent pas encore.
  const siAbsent = (valeur) => (erreur) => {
    if (erreur.statut === 404) return valeur;
    throw erreur;
  };

  const versPersonne = (b) => ({
    id: b.id,
    nom: [b.prenom, b.nom].filter(Boolean).join(' '),
    initiales: ((b.prenom?.[0] || '') + (b.nom?.[0] || '')).toUpperCase(),
    photo: absolue(b.photoUrl) || null,
    role: b.fonction || '',
    texte: b.biographie || '',
    pays: b.pays || '',
    sujets: b.specialites?.length ? b.specialites.map((s) => s.nom || s) : [b.specialite].filter(Boolean),
    langues: b.langues || [],
    formats: b.formats || [],
    durees: b.durees || [],
    verifiee: b.verifiee === true,   // sans réponse claire du serveur, le profil compte comme non vérifié
  });

  return {
    // [EXISTE] langues, formats, durees et verifiee restent à ajouter dans la réponse du serveur.
    async listerPersonnes() {
      const tout = [];
      for (let page = 1, pages = 1; page <= pages; page++) {
        const lot = await appeler(`/bibliotheques-humaines?page=${page}&par_page=100`);
        tout.push(...lot.bibliotheques.map(versPersonne));
        pages = lot.total_pages;
      }
      return tout;
    },
    // [EXISTE]
    maFiche: () => (obtenirJeton()
      ? appeler('/bibliotheques-humaines/moi/demande').then((f) => f && { ...f, photo: absolue(f.photo) }).catch(siAbsent(null))
      : Promise.resolve(null)),
    // photo : image JPEG en texte (data:image/jpeg;base64,…), vide si la personne garde la photo de son compte.
    // [EXISTE] fonction, pays, biographie, specialites. Les autres champs sont à ajouter côté serveur.
    inscrire: (f) => appeler('/bibliotheques-humaines/inscription', {
      fonction: f.role, pays: f.pays, situation: f.zone, biographie: f.texte, specialites: f.sujets,
      profil: f.profil, langues: f.langues, durees: f.durees, formats: f.formats,
      inscrit_pour: f.pour, nom_personne: f.nomPersonne, photo: f.photoDuCompte ? '' : f.photo, photo_du_compte: f.photoDuCompte, consentement: f.consentement,
    }),
    // [À CRÉER]
    listerDemandes: () => appeler('/humantech/demandes').catch(siAbsent([])),
    publierDemande: (d) => appeler('/humantech/demandes', d),
    repondre: (demande, message) => appeler(`/humantech/demandes/${demande}/reponses`, { message }),
    signaler: (demande, motif) => appeler(`/humantech/demandes/${demande}/signalements`, { motif }),
    demanderRencontre: (r) => appeler('/humantech/rencontres', r),
    mesRecits: () => (obtenirJeton() ? appeler('/humantech/recits/moi').catch(siAbsent([])) : Promise.resolve([])),
    envoyerRecit: ({ nomFichier, fichier, ...recit }) => {
      const envoi = new FormData();
      Object.entries(recit).forEach(([cle, valeur]) => envoi.append(cle, valeur));
      envoi.append('fichier', fichier, nomFichier);
      return appeler('/humantech/recits', envoi);
    },
  };
}

export { creerServices };
