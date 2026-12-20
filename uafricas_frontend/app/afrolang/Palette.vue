<template>
<div class="voile haut-voile" @click.self="$emit('fermer')" @keydown.esc="$emit('fermer')"><div class="palette" role="dialog" aria-modal="true" aria-label="Chercher dans AfricanS"><div><Trait nom="chercher"></Trait><input v-model="q" type="search" placeholder="Une langue, une application, un jeu" aria-label="Chercher dans AfricanS" @keydown.down.prevent="n = Math.min(res.length - 1, n + 1)" @keydown.up.prevent="n = Math.max(0, n - 1)" @keydown.enter.prevent="ouvrir(res[n])"></div><ul><li v-for="(r, i) in res" :key="r[2] + r[0]"><button type="button" :class="{ ici: i === n }" @click="ouvrir(r)"><b>{{ r[0] }}</b><small>{{ r[1] }}</small></button></li></ul><p v-if="!res.length" class="rien">Rien à ce nom. Essayez un autre mot.</p></div></div>
</template>

<script>
import { simplifier } from './etoffe.js';
import Trait from './Trait.vue';
import { nomsPays, trouver } from './commun.js';
import { JEUX } from './jeux.js';
import { SITE, CONCESSIONS } from './village.js';
import { MENU } from './menu.js';

export default {
  components: { Trait }, emits: ['fermer'], data: () => ({ q: '', n: 0 }),
  computed: { res() { const c = simplifier(this.q.trim()), e = [...MENU.map((m) => [m.nom, 'AfroLang', '#/' + m.id]), ['Dictionnaire', 'AfroLang', '#/dictionnaire'], ['Mon collier', 'AfroLang', '#/collier'], ['Le village', 'AfricanS', '#/village'], ...Object.entries(JEUX).map(([k, j]) => [j.nom, 'Jeu', '#/jouer/' + k]), ...CONCESSIONS.flatMap((x) => x.m.map((m) => [m[0], m[1], m[2][0] === '#' ? m[2] : SITE + m[2]]))]; return [...e.filter((x) => !c || simplifier(x[0] + ' ' + x[1]).includes(c)).slice(0, c ? 6 : 8), ...(c.length > 1 ? trouver(this.q, 6).map((l) => [l.nom, nomsPays(l.pays, 3), '#/langue/' + l.code]) : [])]; } },
  watch: { q() { this.n = 0; } }, mounted() { this.$el.querySelector('input').focus(); },
  methods: { ouvrir(r) { if (!r) return; if (r[2][0] === '#') location.hash = r[2]; else window.open(r[2], '_blank', 'noopener'); this.$emit('fermer'); } },
};
</script>
