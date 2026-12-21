// Pont entre la salle en direct de la maquette (`app/afrolang/Direct.vue`) et le
// site : la visioconférence LiveKit et les routes `/api/afrolang/sessions/*`.
//
// La maquette tient tout dans ses propres données (personnes d'exemple, tour,
// fil). Sur le site, `scripts/afrolang-integrer.mjs` lui fait lire ce pont à la
// place : chaque personne présente y a une clé (« moi », ou « m-{uuid} », la même
// que celle des guides servie par `/api/afrolang/espace`), sa fiche dans
// `MEMBRES` (nom, initiales), sa caméra, son micro. Le tour de parole, le fil et
// les réactions passent par le serveur, qui vérifie chaque droit ; la salle les
// relit sur les paquets `moderation.*` et à intervalle régulier.
//
// Ce fichier vit hors de `app/afrolang/` : la copie de la maquette ne l'écrase pas.

import { reactive, markRaw } from 'vue';
import { Room, RoomEvent, Track } from 'livekit-client';
import { MEMBRES } from '../afrolang/contenus.js';
import { SERVICES } from '../afrolang/services.js';

const PREFIXES = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;
const RELIRE_MS = 20000;
const TABLEAU = 'afrolang-tableau';
const decodeur = new TextDecoder();

/** Appel d'une route `/api/afrolang…`, jeton renouvelé une fois sur 401. */
// Le serveur frontal de production refuse un POST sans corps (400, réponse
// vide) : tout envoi porte un corps JSON, `{}` à défaut.
async function appel(methode, chemin, corps, entetes = {}, renouvele = false) {
  const envoi = methode !== 'GET';
  const reponse = await fetch(`${SERVICES.api}/afrolang${chemin}`, {
    method: methode,
    headers: { ...(envoi ? { 'Content-Type': 'application/json' } : {}), ...(SERVICES.jeton ? { Authorization: `Bearer ${SERVICES.jeton}` } : {}), ...entetes },
    body: envoi ? JSON.stringify(corps ?? {}) : undefined,
  }).catch(() => { throw new Error('Pas de connexion. Réessayez dans un instant.'); });
  if (reponse.status === 401 && SERVICES.jeton && !renouvele && SERVICES.rafraichir) {
    const neuf = await SERVICES.rafraichir();
    if (neuf) { SERVICES.jeton = neuf; return appel(methode, chemin, corps, entetes, true); }
  }
  const retour = await reponse.json().catch(() => null);
  if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(PREFIXES, '') || 'Le service ne répond pas. Réessayez dans un instant.');
  return retour.data ?? {};
}

function initiales(nom) {
  return nom.split(/\s+/).filter(Boolean).map((m) => m[0]).join('').slice(0, 2).toUpperCase() || '?';
}

/** « Awa Diop » → « Awa D. », comme les guides de `/api/afrolang/espace`. */
function nomCourt(prenom, nom) {
  const p = (prenom || '').trim(), n = (nom || '').trim();
  if (!p) return n || 'Membre';
  return n ? `${p} ${n[0]}.` : p;
}

function heure(date) {
  return new Date(date).toLocaleTimeString(undefined, { hour: '2-digit', minute: '2-digit' });
}

