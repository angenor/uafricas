<template>
<div class="perles" :class="{ vise: survol }" @pointermove="bouger" @pointerleave="quitter" @click="toucher"><canvas ref="toile" role="img" :aria-label="'Carte faite de ' + langues.length + ' perles, une par langue. La liste des langues donne les mêmes informations.'"></canvas><button v-for="(r, k) in reperes" :key="r.l.code" type="button" class="perle-appel" :style="{ left: r.x + 'px', top: r.y + 'px', animationDelay: (k * .45) + 's', '--d': (k * .45) + 's' }" :aria-label="'Entrer dans la salle : ' + r.l.nom" @click.stop="$emit('ouvrir', r.l)" @pointerenter="survol = r.l; x = r.x; y = r.y"><i></i></button><span v-if="consigne && reperes.length && !survol" class="consigne-perle" :class="{ gauche: reperes[0].x > l * .6 }" :style="{ left: reperes[0].x + 'px', top: reperes[0].y + 'px' }">{{ consigne }}</span><span v-if="survol" class="bulle" :class="{ gauche: x > l * .7, bas: y < 90 }" :style="{ left: x + 'px', top: y + 'px' }"><b>{{ survol.nom }}</b><small>{{ nomsPays(survol.pays, 3) }}</small></span></div>
</template>

<script>
import { nomsPays } from './commun.js';
import { couleurFamille, TEINTE_VIE } from './perles.js';
import { frapper } from './jeux.js';

