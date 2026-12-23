<template>
<div class="feuillets">
  <div ref="zone" class="feuille" :style="{ '--cols': cols, '--rang': (rang || hauteur) + 'px', gap: ecart + 'px' }"><slot :vus="vus"></slot></div>
  <div v-if="pages > 1" class="pager" role="group" aria-label="Pages"><button type="button" aria-label="Page précédente" :disabled="page === 1" @click="page -= 1">‹</button><span>{{ page }} / {{ pages }}</span><button type="button" aria-label="Page suivante" :disabled="page === pages" @click="page += 1">›</button></div>
</div>
</template>

<script>
import { GRAND_ECRAN } from './carte-monde.js';

export default {
  props: { liste: { type: Array, required: true }, hauteur: { type: Number, required: true }, largeur: { type: Number, default: 360 }, colonnes: { type: Number, default: 3 }, repli: { type: Number, default: 6 }, ecart: { type: Number, default: 14 } },
  data: () => ({ page: 1, cols: 1, rangs: 2, rang: 0 }),
  computed: {
    parPage() { return Math.max(1, this.cols * this.rangs); },
    pages() { return Math.max(1, Math.ceil(this.liste.length / this.parPage)); },
    vus() { const p = Math.min(this.page, this.pages); return this.liste.slice((p - 1) * this.parPage, p * this.parPage); },
    cle() { return this.liste.map((x) => x.id || x.nom || x).join('|'); },
  },
  watch: { cle() { this.page = 1; }, pages(n) { if (this.page > n) this.page = n; } },
  mounted() { this.veille = new ResizeObserver(() => this.mesurer()); this.veille.observe(this.$refs.zone); GRAND_ECRAN.addEventListener('change', this.mesurer); this.mesurer(); },
  beforeUnmount() { this.veille.disconnect(); GRAND_ECRAN.removeEventListener('change', this.mesurer); },
  methods: {
    mesurer() {
      const r = this.$refs.zone.getBoundingClientRect();
      if (!r.width) return;
      this.cols = Math.min(this.colonnes, Math.max(1, Math.floor((r.width + this.ecart) / (this.largeur + this.ecart))));
      this.rangs = GRAND_ECRAN.matches ? Math.max(1, Math.floor((r.height + this.ecart + 1) / (this.hauteur + this.ecart))) : Math.ceil(this.repli / this.cols);
      // Les cartes s’étirent un peu pour occuper la place libre.
      this.rang = GRAND_ECRAN.matches ? Math.min(this.hauteur * 1.3, Math.max(this.hauteur * .85, (r.height - this.ecart * (this.rangs - 1)) / this.rangs)) : this.hauteur;
    },
  },
};
</script>
