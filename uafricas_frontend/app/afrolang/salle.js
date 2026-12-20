// La salle en direct : visioconférence, tableau à dessin, discussion, ressources et réactions, comme sur AfricanS, plus le tour de parole.
const REACTIONS_SALLE = [['Bravo', 'M6 13l4 4 9-10'], ['J’aime', 'M12 20S4 15 4 9.500A4 4 0 0 1 12 8a4 4 0 0 1 8 1.500C20 15 12 20 12 20z'], ['Encore', 'M19 12a7 7 0 1 1-2-5M19 3v5h-5'], ['Je ris', 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 9.500v.1M16 9.500v.1M7.500 13c2 5 7 5 9 0z']];
// Ctrl K : chercher une langue, une application ou un écran
// La roue du thème : petits clics qui ralentissent.
function frapperRoue() { const C = window.AudioContext || window.webkitAudioContext; if (!C) return; const c = new C(); let t = c.currentTime, d = 0.04; while (t < c.currentTime + 4) { const o = c.createOscillator(), g = c.createGain(); o.frequency.value = 900; g.gain.setValueAtTime(0.12, t); g.gain.exponentialRampToValueAtTime(0.0001, t + 0.03); o.connect(g).connect(c.destination); o.start(t); o.stop(t + 0.04); t += d; d *= 1.09; } setTimeout(() => c.close(), 4600); }

export { REACTIONS_SALLE, frapperRoue };