export function creerPont() {
  let room = null;
  let moiId = '';
  let minuterie = null;
  let dernierMessage = null;
  const audios = new Map();

  const etat = reactive({
    etat: 'attente', // attente, connexion, connecte, ferme
    sessionId: '',
    gens: [],
    pistes: {},
    micros: {},
    parle: {},
    ecranQui: '',
    monEcran: false,
    jeModere: false,
    moderateur: '',
    parole: { a: '', demandes: [] },
    messages: [],
    // État partagé par la modération (métadonnées de la room) : thème du jour, tableau ouvert.
    theme: '',
    tableau: false,
    surReaction: null,
    surAnnonce: null,
    surTableau: null,
  });
  let dernierTableau = '';

  function lireEtatSalle(meta) {
    let d = {};
    try { d = meta ? JSON.parse(meta) : {}; } catch { return; }
    etat.theme = typeof d.theme === 'string' ? d.theme : '';
    etat.tableau = !!d.tableau;
  }

  const cle = (uid) => (uid && uid === moiId ? 'moi' : 'm-' + uid);

  function fiche(k, nom) {
    if (k === 'moi' || (MEMBRES[k] && MEMBRES[k].nom)) return;
    MEMBRES[k] = { nom: nom || 'Membre', ville: '', photo: '', initiales: initiales(nom || 'M') };
  }

  // ── Les personnes et leurs pistes ────────────────────────────────────────
  function relire() {
    if (!room) return;
    const tous = [room.localParticipant, ...room.remoteParticipants.values()];
    const pistes = {}, micros = {}, parle = {};
    let ecran = '';
    const arrivee = [];
    for (const p of tous) {
      const k = p === room.localParticipant ? 'moi' : cle(p.identity);
      if (k !== 'moi') fiche(k, p.name ? nomCourt(...p.name.trim().split(/\s+(.*)/)) : '');
      const cam = p.getTrackPublication(Track.Source.Camera);
      if (cam?.track && !cam.isMuted) pistes[k] = markRaw(cam.track);
      const ec = p.getTrackPublication(Track.Source.ScreenShare);
      if (ec?.track && !ec.isMuted && !ecran) ecran = k;
      micros[k] = p.isMicrophoneEnabled;
      parle[k] = p.isSpeaking;
      arrivee.push([k, p.joinedAt ? +p.joinedAt : 0]);
    }
    const ordre = arrivee.sort((a, b) => a[1] - b[1]).map((x) => x[0]);
    // La modération d'abord, puis moi, puis les autres par ordre d'arrivée.
    const m = etat.moderateur && ordre.includes(etat.moderateur) ? [etat.moderateur] : [];
    etat.gens = [...m, ...(m[0] === 'moi' ? [] : ['moi']), ...ordre.filter((k) => k !== 'moi' && !m.includes(k))];
    etat.pistes = pistes;
    etat.micros = micros;
    etat.parle = parle;
    etat.ecranQui = ecran;
    etat.monEcran = ecran === 'moi';
  }

  function brancherSon(piste, participant) {
    if (piste.kind !== Track.Kind.Audio) return;
    const el = piste.attach();
    el.dataset.afrolang = '1';
    el.muted = audios.get('__muet') === true;
    document.body.appendChild(el);
    audios.set(piste.sid || participant.identity + piste.source, el);
  }

  function debrancherSon(piste) {
    for (const el of piste.detach()) el.remove();
    audios.delete(piste.sid);
  }

  // ── Tour de parole ───────────────────────────────────────────────────────
  function appliquerParole(d) {
    if (!d) return;
    if (d.parole_a) fiche(cle(d.parole_a.utilisateur_id), d.parole_a.nom);
    for (const x of d.demandes || []) fiche(cle(x.utilisateur_id), x.nom);
    etat.parole = {
      a: d.parole_a ? cle(d.parole_a.utilisateur_id) : '',
      demandes: (d.demandes || []).map((x) => cle(x.utilisateur_id)),
    };
    if (typeof d.je_modere === 'boolean') {
      etat.jeModere = d.je_modere;
      if (d.je_modere && !etat.moderateur) etat.moderateur = 'moi';
    }
  }

  async function relireParole() {
    if (!etat.sessionId) return;
    try { appliquerParole(await appel('GET', `/sessions/${etat.sessionId}/parole`)); } catch { /* la prochaine relecture */ }
  }

  async function geste(chemin, corps) {
    try {
      appliquerParole(await appel('POST', `/sessions/${etat.sessionId}/parole${chemin}`, corps));
    } catch (e) { etat.surAnnonce?.(e.message); }
  }

  // ── Le fil de la salle ───────────────────────────────────────────────────
  function ajouterMessage(m) {
    if (!m?.id || etat.messages.some((x) => x.id === m.id)) return;
    const k = cle(m.auteur_id);
    fiche(k, nomCourt(m.auteur_prenom, m.auteur_nom));
    etat.messages.push({ id: m.id, q: k, t: m.contenu, h: heure(m.created_at), n: 0, reponses: [], gouts: {} });
    if (!dernierMessage || m.created_at > dernierMessage) dernierMessage = m.created_at;
  }

  async function relireMessages() {
    if (!etat.sessionId) return;
    try {
      const q = dernierMessage ? `?since=${encodeURIComponent(dernierMessage)}` : '';
      const liste = await appel('GET', `/sessions/${etat.sessionId}/messages${q}`);
      for (const m of Array.isArray(liste) ? liste : []) ajouterMessage(m);
    } catch { /* la prochaine relecture */ }
  }

  function recevoir(octets) {
    let d;
    try { d = JSON.parse(decodeur.decode(octets)); } catch { return; }
    if (d?.type === 'chat') { ajouterMessage(d.message); return; }
    if (d?.type !== 'moderation') return;
    if (d.subtype === 'parole') relireParole();
    else if (d.subtype === 'reaction') {
      const p = d.payload || {};
      if (p.identite && p.identite !== moiId && p.animal) etat.surReaction?.(p.animal);
    } else relireParole();
  }

  // ── Entrer, sortir ───────────────────────────────────────────────────────
  async function entrer(s) {
    if (etat.etat !== 'attente') return;
    if (!SERVICES.jeton) { SERVICES.surConnexion?.(); throw new Error('Connectez-vous pour entrer dans la salle.'); }
    etat.etat = 'connexion';
    try {
      let r;
      if (s.publique) {
        // Une langue sans salle encore (la page montre « pub-{code} ») : le
        // serveur l'ouvre au premier qui entre.
        let salleId = String(s.id);
        if (salleId.startsWith('pub-')) salleId = (await appel('POST', `/espace/langues/${encodeURIComponent(s.code)}/salle`)).id;
        r = await appel('POST', `/salles/${salleId}/sessions/demarrer-ou-rejoindre`);
      } else {
        // Une rencontre : le serveur vérifie la place et l'heure, puis ouvre sa salle privée.
        const e = await appel('POST', `/espace/rencontres/${s.id}/entrer`);
        r = await appel('POST', `/salles-privees/${e.salle_privee_id}/sessions/demarrer-ou-rejoindre`, undefined, { 'X-Afrolang-Acces-Jeton': e.jeton });
      }
      etat.sessionId = r.session_id;
      etat.jeModere = !!r.suis_je_moderateur;
      room = markRaw(new Room({ adaptiveStream: true, dynacast: true }));
      for (const ev of [RoomEvent.ParticipantConnected, RoomEvent.ParticipantDisconnected, RoomEvent.TrackMuted, RoomEvent.TrackUnmuted, RoomEvent.LocalTrackPublished, RoomEvent.LocalTrackUnpublished, RoomEvent.ActiveSpeakersChanged]) room.on(ev, relire);
      room.on(RoomEvent.TrackSubscribed, (piste, _pub, p) => { brancherSon(piste, p); relire(); });
      room.on(RoomEvent.TrackUnsubscribed, (piste) => { debrancherSon(piste); relire(); });
      room.on(RoomEvent.DataReceived, recevoir);
      room.on(RoomEvent.RoomMetadataChanged, lireEtatSalle);
      // Le tableau : la modération l'envoie en image (canal de données, qu'elle
      // seule peut utiliser dans une salle publique) ; qui entre reçoit le dernier.
      room.registerTextStreamHandler(TABLEAU, async (lecteur) => {
        try { dernierTableau = await lecteur.readAll(); etat.surTableau?.(dernierTableau); } catch { /* image perdue : la suivante la remplace */ }
      });
      room.on(RoomEvent.ParticipantConnected, (p) => {
        if (etat.jeModere && dernierTableau) room?.localParticipant.sendText(dernierTableau, { topic: TABLEAU, destinationIdentities: [p.identity] }).catch(() => {});
      });
      room.on(RoomEvent.Reconnected, () => { relireMessages(); relireParole(); });
      room.on(RoomEvent.Disconnected, () => { if (etat.etat === 'connecte') { etat.etat = 'ferme'; etat.surAnnonce?.('La connexion à la salle est perdue.'); } });
      await room.connect(r.livekit_url, r.livekit_token);
      moiId = room.localParticipant.identity;
      if (r.moderateur_id) etat.moderateur = cle(r.moderateur_id);
      else if (etat.jeModere) etat.moderateur = 'moi';
      lireEtatSalle(room.metadata);
      await room.startAudio().catch(() => {});
      etat.etat = 'connecte';
      relire();
      await Promise.all([relireParole(), relireMessages()]);
      minuterie = setInterval(() => { if (!document.hidden) { relireParole(); relireMessages(); } }, RELIRE_MS);
    } catch (e) {
      etat.etat = 'attente';
      room?.disconnect().catch(() => {});
      room = null;
      throw e;
    }
  }

  function quitter() {
    if (etat.etat === 'ferme' && !room) return;
    clearInterval(minuterie);
    const id = etat.sessionId;
    etat.etat = 'ferme';
    for (const el of audios.values()) if (el instanceof HTMLElement) el.remove();
    audios.clear();
    room?.disconnect().catch(() => {});
    room = null;
    if (id) appel('POST', `/sessions/${id}/quitter`).catch(() => {});
  }

  // ── Gestes de la personne ────────────────────────────────────────────────
  async function micro(ouvrir) {
    await room?.localParticipant.setMicrophoneEnabled(ouvrir);
    relire();
    return !!room?.localParticipant.isMicrophoneEnabled;
  }

  async function camera(ouvrir) {
    await room?.localParticipant.setCameraEnabled(ouvrir);
    relire();
    return !!room?.localParticipant.isCameraEnabled;
  }

  /** Partage d'écran : rend le flux local pour l'aperçu de la maquette, ou null. */
  async function partager(ouvrir) {
    if (!room) return null;
    await room.localParticipant.setScreenShareEnabled(ouvrir, { audio: true, selfBrowserSurface: 'exclude' });
    relire();
    const pub = room.localParticipant.getTrackPublication(Track.Source.ScreenShare);
    return ouvrir && pub?.track ? new MediaStream([pub.track.mediaStreamTrack]) : null;
  }

  function son(haut) {
    audios.set('__muet', !haut);
    for (const el of audios.values()) if (el instanceof HTMLMediaElement) el.muted = !haut;
  }

  function lier(el, k) {
    const p = etat.pistes[k];
    if (!el || !p || el.dataset.piste === p.sid) return;
    p.attach(el);
    el.dataset.piste = p.sid || '';
  }

  function lierEcran(el) {
    if (!el || !room || !etat.ecranQui) return;
    const p = etat.ecranQui === 'moi' ? room.localParticipant : [...room.remoteParticipants.values()].find((x) => cle(x.identity) === etat.ecranQui);
    const piste = p?.getTrackPublication(Track.Source.ScreenShare)?.track;
    if (piste && el.dataset.piste !== piste.sid) { piste.attach(el); el.dataset.piste = piste.sid || ''; }
  }

  const uidDe = (k) => (k === 'moi' ? moiId : k.replace(/^m-/, ''));

  return Object.assign(etat, {
    entrer,
    quitter,
    micro,
    camera,
    partager,
    son,
    lier,
    lierEcran,
    aVideo: (k) => !!etat.pistes[k],
    /** Qui a la parole ; à défaut, qui parle ; à défaut, la modération. */
    parleur(scene) {
      if (etat.parole.a && scene.includes(etat.parole.a)) return etat.parole.a;
      const voix = scene.find((k) => etat.parle[k]);
      if (voix) return voix;
      if (etat.moderateur && scene.includes(etat.moderateur)) return etat.moderateur;
      return scene[0] || 'moi';
    },
    /** La première demande, sinon la personne suivante sur scène. */
    suivant(scene, parleur) {
      const d = etat.parole.demandes.find((k) => scene.includes(k));
      if (d) return d;
      const i = scene.indexOf(parleur);
      return scene.length > 1 ? scene[(i + 1) % scene.length] : '';
    },
    demander: () => geste('/demande'),
    retirer: async () => { try { appliquerParole(await appel('DELETE', `/sessions/${etat.sessionId}/parole/demande`)); } catch (e) { etat.surAnnonce?.(e.message); } },
    donner: (k) => geste('/donner', { utilisateur_id: uidDe(k) }),
    refuser: (k) => geste('/refuser', { utilisateur_id: uidDe(k) }),
    rendre: () => geste('/rendre'),
    async dire(texte) {
      const m = await appel('POST', `/sessions/${etat.sessionId}/messages`, { contenu: texte });
      ajouterMessage(m);
    },
    reagir(animal) {
      appel('POST', `/sessions/${etat.sessionId}/reaction`, { animal }).catch(() => {});
    },
    /** Modération : thème du jour et tableau ouvert pour toute la salle. */
    async fixerEtat({ theme, tableau }) {
      try { await appel('PUT', `/sessions/${etat.sessionId}/etat-salle`, { theme: theme || '', tableau: !!tableau }); } catch (e) { etat.surAnnonce?.(e.message); }
    },
    /** Modération : l'image du tableau, envoyée aux présents. */
    envoyerTableau(texte) {
      dernierTableau = texte;
      room?.localParticipant.sendText(texte, { topic: TABLEAU }).catch(() => {});
    },
    dernierTableau: () => dernierTableau,
    async couperMicro(k) {
      await appel('POST', `/sessions/${etat.sessionId}/moderation/couper-micro`, { utilisateur_id: uidDe(k) });
    },
    async signaler({ motif, qui, texte }) {
      const nom = qui && MEMBRES[qui] ? `Personne : ${MEMBRES[qui].nom}. ` : '';
      await appel('POST', `/sessions/${etat.sessionId}/signalement`, { motif, description: (nom + (texte || '')).trim().slice(0, 900) || undefined });
    },
  });
}
