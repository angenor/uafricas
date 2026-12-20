<template>
<div class="climat">
  <button v-for="(b, m) in barres" :key="m" type="button" :class="{ ici: m === mois }" :aria-label="b.titre" :title="b.titre" :aria-pressed="m === mois" @click="$emit('mois', m)"><em>{{ b.t }}°</em><i><b :style="{ height: b.h + '%', background: b.meteo.couleur }"></b></i><span>{{ b.nom[0] }}</span></button>
</div>
</template>

<script>
import { MOIS } from './reference.js';
import { PAYS } from './pays.js';
import { accorder, meteoDe } from './composants.js';

export default {
  props: { pays: { type: String, required: true }, mois: { type: Number, default: -1 } },
  emits: ['mois'],
  computed: {
    barres() {
      const max = Math.max(60, ...PAYS[this.pays].climat.map((x) => x[1]));
      return PAYS[this.pays].climat.map(([t, p, j], m) => ({ t, h: Math.round(8 + (p / max) * 92), meteo: meteoDe(this.pays, m), nom: MOIS[m], titre: `${MOIS[m]} : ${t} °C, ${p} mm de pluie, ${accorder(j, 'jour', 'jours')} de pluie` }));
    },
  },
};
</script>
