<template>
<div class="carte" :class="{ photos, sombre, saisie: glisse, recadree: autour.length }" @pointermove="suivre" @pointerup="relacher" @pointerleave="relacher(); survoler('')">
  <svg ref="dessin" :viewBox="cadre" preserveAspectRatio="xMidYMid meet" role="group" aria-label="Carte de l’Afrique" @pointerdown="appui" @wheel="molette">
    <defs v-if="photos"><pattern v-for="p in pays" :key="p.c" :id="'vue-' + p.c" patternUnits="userSpaceOnUse" :x="p.cadre[0]" :y="p.cadre[1]" :width="p.cadre[2]" :height="p.cadre[3]"><image :href="p.photo" :width="p.cadre[2]" :height="p.cadre[3]" preserveAspectRatio="xMidYMid slice"></image></pattern></defs>
    <g class="socle" aria-hidden="true"><path v-for="p in pays" :key="p.c" :d="p.trace"></path><path v-for="(t, i) in neutres" :key="i" :d="t"></path></g>
    <path v-for="(t, i) in neutres" :key="'n' + i" :d="t" class="neutre"></path>
    <path v-for="p in pays" :key="p.c" :d="p.trace" class="pays" :class="{ choisi: p.c === choisi, eteint: eteints.includes(p.c), survole: p.c === survol }" :fill="remplir(p.c)" tabindex="0" role="button" :aria-label="nom(p.c)" @click="toucher(p.c)" @keydown.enter="toucher(p.c)" @pointerenter="survoler(p.c)" @focus="survoler(p.c)"></path>
    <path v-if="choisi && photos" :d="pays.find((p) => p.c === choisi).trace" class="contour"></path>
    <circle v-for="i in iles" :key="'i' + i.c" :cx="i.x" :cy="i.y" :r="4.6 * unite" class="ile" :class="{ eteint: eteints.includes(i.c), choisi: i.c === choisi }" :style="photos ? null : { fill: couleurs[i.c], stroke: couleurs[i.c] }" @click="toucher(i.c)" @pointerenter="survoler(i.c)"></circle>
    <g class="arcs" aria-hidden="true"><path v-for="(a, i) in arcs" :key="a.c" :d="a.trace" :style="{ animationDelay: (i % 12) * 60 + 'ms', strokeWidth: .7 * unite }"></path></g>
    <path v-if="ligne" :d="ligne" class="route" :style="{ strokeWidth: 1.1 * unite }"></path>
    <text v-for="e in etiquettes" :key="'e' + e.c" :x="e.x" :y="e.y" class="etiquette" :style="{ fontSize: 13 / echelle + 'px', strokeWidth: 3 / echelle }">{{ e.nom }}</text>
    <g v-for="p in points" :key="p.id" class="point-carte" :class="{ actif: p.actif }" :transform="'translate(' + p.x + ' ' + p.y + ') scale(' + unite + ')'" tabindex="0" role="button" :aria-label="p.nom" @click.stop="$emit('point', p.id)" @keydown.enter="$emit('point', p.id)"><circle r="5" class="cible"></circle><circle v-if="p.actif" r="4.600" class="onde" :style="{ fill: p.couleur }"></circle><circle :r="p.actif ? 3.4 : sombre ? 2.6 : 2" :style="{ fill: p.couleur }"></circle></g>
    <g v-for="p in route" :key="'r' + p.n" class="etape-carte" :transform="'translate(' + p.x + ' ' + p.y + ') scale(' + unite + ')'"><circle r="4.200"></circle><text y="1.700">{{ p.n }}</text></g>
    <g v-if="origine" class="depart-carte" :transform="'translate(' + origine.x + ' ' + origine.y + ') scale(' + unite + ')'"><circle r="5" class="onde"></circle><circle r="2.300"></circle></g>
  </svg>
  <div v-if="texte && !glisse" class="bulle-carte" :class="{ gauche: bulle.gauche }" :style="{ left: bulle.x + 'px', top: bulle.y + 'px' }"><b>{{ texte.titre }}</b><span v-for="(l, i) in texte.lignes" :key="i">{{ l }}</span></div>
  <div v-if="!fixe" class="zoom" role="group" aria-label="Zoom"><button type="button" aria-label="Agrandir" @click="agrandir(1.6)"><Icone nom="plus"></Icone></button><button type="button" aria-label="Réduire" :disabled="zoom === 1" @click="agrandir(1 / 1.6)"><Icone nom="moins"></Icone></button></div>
