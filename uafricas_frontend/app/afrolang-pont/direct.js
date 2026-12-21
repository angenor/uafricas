// La salle en direct de la maquette (`app/afrolang/Direct.vue`), branchée sur le
// site. `scripts/afrolang-integrer.mjs` remplace son `export default { … }` par
// `export default brancherDirect({ … })` : ce fichier garde la définition de la
// maquette et ne fait que doubler, en mode `api`, les calculs et les gestes qui
// touchent aux personnes, aux pistes, à la parole, au fil et aux signalements.
// Sans pont (la maquette seule, mode démo), chaque doublure rend la main à
// l'original : rien ne change.
//
// Le thème du jour et le tableau ouvert sont réglés par la modération pour
// toute la salle ; le tableau, écrit par la modération, est envoyé en image.
// Ce que le site n'a pas encore (roue, sanctions minutées, crayon et écran
// confiés, salles privées créées depuis la salle) est caché par les raccords du
// gabarit, dans le script d'intégration.

import { markRaw } from 'vue';
import { creerPont } from './salle.js';
import { SERVICES } from '../afrolang/services.js';
import { MEMBRES, TYPES } from '../afrolang/contenus.js';
import { moderer } from '../afrolang/commun.js';
import { toutesSalles } from '../afrolang/ecrans.js';

/** Remplace `objet[nom]` par `doublure` quand la salle a un pont. */
function doubler(objet, doublures) {
  for (const [nom, doublure] of Object.entries(doublures)) {
    const original = objet[nom];
    objet[nom] = function (...args) {
      return this.pont ? doublure.apply(this, args) : original?.apply(this, args);
    };
  }
}

const nomDe = (k) => (k === 'moi' ? 'toi' : MEMBRES[k]?.nom || 'cette personne');