export default {
  props: { langues: Array, visibles: Object, choisie: String, mode: { type: String, default: 'famille' }, collier: Boolean, afrique: Boolean, cadre: Array, muet: Boolean, instant: Boolean, appels: Array, consigne: String }, emits: ['ouvrir'],
  data: () => ({ survol: null, x: 0, y: 0, reperes: [] }),
  watch: { cadre() { this.mesurer(!this.instant); }, visibles() { this.peindre(); }, mode() { this.peindre(); }, choisie() { this.peindre(); } },
  mounted() { this.obs = new ResizeObserver(() => this.mesurer()); this.obs.observe(this.$el); this.mesurer(); },
  unmounted() { this.boucle = false; this.vif = false; this.obs.disconnect(); cancelAnimationFrame(this.image); },
  methods: { placeLibre(r, marge) { const t = this.$el.parentElement && this.$el.parentElement.querySelector('.appel'); if (!t) return this.l - 2 * marge; const a = t.getBoundingClientRect(); if (!a.width || a.bottom <= r.top || a.top >= r.bottom) return this.l - 2 * marge; return Math.max(260, this.l - marge - (a.right - r.left) - 32); },
    quitter() { this.doigt = null; this.survol = null; },
    mesurer(glisse) {
      const r = this.$el.getBoundingClientRect(); if (!r.width) return; const premier = !this.points, anciens = glisse && this.points ? this.points.map((p) => [p.x, p.y]) : null; cancelAnimationFrame(this.image); this.l = r.width; this.h = r.height;
      const c = this.$refs.toile, d = Math.min(2, window.devicePixelRatio || 1); c.width = this.l * d; c.height = this.h * d; this.ctx = c.getContext('2d'); this.ctx.setTransform(d, 0, 0, d, 0, 0);
      const o = this.collier || this.afrique ? -19 : -93, e = this.collier ? 58.5 : 58.5, marge = 14, petit = this.l < 620, k = Math.min((this.l - 2 * marge) / (e - o), (this.h - 2 * marge) / 73.5, this.collier ? this.placeLibre(r, marge) / (e - o) : Infinity), dx = this.collier ? this.l - marge - (e - o) * k : (this.l - (e - o) * k) / 2, dy = this.collier ? (this.h - 73.5 * k) / 2 : (this.h - 73.5 * k) / 2;
      const dia = this.langues.filter((x) => x.diaspora), ouest = dx + 1.5 * k, yk = dy + 23 * k;
      this.points = this.langues.filter((x) => x.lon != null).map((x, i) => {
        let px = dx + (x.lon - o) * k, py = dy + (38 - x.lat) * k;
        if (this.collier && x.diaspora) { const t = (dia.indexOf(x) + 1) / (dia.length + 1), bas = petit ? this.h - 16 : this.h - 26; const a = (petit ? t : Math.pow(t, 0.8)) * Math.PI / 2; px = ouest - (ouest - 12) * Math.pow(1 - Math.cos(a), petit ? 1 : 1.25); py = yk + (bas - yk) * Math.pow(Math.sin(a), petit ? 1 : 0.8); }
        return { x: px, y: py, l: x, d: (i * 37) % 100 / 100 };
      });
      if (this.cadre) { const [co, ce, cs, cn] = this.cadre, z = Math.min((this.l - 2 * marge) / (ce - co), (this.h - 2 * marge) / (cn - cs)), zx = (this.l - (ce - co) * z) / 2, zy = (this.h - (cn - cs) * z) / 2; this.points.forEach((p) => { p.x = zx + (p.l.lon - co) * z; p.y = zy + (cn - p.l.lat) * z; }); this.ech = z; } else this.ech = k;
      // Perles qui clignotent : elles montrent qu'on peut toucher un point.
      const lim = (q) => q.x > 8 && q.y > 8 && q.x < this.l - 8 && q.y < this.h - 8;
      this.reperes = (this.appels || []).map((c) => this.points.find((q) => q.l.code === c)).filter((q) => q && lim(q)).map((q) => ({ x: q.x, y: q.y, l: q.l }));
      this.vif = this.collier && !matchMedia('(prefers-reduced-motion: reduce)').matches; this.rayon = Math.max(1.7, Math.min(7, this.ech * 0.42));
      if (anciens) { const t0 = performance.now(), but = this.points.map((p) => [p.x, p.y]), duree = matchMedia('(prefers-reduced-motion: reduce)').matches ? 1 : 550, pas = (t) => { const a = Math.min(1, (t - t0) / duree), e = 1 - (1 - a) ** 3; this.points.forEach((p, n) => { p.x = anciens[n][0] + (but[n][0] - anciens[n][0]) * e; p.y = anciens[n][1] + (but[n][1] - anciens[n][1]) * e; }); this.peindre(); if (a < 1) this.image = requestAnimationFrame(pas); }; this.image = requestAnimationFrame(pas); return; }
      if (premier && !matchMedia('(prefers-reduced-motion: reduce)').matches) { const t0 = performance.now(), pas = (t) => { const a = Math.min(1, (t - t0) / 1300); this.peindre(a); if (a < 1) this.image = requestAnimationFrame(pas); }; this.image = requestAnimationFrame(pas); setTimeout(() => this.peindre(), 1500); } else this.peindre();
    },
    peindre(a = 1) {
      const g = this.ctx; if (!g) return; g.clearRect(0, 0, this.l, this.h); const v = this.visibles;
      if (this.collier) { const s = this.points.filter((p) => p.l.diaspora).sort((p, q) => q.x - p.x); g.beginPath(); s.forEach((p, i) => (i ? g.lineTo(p.x, p.y) : g.moveTo(p.x, p.y))); g.strokeStyle = '#D2B08F'; g.lineWidth = 1.5; g.globalAlpha = a; g.stroke(); g.globalAlpha = 1; }
      for (const passe of [0, 1]) for (const p of this.points) {
        const vu = !v || v.has(p.l.code); if (vu !== !!passe) continue; const m = Math.max(0, Math.min(1, a * 1.8 - p.d * 0.8)), e = 1 - (1 - m) ** 3; if (!e) continue;
        const filtre = v && v.size < 400 && vu, r = this.rayon * (filtre ? 1.6 : 1) * (p.l.diaspora && this.collier ? 1.5 : 1), y = p.y + (p.oy || 0) - (1 - e) * 60, px = p.x + (p.ox || 0);
        g.globalAlpha = vu ? e : 0.32; g.fillStyle = !vu ? '#D9CDB6' : this.mode === 'secret' ? '#FFC24B' : this.mode === 'vie' ? (p.l.vie == null ? '#655A4A' : TEINTE_VIE[p.l.vie]) : couleurFamille(p.l.famille);
        g.beginPath(); g.arc(px, y, r, 0, 7); g.fill(); if (vu && this.rayon > 2) { g.fillStyle = 'rgba(255,253,248,.55)'; g.beginPath(); g.arc(px - r * 0.3, y - r * 0.3, r * 0.3, 0, 7); g.fill(); }
        if (p.l.code === this.choisie) { g.globalAlpha = 1; g.strokeStyle = '#2A251E'; g.lineWidth = 2.5; g.beginPath(); g.arc(p.x, y, r + 6, 0, 7); g.stroke(); }
      } g.globalAlpha = 1;
    },
    // Les perles s'écartent du doigt puis reviennent à leur place.
    vivre() { if (this.boucle || !this.vif) return; this.boucle = true; const pas = () => { let bouge = false; for (const p of this.points) { let ox = p.ox || 0, oy = p.oy || 0, vx = p.vx || 0, vy = p.vy || 0; if (this.doigt) { const dx = p.x + ox - this.doigt[0], dy = p.y + oy - this.doigt[1], d = Math.hypot(dx, dy); if (d < 46 && d > 0.1) { const f = (46 - d) * 0.05; vx += dx / d * f; vy += dy / d * f; } } vx = (vx - ox * 0.06) * 0.82; vy = (vy - oy * 0.06) * 0.82; ox += vx; oy += vy; if (Math.abs(ox) + Math.abs(oy) + Math.abs(vx) + Math.abs(vy) < 0.05) { ox = oy = vx = vy = 0; } else bouge = true; p.ox = ox; p.oy = oy; p.vx = vx; p.vy = vy; } this.peindre(); if (bouge || this.doigt) this.image = requestAnimationFrame(pas); else this.boucle = false; }; this.image = requestAnimationFrame(pas); },
    secouer() { if (!this.vif) return; for (const p of this.points) { const a = Math.random() * 6.28, f = 12 + Math.random() * 46; p.vx = Math.cos(a) * f; p.vy = Math.sin(a) * f; } [0, 1, 2, 1, 2].forEach((n, i) => frapper(n, i * 0.09)); this.vivre(); },
    proche(e) { const r = this.$el.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top; let m = null, d = e.pointerType === 'touch' ? 26 : 14; for (const p of this.points || []) { if (this.visibles && !this.visibles.has(p.l.code)) continue; const n = Math.hypot(p.x - x, p.y - y); if (n < d) { d = n; m = p; } } return m; },
    bouger(e) { if (this.vif && e.pointerType !== 'touch') { const r = this.$el.getBoundingClientRect(); this.doigt = [e.clientX - r.left, e.clientY - r.top]; this.vivre(); } if (this.muet) return; const p = this.proche(e); this.survol = p?.l || null; if (p) { this.x = p.x; this.y = p.y; } },
    // Au doigt : un appui montre le nom, un second ouvre la page.
    toucher(e) { const p = this.proche(e); if (!p) { this.survol = null; return; } if (e.pointerType === 'touch' && !this.muet && this.mode !== 'secret' && this.vu !== p.l.code) { this.vu = p.l.code; this.survol = p.l; this.x = p.x; this.y = p.y; return; } this.$emit('ouvrir', p.l); },
    nomsPays,
  },
};
</script>
