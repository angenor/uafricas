import { ETAT } from './services.js';
import { SON } from './etoffe.js';
import { PAR_CODE } from './commun.js';

// Jouer : cinq épreuves de cinq manches. Deux reprennent des quiz du site (« Langue d'Afrique », « Alliances à plaisanterie »).
const AU_HASARD = (l) => l[Math.floor(Math.random() * l.length)];
const MELANGE = (l) => { const t = [...l]; for (let i = t.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [t[i], t[j]] = [t[j], t[i]]; } return t; };
// Trois peaux de tambour : grave, moyen, aigu
function frapper(n, quand = 0) { const C = window.AudioContext || window.webkitAudioContext; if (!C) return; SON.ctx = SON.ctx || new C(); SON.ctx.resume?.(); const t = SON.ctx.currentTime + quand, o = SON.ctx.createOscillator(), g = SON.ctx.createGain(), f = [124, 172, 235][n]; o.frequency.setValueAtTime(f * 1.35, t); o.frequency.exponentialRampToValueAtTime(f, t + 0.07); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.5, t + 0.008); g.gain.exponentialRampToValueAtTime(0.0001, t + 0.34); o.connect(g).connect(SON.ctx.destination); o.start(t); o.stop(t + 0.36); }
// Mon collier : une perle par langue saluée, gagnée au jeu ou dans une salle.
// Fête : sons de victoire, de défaite, applaudissements et confettis.
const FETE = { muet: localStorage.getItem('afrolang-son') === 'non' };
function ctxFete() { const C = window.AudioContext || window.webkitAudioContext; if (!C || FETE.muet) return null; SON.ctx = SON.ctx || new C(); SON.ctx.resume?.(); return SON.ctx; }
function note(c, f, t, d, type = 'triangle', v = 0.28) { const o = c.createOscillator(), g = c.createGain(); o.type = type; o.frequency.setValueAtTime(f, t); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(v, t + 0.02); g.gain.exponentialRampToValueAtTime(0.0001, t + d); o.connect(g).connect(c.destination); o.start(t); o.stop(t + d + 0.02); return o; }
function sonBravo() { const c = ctxFete(); if (!c) return; const t = c.currentTime; [523, 659, 784, 1047].forEach((f, i) => note(c, f, t + i * 0.08, 0.32)); note(c, 1568, t + 0.34, 0.5, 'sine', 0.12); }
function sonRate() { const c = ctxFete(); if (!c) return; const t = c.currentTime; [[392, 370], [370, 349], [349, 294]].forEach(([a, b], i) => { const o = note(c, a, t + i * 0.28, i === 2 ? 0.75 : 0.26, 'sawtooth', 0.09); o.frequency.linearRampToValueAtTime(b, t + i * 0.28 + (i === 2 ? 0.7 : 0.24)); }); }
function applaudir(duree = 2.2) { const c = ctxFete(); if (!c) return; const t0 = c.currentTime, n = Math.floor(c.sampleRate * 0.03), b = c.createBuffer(1, n, c.sampleRate), d = b.getChannelData(0); for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / n, 3); for (let i = 0; i < duree * 38; i++) { const s = c.createBufferSource(), g = c.createGain(), fl = c.createBiquadFilter(); fl.type = 'bandpass'; fl.frequency.value = 1100 + Math.random() * 1400; s.buffer = b; const t = t0 + Math.random() * duree; g.gain.value = 0.5 * (1 - (t - t0) / duree * 0.7); s.connect(fl).connect(g).connect(c.destination); s.start(t); } }
function fanfare() { const c = ctxFete(); if (!c) return; const t = c.currentTime; [[523, 0, 0.18], [523, 0.2, 0.12], [523, 0.34, 0.12], [698, 0.48, 0.5], [880, 1.0, 0.18], [784, 1.2, 0.18], [1047, 1.4, 0.8]].forEach(([f, q, d]) => { note(c, f, t + q, d, 'square', 0.07); note(c, f / 2, t + q, d, 'triangle', 0.12); }); }
function confettis(n = 60, pluie = false) { const box = document.createElement('div'); box.className = 'confettis' + (pluie ? ' pluie' : ''); box.setAttribute('aria-hidden', 'true'); const C = ['#FFC24B', '#A74916', '#187A18', '#FFF8EA', '#E0962A', '#3FBF3F']; for (let i = 0; i < n; i++) { const e = document.createElement('i'); e.style.setProperty('--x', (pluie ? Math.random() * 100 : 50 + (Math.random() - 0.5) * 30) + 'vw'); e.style.setProperty('--dx', ((Math.random() - 0.5) * (pluie ? 20 : 70)) + 'vw'); e.style.setProperty('--r', Math.round(Math.random() * 900 - 450) + 'deg'); e.style.setProperty('--d', (pluie ? 2.2 + Math.random() * 2 : 1.3 + Math.random() * 0.9) + 's'); e.style.setProperty('--w', (pluie ? Math.random() * 1.6 : Math.random() * 0.15) + 's'); e.style.background = C[i % C.length]; if (i % 3 === 0) e.style.borderRadius = '50%'; box.appendChild(e); } document.body.appendChild(box); setTimeout(() => box.remove(), pluie ? 5200 : 2600); }
const gagner = (code) => { if (!PAR_CODE.has(code) || ETAT.collier.includes(code)) return false; ETAT.collier.push(code); return true; };
const JEUX = {
  salut: { nom: 'Qui dit bonjour ?', dit: 'Une salutation, quatre langues', icone: 'salut', c: '#A74916' },
  pays: { nom: 'Langue d’Afrique', dit: 'Coche tous les pays où on la parle', icone: 'langues', c: '#187A18', repris: '22 épreuves sur le site' },
  tambour: { nom: 'Le tambour répond', dit: 'Écoute le mot, puis rejoue son rythme', icone: 'parler', c: '#2A251E' },
  cousins: { nom: 'Trouve le cousin', dit: 'Qui peut taquiner qui ?', icone: 'alliances', c: '#FFC24B', clair: true, repris: '22 épreuves sur le site' },
  perles: { nom: 'Chasse aux perles', dit: 'Attrape une langue du bon pays', icone: 'loupe', c: '#2B2D6E' },
};
const AUTRES_QUIZ = [['Afrolang', 'Mots, salutations et écritures', 52, 'afrolang'], ['Codimoi', 'Proverbes et citations', 766, 'codimoi'], ['Afripulse', 'Pays, capitales, sites, économies', 2396, 'afripulse'], ['FactCheck', 'Vrai ou faux ?', 30, 'factcheck'], ['Quatre regards', 'Quatre photos, un mot', 20, 'regards'], ['Les Découvertes', 'Une série d’épreuves', 39, 'decouvertes'], ['En cuisine', 'Une série d’épreuves', 18, 'cuisine']];
const TEMPS = { salut: 15, pays: 30, tambour: 0, cousins: 15, perles: 20 };
const CONNUES = ['wol', 'bam', 'fuc', 'mos', 'swh', 'yor', 'lin', 'amh', 'hau', 'zul', 'ibo', 'kin', 'som', 'sna', 'lug', 'aka', 'ewe', 'fon', 'tir', 'sot', 'tsn', 'ven', 'nya', 'dje', 'snk', 'mnk', 'dyu', 'srr', 'tum', 'umb', 'kng', 'lua', 'her', 'afr'];

export { AU_HASARD, MELANGE, frapper, FETE, ctxFete, note, sonBravo, sonRate, applaudir, fanfare, confettis, gagner, JEUX, AUTRES_QUIZ, TEMPS, CONNUES };