export function brancherDirect(def) {
  const data = def.data;
  def.data = function () {
    return { ...data.call(this), pont: SERVICES.mode === 'api' ? creerPont() : null };
  };

  doubler(def.computed, {
    gens() { return this.pont.gens; },
    presents() { return this.pont.etat === 'connecte' ? this.pont.gens.length : this.s.pris || 0; },
    duree() { return (this.s.duree || TYPES[this.s.type]?.duree || 60) * 60; },
    parleur() { return this.pont.parleur(this.scene); },
    suivant() { return this.pont.suivant(this.scene, this.parleur); },
    designe() { return ''; },
    moderateur() { return this.pont.moderateur; },
    origineModo() { return this.pont.moderateur ? 'Modère cette séance' : 'Personne ne modère pour le moment'; },
    jeModere() { return this.pont.jeModere; },
    // Le serveur revérifie chaque geste (administrateur, modération de la salle ou de la séance).
    peutSanctionner() { return this.pont.jeModere; },
    peutPartager() { return true; },
    demandesParole() { return this.pont.parole.demandes.filter((k) => k !== 'moi').map((k) => ({ qui: k, quoi: 'parole', a: k })); },
    demandeParole() { return this.pont.parole.demandes.includes('moi'); },
  });

  doubler(def.methods, {
    async entrer() {
      const pont = this.pont;
      pont.surAnnonce = (t) => this.$emit('annonce', t);
      pont.surReaction = (a) => this.envolAnimal(a);
      pont.surTableau = (t) => this.dessinerTableau(t);
      try {
        await pont.entrer(this.s);
      } catch (e) {
        this.$emit('annonce', e.message);
        return;
      }
      this.entree = false;
      this.messages = pont.messages;
      if (this.voeu === 'parler') pont.demander();
      this.$nextTick(() => this.$el.querySelector('h1')?.focus());
    },
    lever() { if (this.demandeParole) this.pont.retirer(); else this.pont.demander(); },
    demanderParole(a) {
      if (this.demandeParole) return;
      if (a === 'moi') { this.pont.demander(); this.$emit('annonce', 'Demande de parole envoyée à la modération.'); return; }
      // Le serveur ne passe la parole qu'à qui la demande : celui qui parle la rend.
      this.pont.rendre();
      this.$emit('annonce', 'Tu as rendu la parole.');
    },
    accorderParole(d) { this.pont.donner(d.a); },
    refuserMain(d) { if (d.quoi === 'parole') this.pont.refuser(d.qui); },
    passer() { if (this.suivant) this.pont.donner(this.suivant); else this.pont.rendre(); },
    donnerParoleA(g) { this.pont.donner(g); this.menuTuile = ''; },
    async ouvrirMicro() {
      try { this.micro = await this.pont.micro(!this.micro); } catch { this.$emit('annonce', 'Le micro n’est pas disponible. Vérifie l’autorisation du navigateur.'); }
    },
    async filmer() {
      try { this.camera = await this.pont.camera(!this.camera); if (this.camera) this.audioSeul = false; } catch { this.$emit('annonce', 'La caméra n’est pas disponible sur cet appareil.'); }
    },
    async partagerEcran() {
      if (this.partage && this.partageur === 'moi') { this.finPartage(); return; }
      if (!navigator.mediaDevices?.getDisplayMedia) { this.$emit('annonce', 'Ce navigateur ne sait pas partager l’écran. Essaie Chrome, Edge ou Firefox sur ordinateur.'); return; }
      try {
        const f = await this.pont.partager(true);
        if (!f) return;
        this.partage = markRaw(f);
        this.partageur = 'moi';
        this.$nextTick(() => { const e = this.$el.querySelector('.ecran-partage video'); if (e) e.srcObject = f; });
        this.$emit('annonce', 'Tu partages ton écran. Tout le monde le voit.');
      } catch { this.$emit('annonce', 'Partage annulé.'); }
    },
    finPartage() {
      if (this.partageur === 'moi') this.pont.partager(false).catch(() => {});
      this.partage = null;
      this.partageur = '';
    },
    async dire() {
      const t = this.texte.trim(), refus = moderer(t);
      if (refus) { this.$emit('annonce', refus); return; }
      if (!t) return;
      try { await this.pont.dire(t); this.texte = ''; } catch (e) { this.$emit('annonce', e.message); }
    },
    async envoyerSignal() {
      if (!this.signal.motif) return;
      try {
        await this.pont.signaler(this.signal);
        this.signalEnvoye = 'S-' + Date.now().toString(36).slice(-5).toUpperCase();
        this.$emit('annonce', 'Signalement envoyé aux administrateurs.');
      } catch (e) { this.$emit('annonce', e.message); }
    },
    async signalerMsg(m) {
      try {
        await this.pont.signaler({ motif: 'message', qui: m.q, texte: 'Message : « ' + m.t + ' »' });
        m.masque = true;
        this.$emit('annonce', 'Merci. Ce message est masqué le temps que la modération le vérifie.');
      } catch (e) { this.$emit('annonce', e.message); }
    },
    async basculerMicDe(g) {
      try { await this.pont.couperMicro(g); this.$emit('annonce', 'Micro de ' + nomDe(g) + ' coupé. Il peut le rouvrir.'); } catch (e) { this.$emit('annonce', e.message); }
    },
    allerPrivees() { this.panneau = 'rencontres'; },
  });

  // Les réactions de toute la salle partent aussi vers les autres ; celles d'un
  // message restent sur l'écran de qui les pose (le fil ne les garde pas encore).
  const choisirAvis = def.methods.choisirAvis;
  def.methods.choisirAvis = function (id) {
    const salle = this.ronde === 'salle';
    choisirAvis.call(this, id);
    if (this.pont && salle) this.pont.reagir(id);
  };
  def.methods.envolAnimal = function (a) {
    this.avisSalle = { ...this.avisSalle, [a]: (this.avisSalle[a] || 0) + 1 };
    const k = Math.random();
    this.vole.push({ id: k, a, x: 15 + Math.random() * 70 });
    setTimeout(() => { this.vole = this.vole.filter((v) => v.id !== k); }, 2400);
  };

  // Le thème du jour et le tableau ouvert : la modération les règle pour toute
  // la salle (métadonnées de la room, `PUT …/etat-salle`).
  for (const nom of ['poserTheme', 'basculerTableau']) {
    const original = def.methods[nom];
    def.methods[nom] = function (...args) {
      const r = original.apply(this, args);
      if (this.pont?.jeModere) this.pont.fixerEtat({ theme: this.theme, tableau: this.tableauOuvert });
      if (nom === 'basculerTableau' && this.tableauOuvert) this.diffuserTableau();
      return r;
    };
  }
  // Le tableau : après chaque trait, mot, effacement ou changement de fond, la
  // modération envoie l'image aux présents (une fois le geste fini).
  for (const nom of ['lever2', 'effacer', 'annuler', 'ecrireTableau', 'changerFond']) {
    const original = def.methods[nom];
    def.methods[nom] = function (...args) {
      const r = original.apply(this, args);
      this.diffuserTableau();
      return r;
    };
  }
  def.methods.diffuserTableau = function () {
    if (!this.pont || !this.peutEcrire) return;
    clearTimeout(this.tTableau);
    this.tTableau = setTimeout(() => {
      const c = this.$refs.ardoise;
      if (c) this.pont.envoyerTableau(JSON.stringify({ fond: this.fond, image: c.toDataURL('image/webp', 0.7) }));
    }, 400);
  };
  def.methods.dessinerTableau = function (texte) {
    let d;
    try { d = JSON.parse(texte); } catch { return; }
    if (['ardoise', 'blanc', 'cahier'].includes(d.fond)) this.fond = d.fond;
    const c = this.$refs.ardoise;
    if (!c || typeof d.image !== 'string' || !d.image.startsWith('data:image/')) return;
    const img = new Image();
    img.onload = () => { const g = c.getContext('2d'); g.clearRect(0, 0, c.width, c.height); g.drawImage(img, 0, 0, c.width, c.height); };
    img.src = d.image;
  };

  const sortir = def.methods.sortir;
  def.methods.sortir = function () { this.pont?.quitter(); return sortir.call(this); };

  const mounted = def.mounted;
  def.mounted = function () {
    mounted.call(this);
    if (!this.pont) return;
    // Sur le site, tout le monde est dans la visioconférence : la scène montre
    // les présents, le fil part vide et les compteurs de réactions à zéro.
    this.surScene = true;
    this.messages = [];
    this.nonLus = 0;
    this.avisSalle = {};
  };

  const unmounted = def.unmounted;
  def.unmounted = function () { unmounted.call(this); clearTimeout(this.tTableau); this.pont?.quitter(); };

  def.watch = {
    ...def.watch,
    haut(v) { this.pont?.son(v); },
    'pont.theme'(v) { if (this.pont) this.theme = v; },
    'pont.tableau'(v) { if (this.pont) this.tableauOuvert = v; },
    // Le tableau qui s'ouvre montre la dernière image reçue de la modération.
    tableauOuvert(v) {
      if (!v || !this.pont || this.pont.jeModere) return;
      this.$nextTick(() => { const t = this.pont.dernierTableau(); if (t) this.dessinerTableau(t); });
    },
    'pont.parole.demandes'(v) { this.main = v.includes('moi'); },
    'pont.micros.moi'(v) { if (this.pont && typeof v === 'boolean') this.micro = v; },
    'pont.messages.length'(n, a) {
      if (!this.pont || n <= a) return;
      const dernier = this.pont.messages[n - 1];
      if (this.panneau !== 'chat' && dernier?.q !== 'moi') this.nonLus += n - a;
      this.$nextTick(() => { const f = this.$refs.fil; if (f) f.scrollTop = f.scrollHeight; });
    },
    // L'écran partagé par quelqu'un d'autre prend la place de l'écran de la maquette.
    'pont.ecranQui'(k) {
      if (!this.pont || this.partageur === 'moi') return;
      if (!k || k === 'moi') { this.partage = null; this.partageur = ''; return; }
      this.partage = true;
      this.partageur = k;
      this.$nextTick(() => this.pont.lierEcran(this.$el.querySelector('.ecran-partage video')));
    },
  };
  return def;
}

/**
 * Une salle ouverte par son adresse (`/afrolang#/salle/{id}`), depuis la page
 * d'une rencontre : la liste de la page si elle y est, sinon le serveur.
 */
export async function trouverSalle(id) {
  const s = toutesSalles().find((x) => String(x.id) === id);
  if (s) return s;
  if (SERVICES.mode !== 'api') return null;
  const r = await SERVICES.appeler('GET', '/rencontres/' + encodeURIComponent(id));
  return { ...r, guide: r.suis_guide ? 'moi' : '', publique: false, dans: 0 };
}
