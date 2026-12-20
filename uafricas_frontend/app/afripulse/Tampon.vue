<template>
<span class="tampon" :class="{ obtenu, visite }" :style="obtenu ? { color: encre, transform: 'rotate(' + angle + 'deg)' } : null">
  <svg viewBox="0 0 100 100" aria-hidden="true">
    <defs><path :id="arc" d="M50 50m-37 0a37 37 0 1 1 74 0a37 37 0 1 1 -74 0"></path></defs>
    <circle cx="50" cy="50" r="47" class="bord"></circle><circle cx="50" cy="50" r="30" class="bord fin"></circle>
    <svg x="28" y="28" width="44" height="44" :viewBox="cadre"><path :d="forme.trace" class="pays"></path></svg>
    <text v-if="obtenu" class="tour"><textPath :href="'#' + arc" startOffset="25%" text-anchor="middle">{{ nom.toUpperCase() }}</textPath></text>
    <text v-if="obtenu" class="tour petit"><textPath :href="'#' + arc" startOffset="75%" text-anchor="middle">{{ visite ? 'VISITÉ' : 'DEVINÉ' }}</textPath></text>
  </svg>
  <b>{{ nom }}</b>
</span>
</template>

<script>
import { FORMES } from './carte.js';
import { CODES_VISA } from './visas.js';
import { nomPays } from './composants.js';

export default {
  props: { pays: { type: String, required: true }, obtenu: Boolean, visite: Boolean, date: { type: String, default: '' } },
  computed: {
    forme() { return FORMES[this.pays]; },
    rang() { return CODES_VISA.indexOf(this.pays); },
    encre() { return ['#A74916', '#187A18', '#2B2D6E', '#8A2F5B'][this.rang % 4]; },
    angle() { return ((this.rang * 37) % 25) - 12; },
    cadre() { const [x, y, l, h] = this.forme.cadre, c = Math.max(l, h) * 1.12; return `${x + l / 2 - c / 2} ${y + h / 2 - c / 2} ${c} ${c}`; },
    nom() { return nomPays(this.pays); },
    arc() { return 'arc-' + this.pays; },
  },
};
</script>