</div>
</template>

<script>
import { FORMES, FORMES_NEUTRES } from './carte.js';
import { PAYS } from './pays.js';
import { MONDE } from './visas.js';
import Icone from './Icone.vue';
import { adressePhoto } from './composants.js';
import { PLAN, placer, ILES, centrePays } from './carte-afrique.js';

export default {
  components: { Icone },
  props: {
    photos: Boolean,                                   // chaque pays rempli par sa photo
    couleurs: { type: Object, default: () => ({}) },   // { code: couleur }
    eteints: { type: Array, default: () => [] },       // pays hors des filtres
    choisi: { type: String, default: '' },
    depart: { type: String, default: '' },             // pays d'où partent les trajets
    vers: { type: Array, default: () => [] },          // pays reliés au départ
    points: { type: Array, default: () => [] },        // { id, x, y, couleur, nom, actif }
    route: { type: Array, default: () => [] },         // points reliés dans l'ordre : { x, y, n }
    autour: { type: Array, default: () => [] },        // la carte se recadre sur ces pays
    noms: Boolean,
    sombre: Boolean,
    fixe: Boolean,                                     // sans zoom
    detail: { type: Function, default: null },         // code → texte de la bulle
  },
  emits: ['pays', 'point', 'survol'],
  data() { return { zoom: 1, centre: null, glisse: null, bouge: false, survol: '', bulle: { x: 0, y: 0 }, largeur: 0, hauteur: 0 }; },
  computed: {
    pays() { return Object.entries(FORMES).map(([c, f]) => ({ c, ...f, photo: adressePhoto(PAYS[c].sites[0]?.photo, true) })); },
    neutres() { return FORMES_NEUTRES; },
    iles() { return ILES.map((c) => ({ c, ...centrePays(c) })); },
    vue() {
      if (this.autour.length) {
        const b = this.autour.map((c) => FORMES[c].cadre), x = Math.min(...b.map((v) => v[0])), y = Math.min(...b.map((v) => v[1])), l = Math.max(...b.map((v) => v[0] + v[2])) - x, h = Math.max(...b.map((v) => v[1] + v[3])) - y, m = Math.max(l, h, 20) * .35;
        return { x: x - m, y: y - m, l: l + 2 * m, h: h + 2 * m };
      }
      const l = PLAN.l / this.zoom, h = PLAN.h / this.zoom, c = this.centre || { x: PLAN.x + PLAN.l / 2, y: PLAN.y + PLAN.h / 2 };
      const borne = (v, min, max) => Math.min(Math.max(v, min), max);
      return { x: borne(c.x - l / 2, PLAN.x, PLAN.x + PLAN.l - l), y: borne(c.y - h / 2, PLAN.y, PLAN.y + PLAN.h - h), l, h };
    },
    cadre() { const v = this.vue; return `${v.x} ${v.y} ${v.l} ${v.h}`; },
    unite() { return Math.sqrt(this.vue.l / PLAN.l); },
    // Pixels par unité du dessin : les noms gardent la même taille à l'écran et n'apparaissent que s'ils tiennent.
    echelle() { return Math.min(this.largeur / this.vue.l, this.hauteur / this.vue.h) || 1; },
    origine() {
      if (PAYS[this.depart]) return { x: PAYS[this.depart].cx, y: PAYS[this.depart].cy };
      const m = MONDE[this.depart];
      if (!m) return null;
      const p = placer(Math.max(-60, Math.min(70, m.lat)), m.lon);
      // Hors d'Afrique : le trajet entre par le bord de la carte.
      return { x: Math.min(Math.max(p.x, PLAN.x + 3), PLAN.x + PLAN.l - 3), y: Math.min(Math.max(p.y, PLAN.y + 3), PLAN.y + PLAN.h - 3), dehors: true };
    },
    arcs() {
      const a = this.origine;
      return a ? this.vers.filter((c) => c !== this.depart).map((c) => { const b = { x: PAYS[c].cx, y: PAYS[c].cy }, d = Math.hypot(b.x - a.x, b.y - a.y); return { c, b, trace: `M${a.x} ${a.y}Q${(a.x + b.x) / 2} ${(a.y + b.y) / 2 - d * .22} ${b.x} ${b.y}` }; }) : [];
    },
    ligne() { return this.route.length > 1 ? 'M' + this.route.map((p) => `${p.x} ${p.y}`).join('L') : ''; },
    // Les grands pays d'abord ; un nom qui en toucherait un autre attend que l'on agrandisse.
    etiquettes() {
      if (!this.noms) return [];
      const k = this.echelle, mis = [];
      const l = Object.keys(FORMES).filter((c) => !ILES.includes(c)).map((c) => { const [, , w, h] = FORMES[c].cadre, p = centrePays(c), nom = PAYS[c].nom; return { c, nom, ...p, w: w * k, h: h * k, lt: nom.length * 6.8, aire: w * h }; });
      for (const e of l.sort((a, b) => b.aire - a.aire)) if (e.w > e.lt * .95 && e.h > 16 && !mis.some((m) => Math.abs(m.x - e.x) * k < (m.lt + e.lt) / 2 && Math.abs(m.y - e.y) * k < 15)) mis.push(e);
      return mis;
    },
    texte() { return this.survol && this.detail ? this.detail(this.survol) : null; },
  },
  watch: { choisi(c) { this.montrer(c); } },
  mounted() {
    this.montrer(this.choisi);
    this.oeil = new ResizeObserver(() => { this.largeur = this.$refs.dessin?.clientWidth || 0; this.hauteur = this.$refs.dessin?.clientHeight || 0; });
    this.oeil.observe(this.$el);
  },
  beforeUnmount() { this.oeil.disconnect(); },
  methods: {
    montrer(c) { if (this.fixe) return; if (!c) { this.zoom = 1; this.centre = null; } },
    agrandir(k) { this.centre ||= { x: PLAN.x + PLAN.l / 2, y: PLAN.y + PLAN.h / 2 }; this.zoom = Math.min(6, Math.max(1, this.zoom * k)); if (this.zoom === 1) this.centre = null; },
    entourer(c) { this.zoom = 1; this.centre = null; if (c) { const [, , l, h] = FORMES[c].cadre; this.centre = centrePays(c); this.zoom = Math.min(5, Math.max(1.6, 70 / Math.max(l, h))); } },
    appui(e) { if (this.fixe || this.zoom === 1) return; this.glisse = { x: e.clientX, y: e.clientY, c: { x: this.vue.x + this.vue.l / 2, y: this.vue.y + this.vue.h / 2 } }; this.bouge = false; },
    suivre(e) {
      const r = this.$el.getBoundingClientRect();
      this.bulle = { x: e.clientX - r.left, y: e.clientY - r.top, gauche: e.clientX - r.left > r.width * .6 };
      if (!this.glisse) return;
      const k = this.vue.l / this.$refs.dessin.clientWidth, dx = e.clientX - this.glisse.x, dy = e.clientY - this.glisse.y;
      if (Math.hypot(dx, dy) > 5) this.bouge = true;
      this.centre = { x: this.glisse.c.x - dx * k, y: this.glisse.c.y - dy * k };
    },
    relacher() { this.glisse = null; },
    molette(e) { if (this.fixe || !matchMedia('(min-width: 1024px)').matches) return; e.preventDefault(); this.agrandir(e.deltaY < 0 ? 1.25 : .8); },
    toucher(c) { if (!this.bouge) this.$emit('pays', c); },
    survoler(c) { this.survol = c; this.$emit('survol', c); },
    nom(c) { return PAYS[c].nom; },
    remplir(c) { return this.photos ? `url(#vue-${c})` : this.couleurs[c] || '#E4D8C2'; },
  },
};
</script>
