// L'étoffe de la voix : chaque mot donne toujours le même tissu. Le rythme de tambour suit les tons écrits.
const TEINTES = { a: '#FFC24B', e: '#FF8746', i: '#A74916', o: '#187A18', u: '#2B2D6E' };
const sansAccent = (t) => (t || '').toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
const simplifier = (t) => sansAccent(t).replace(/ɛ/g, 'e').replace(/ɔ/g, 'o').replace(/ŋ/g, 'n').replace(/ɓ/g, 'b').replace(/ɗ/g, 'd').replace(/[ʼ’'!|ǀǁǂ]/g, '');
// Découpe un mot en lettres : couleur par voyelle, hauteur par ton (aigu, moyen, grave).
function lettres(mot) {
  const l = [...(mot || '').toLowerCase().normalize('NFD')], s = [];
  for (const c of l) {
    if (/[\u0301]/.test(c) && s.length) s[s.length - 1].ton = 1; else if (/[\u0300]/.test(c) && s.length) s[s.length - 1].ton = -1;
    else if (/\p{L}/u.test(c)) { const b = simplifier(c), v = { ʋ: 'u' }[b] || b, n = c.codePointAt(0); s.push(/[aeiou]/.test(v) ? { voyelle: true, c: TEINTES[v], n, ton: 0 } : { c: n > 1400 ? Object.values(TEINTES)[n % 5] : '#2A251E', voyelle: n > 1400, n, ton: 0 }); }
  }
  return s.length ? s : lettres('afrolang');
}
// Tambour de synthèse. À remplacer par la voix enregistrée d'un locuteur.
const SON = { ctx: null }; // un seul contexte audio pour toute la page
function tambouriner(mot) {
  const C = window.AudioContext || window.webkitAudioContext; if (!C) return 0;
  SON.ctx = SON.ctx || new C(); SON.ctx.resume?.();
  const s = lettres(mot).filter((x) => x.voyelle).slice(0, 14); let t = SON.ctx.currentTime + 0.03;
  s.forEach((x, i) => { const o = SON.ctx.createOscillator(), g = SON.ctx.createGain(), f = { 1: 235, 0: 172, '-1': 124 }[x.ton] * (i === s.length - 1 ? 0.92 : 1); o.type = 'sine'; o.frequency.setValueAtTime(f * 1.35, t); o.frequency.exponentialRampToValueAtTime(f, t + 0.07); g.gain.setValueAtTime(0.0001, t); g.gain.exponentialRampToValueAtTime(0.5, t + 0.008); g.gain.exponentialRampToValueAtTime(0.0001, t + 0.3); o.connect(g).connect(SON.ctx.destination); o.start(t); o.stop(t + 0.32); t += 0.2; });
  return s.length * 200 + 250;
}

export { TEINTES, sansAccent, simplifier, lettres, SON, tambouriner };
