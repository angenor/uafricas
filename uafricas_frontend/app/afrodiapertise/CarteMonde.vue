<template>
<div class="carte-monde" :class="{ fixe, prise: saisie && saisie.bouge }">
  <div ref="toile" class="toile" @wheel="molette" @pointerdown="saisir" @pointermove="glisser" @pointerleave="saisie = null">
  <svg :viewBox="boite.map((v) => v.toFixed(2)).join(' ')" role="group" aria-label="Carte du monde. Le choix du pays se fait aussi dans les listes.">
    <defs>
      <pattern v-for="(p, nom) in POINTS" :id="'points-' + nom" :key="nom" width="4.6" height="4.6" patternUnits="userSpaceOnUse" :patternTransform="'scale(' + maille + ')'"><rect width="4.6" height="4.6" :fill="p[0]"></rect><circle cx="2.3" cy="2.3" :r="p[2]" :fill="p[1]"></circle></pattern>
      <radialGradient id="lueur" gradientUnits="userSpaceOnUse" cx="685" cy="385" r="335"><stop offset="0" stop-color="#FFC24B" stop-opacity=".62"></stop><stop offset=".5" stop-color="#FFC24B" stop-opacity=".26"></stop><stop offset="1" stop-color="#FFC24B" stop-opacity="0"></stop></radialGradient>
      <linearGradient id="relief" gradientUnits="userSpaceOnUse" x1="560" y1="220" x2="790" y2="590"><stop offset="0" stop-color="#FFC75A"></stop><stop offset=".5" stop-color="#EE8A3E"></stop><stop offset="1" stop-color="#B04E1A"></stop></linearGradient>
      <linearGradient id="brume" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFDF8"></stop><stop offset=".35" stop-color="#FFFDF8"></stop><stop offset="1" stop-color="#FFFDF8" stop-opacity="0"></stop></linearGradient>
      <clipPath id="rond-visage"><circle r="16"></circle></clipPath>
    </defs>
    <path class="terres" :d="TERRES"></path>
    <template v-for="c in monde" :key="c.nom">
      <path class="lieu" :class="['c-' + c.type, { choisi: c.nom === lieu || (depart && c.nom === depart.pays), pale: visibles && !visibles.includes(c.nom) }]" :d="c.trace" @click="cliquer('lieu', c.nom)" @mouseenter="survol = c" @mouseleave="survol = null"></path>
      <circle v-if="c.ile" class="lieu" :class="['c-' + c.type, { choisi: c.nom === lieu || (depart && c.nom === depart.pays), pale: visibles && !visibles.includes(c.nom) }]" :cx="c.x" :cy="c.y" :r="Math.max(2, 5 * k)" @click="cliquer('lieu', c.nom)" @mouseenter="survol = c" @mouseleave="survol = null"></circle>
    </template>
    <rect class="brume" x="-900" y="-72" width="3000" height="70"></rect><rect class="brume" x="-900" y="660.9" width="3000" height="70" transform="rotate(180 600 695.9)"></rect>
    <circle class="lueur" cx="685" cy="385" r="335"></circle>
    <path class="ombre" :d="TRACE_AFRIQUE" :transform="'translate(' + 5 * relief + ' ' + 16 * relief + ')'"></path><path class="tranche" :d="TRACE_AFRIQUE" :transform="'translate(0 ' + 5 * relief + ')'"></path><path class="tranche" :d="TRACE_AFRIQUE" :transform="'translate(0 ' + 2.5 * relief + ')'"></path>
    <path class="sahara" :d="TRACE_SAHARA"><title>Sahara occidental</title></path>
    <g :class="{ 'un-choisi': pays }">
      <path v-for="(p, i) in PAYS_AFRIQUE" :key="p.nom" class="pays" :class="{ choisi: p.nom === pays || p.nom === but }" :d="p.trace" :fill-opacity="[1, .9, .8, .95][i * 3 % 4]" @click="cliquer('pays', p.nom)" @mouseenter="survol = p" @mouseleave="survol = null"></path>
      <circle v-for="p in PAYS_AFRIQUE.filter((x) => x.ile)" :key="p.nom" class="pays" :class="{ choisi: p.nom === pays || p.nom === but }" :cx="p.x" :cy="p.y" :r="Math.max(2.5, 6 * k)" @click="cliquer('pays', p.nom)" @mouseenter="survol = p" @mouseleave="survol = null"></circle>
    </g>
    <template v-for="(t, i) in pays ? [] : fils" :key="'f' + i"><path class="fil" :d="t" :stroke-width="1.1 * k"></path><path class="etincelle" :d="t" pathLength="1" :stroke-width="2.6 * k" :style="{ animationDelay: -i * 1.3 + 's', animationDuration: 4 + i % 3 + 's' }"></path></template>
    <path v-for="t in traits" :key="t" class="arc actif" :d="t" pathLength="1" :stroke-width="2.4 * k"></path>
    <g v-for="b in bouts" :key="b.join()" class="bout" :transform="'translate(' + b[0] + ' ' + b[1] + ') scale(' + k + ')'"><circle class="onde" r="16"></circle><circle r="5"></circle></g>
    <g v-for="p in pastilles" :key="p.nom" class="pastille" :transform="'translate(' + p.x + ' ' + p.y + ') scale(' + k + ')'"><template v-if="p.grande"><circle r="11"></circle><text y="4.500" text-anchor="middle">{{ p.n }}</text></template><circle v-else r="4"></circle></g>
    <circle v-if="depart" class="depart" :cx="depart.x" :cy="depart.y" :r="8 * k" :stroke-width="3 * k"></circle>
    <g v-for="v in tetes" :key="v.id" class="visage" :class="{ actif: v.id === actif }" :transform="'translate(' + v.x + ' ' + v.y + ') scale(' + k * (v.id === actif ? 1.4 : 1) + ')'" @click="cliquer('visage', v.id)"><circle class="halo" r="20"></circle><circle r="18"></circle><image :href="v.photo" x="-16" y="-16" width="32" height="32" clip-path="url(#rond-visage)"></image><title>{{ v.nom }}</title></g>
    <g v-if="etiquette" :transform="'translate(' + etiquette.x + ' ' + etiquette.y + ') scale(' + k + ')'"><text class="nom-pays" :class="{ haut: comptes[etiquette.nom] }" :y="comptes[etiquette.nom] ? -17 : 5" text-anchor="middle">{{ etiquette.nom }}</text></g>
  </svg></div>
  <button v-if="vedette && !visage" :key="vedette.id" type="button" class="vedette" :class="{ gauche: placeVedette.gauche }" :style="placeVedette.style" @click="$emit('visage', vedette.id)"><b>{{ vedette.qui }}</b>{{ vedette.metier }}<small>{{ vedette.ville }} → {{ vedette.vers }}</small></button>
  <div v-if="!fixe" class="zoom" role="group" aria-label="Carte"><button type="button" @click="retourMonde">Monde</button><button type="button" @click="voirAfrique">Afrique</button><button type="button" aria-label="Rapprocher" @click="zoomer(.7)">+</button><button type="button" aria-label="Éloigner" @click="zoomer(1.4)">−</button></div>
