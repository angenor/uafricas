<template>
<svg class="etoffe" :viewBox="'0 0 ' + Math.max(1, fils.length) * 16 + ' 64'" :style="{ height: haut + 'px' }" :preserveAspectRatio="niveaux ? 'xMinYMid meet' : 'xMinYMid slice'" aria-hidden="true"><g v-for="t in traces" :key="t.i" :transform="'translate(' + t.x + ' 0)'"><rect width="16.400" height="64" :fill="t.fond"/><path :d="t.d" :fill="t.c"/></g></svg>
</template>

<script>
import { TEINTES, lettres } from './etoffe.js';

export default {
  props: { mot: String, haut: { type: Number, default: 64 }, colonnes: { type: Number, default: 60 }, niveaux: Array },
  computed: {
    fils() {
      const l = lettres(this.mot);
      if (this.niveaux) return this.niveaux.map((v, i) => ({ i, plein: true, c: Object.values(TEINTES)[Math.min(4, Math.floor(v * 5))], h: 8 + v * 52 }));
      return Array.from({ length: this.colonnes }, (_, i) => ({ i, ...l[i % l.length] }));
    },
    traces() {
      return this.fils.map((f) => {
        const x = f.i * 16;
        if (f.plein) return { i: f.i, x, fond: '#FFF1D6', c: f.c, d: `M2 ${32 - f.h / 2}h12v${f.h}h-12z` };
        if (!f.voyelle) return { i: f.i, x, fond: f.n % 2 ? '#2A251E' : '#FFF1D6', c: f.n % 2 ? '#FFF1D6' : '#2A251E', d: ['M0 8h16v5H0zM0 29h16v6H0zM0 51h16v5H0z', 'M5 0h6v64H5z', 'M0 0h8v16H0zM8 16h8v16H8zM0 32h8v16H0zM8 48h8v16H8z', 'M0 4l16 14v7L0 11zM0 32l16 14v7L0 39z'][f.n % 4] };
        const y = 32 - f.ton * 16; return { i: f.i, x, fond: f.c, c: f.c === '#FFC24B' ? '#A74916' : '#FFC24B', d: f.ton ? `M8 ${y - 14}l8 14-8 14-8-14z` : 'M8 6l8 12-8 12-8-12zM8 34l8 12-8 12-8-12z' };
      });
    },
  },
};
</script>
