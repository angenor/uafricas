<template>
<div class="voile-ronde" @click.self="$emit('fermer')"><div class="ronde-avis" role="dialog" aria-label="Choisis ta réaction"><p class="coeur-ronde" :style="vise ? { background: vise.c, color: ['cheznous', 'jaime'].includes(vise.id) ? '#3A1A05' : '#FFF' } : null">{{ vise ? vise.nom : titre }}</p><span class="moitie-h">Ce que je ressens</span><span class="moitie-b">Ce que j’apporte</span><button v-for="a in tous" :key="a.id" type="button" :class="['geste-ronde', a.f, { choisi: miennes.includes(a.id) }]" :style="{ '--x': a.x, '--y': a.y, '--c': a.c }" :aria-pressed="miennes.includes(a.id)" @mouseenter="vise = a" @focus="vise = a" @mouseleave="vise = null" @click="$emit('choisir', a.id)"><Animal :id="a.id" rond></Animal><b>{{ a.nom }}</b></button></div></div>
</template>

<script>
import Animal from './Animal.vue';
import { AVIS, poserDessins } from './ronde.js';

export default {
  components: { Animal }, props: { miennes: { type: Array, default: () => [] }, titre: { type: String, default: 'Ton avis' } }, emits: ['choisir', 'fermer'],
  data: () => ({ vise: null }),
  computed: { tous() { const h = AVIS.filter((a) => a.f === 'emotion'), b = AVIS.filter((a) => a.f === 'memoire'), pas = 360 / (h.length + b.length), d = -90 - pas * (h.length - 1) / 2; return [...h, ...b].map((a, i) => ({ ...a, x: Math.cos((d + i * pas) * Math.PI / 180), y: Math.sin((d + i * pas) * Math.PI / 180) })); } },
  mounted() { poserDessins(); this.$nextTick(() => this.$el.querySelector('.ronde-avis button')?.focus({ preventScroll: true })); this.esc = (e) => { if (e.key === 'Escape') { e.stopPropagation(); this.$emit('fermer'); } }; window.addEventListener('keydown', this.esc, true); },
  unmounted() { window.removeEventListener('keydown', this.esc, true); },
};
</script>