</div>
</template>

<script>
import { COMMUNAUTES } from './communautes.js';
import { PAYS_AFRIQUE, TRACE_SAHARA, TERRES, PAYS_MONDE } from './carte.js';
import { GRAND_ECRAN, TRACE_AFRIQUE, POINTS, VUE_MONDE, espacer, VUE_AFRIQUE } from './carte-monde.js';

export default {
  props: {
    pays: { type: String, default: '' }, // pays africain choisi : la carte s'en approche
    lieu: { type: String, default: '' }, // pays des diasporas choisi
    but: { type: String, default: '' }, // pays d'arrivée du pont
    depart: { type: Object, default: null }, // ville de départ du pont
    traits: { type: Array, default: () => [] },
    comptes: { type: Object, default: () => ({}) }, // nombre d'annonces ou d'experts par pays
    visages: { type: Array, default: () => [] },
    visage: { type: String, default: '' },
    visibles: { type: Array, default: null }, // pays des diasporas à mettre en valeur
    cadre: { type: Array, default: null },
    base: { type: Array, default: () => VUE_MONDE }, // vue quand rien n'est choisi
    decale: { type: Number, default: 0 },
    fils: { type: Array, default: () => [] }, // liens fins, parcourus par une lumière
    vedette: { type: Object, default: null }, // expert présenté à côté de son visage
    fixe: Boolean,
  },
  emits: ['pays', 'lieu', 'visage', 'monde'],
  data: () => ({ PAYS_AFRIQUE, TERRES, TRACE_SAHARA, TRACE_AFRIQUE, POINTS, monde: PAYS_MONDE.map((p) => ({ ...p, type: COMMUNAUTES.find((c) => c.nom === p.nom)?.type })), boite: [...VUE_MONDE], large: 900, haut: 560, survol: null, saisie: null, image: 0 }),
  computed: {
    // Une unité de la carte pour un point de l'écran : les repères gardent toujours la même taille.
    k() { return this.boite[2] / this.large; },
    pastilles() {
      const tous = PAYS_AFRIQUE.filter((p) => this.comptes[p.nom]).map((p) => ({ nom: p.nom, x: p.x, y: p.y, n: this.comptes[p.nom] })).sort((a, b) => (b.nom === this.pays) - (a.nom === this.pays) || b.n - a.n);
      const grandes = espacer(tous, 23 * this.k);
      return tous.map((p) => ({ ...p, grande: grandes.includes(p) }));
    },
    actif() { return this.visage || this.vedette?.id || ''; },
    tetes() { return espacer([...this.visages].sort((a, b) => (b.id === this.actif) - (a.id === this.actif)), 38 * this.k); },
    // Les points gardent à peu près la même taille quand on zoome.
    maille() { return 2 ** Math.round(Math.log2(this.k)); },
    relief() { return Math.min(1, this.k); },
    bouts() { return this.traits.map((t) => t.split(' ').slice(-2)); },
    placeVedette() { const x = (this.vedette.x - this.boite[0]) / this.k, y = (this.vedette.y - this.boite[1]) / this.k; return { gauche: x > this.large - 300, style: { left: x + 'px', top: y + 'px' } }; },
    etiquette() { const nom = this.pays || this.lieu || this.but; return this.survol || [...PAYS_AFRIQUE, ...this.monde].find((p) => p.nom === nom); },
    // Sur l’accueil, la fiche ouverte cache la droite : on recule pour garder visibles l’Afrique et la personne.
    recul() {
      const p = this.decale && GRAND_ECRAN.matches && (this.visages.find((v) => v.id === this.visage) || this.monde.find((c) => c.nom === this.lieu));
      if (!p) return null;
      const g = Math.min(p.x, 520) - 110, l = Math.max(760, (Math.max(p.x, 880) + 30 - g) * this.large / Math.max(300, this.large - 370));
      return [g, 350 - l * this.haut / this.large / 2, l, l * this.haut / this.large];
    },
    cible() {
      if (this.cadre) return this.cadre;
      const p = this.pays && PAYS_AFRIQUE.find((x) => x.nom === this.pays);
      if (!p) return this.recul || this.base;
      const cote = Math.max(150, p.cadre.split(' ')[2] * 1.7);
      return [p.x - cote / 2, p.y - cote / 2, cote, cote];
    },
  },
  watch: { cible(c) { this.viser(c); } },
  mounted() {
    this.veille = new ResizeObserver(() => this.mesurer());
    this.veille.observe(this.$refs.toile);
    this.mesurer();
  },
  beforeUnmount() { this.veille.disconnect(); cancelAnimationFrame(this.image); },
  methods: {
    mesurer() {
      const r = this.$refs.toile.getBoundingClientRect();
      if (!r.width || !r.height) return;
      Object.assign(this, { large: r.width, haut: r.height });
      cancelAnimationFrame(this.image);
      this.boite = this.ajuster(this.cible);
    },
    // Agrandit le cadre demandé aux proportions de la fenêtre.
    ajuster([x, y, l, h]) {
      const r = this.large / this.haut, nl = Math.max(l, h * r), nh = Math.max(h, l / r);
      return [x - (nl - l) / 2 + nl * (l < 600 ? this.decale : 0), y - (nh - h) / 2, nl, nh];
    },
    viser(cadre) {
      cancelAnimationFrame(this.image);
      const de = [...this.boite], vers = this.ajuster(cadre), debut = performance.now();
      if (matchMedia('(prefers-reduced-motion: reduce)').matches) { this.boite = vers; return; }
      const pas = (t) => {
        const a = Math.min(1, (t - debut) / 650), e = 1 - (1 - a) ** 3;
        this.boite = de.map((v, i) => v + (vers[i] - v) * e);
        if (a < 1) this.image = requestAnimationFrame(pas);
      };
      this.image = requestAnimationFrame(pas);
    },
    zoomer(f, x = this.boite[0] + this.boite[2] / 2, y = this.boite[1] + this.boite[3] / 2) {
      const l = Math.min(1900, Math.max(60, this.boite[2] * f)), g = l / this.boite[2];
      this.boite = [x - (x - this.boite[0]) * g, y - (y - this.boite[1]) * g, l, this.boite[3] * g];
    },
    molette(e) {
      if (this.fixe || !GRAND_ECRAN.matches) return;
      e.preventDefault();
      cancelAnimationFrame(this.image);
      const r = this.$refs.toile.getBoundingClientRect();
      this.zoomer(e.deltaY > 0 ? 1.15 : .87, this.boite[0] + (e.clientX - r.left) * this.k, this.boite[1] + (e.clientY - r.top) * this.k);
    },
    saisir(e) { if (!this.fixe && e.pointerType === 'mouse' && e.button === 0) this.saisie = { x: e.clientX, y: e.clientY, boite: [...this.boite], bouge: false }; },
    glisser(e) {
      if (!this.saisie) return;
      if (!(e.buttons & 1)) { this.saisie = null; return; }
      const dx = e.clientX - this.saisie.x, dy = e.clientY - this.saisie.y;
      if (Math.hypot(dx, dy) < 5 && !this.saisie.bouge) return;
      cancelAnimationFrame(this.image);
      this.saisie.bouge = true;
      const b = this.saisie.boite;
      this.boite = [b[0] - dx * this.k, b[1] - dy * this.k, b[2], b[3]];
    },
    // Après un glissement, le relâchement de la souris n'est pas un clic.
    cliquer(nom, valeur) { const glisse = this.saisie?.bouge; this.saisie = null; if (!glisse && !this.fixe) this.$emit(nom, valeur); },
    retourMonde() { this.$emit('monde'); this.viser(this.base[2] < 600 ? VUE_MONDE : this.base); },
    voirAfrique() { this.viser(VUE_AFRIQUE); },
  },
};
</script>
