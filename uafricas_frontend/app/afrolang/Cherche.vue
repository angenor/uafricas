<template>
<div class="cherche" :class="{ grand }" @focusout="quitter"><Trait nom="chercher"></Trait><input v-model="q" type="search" :placeholder="$al(indice)" aria-label="Chercher une langue" role="combobox" aria-autocomplete="list" :aria-expanded="ouvert && !!trouves.length" aria-controls="trouves" @focus="ouvert = true" @input="ouvert = true" @keydown.down.prevent="n = Math.min(trouves.length - 1, n + 1)" @keydown.up.prevent="n = Math.max(0, n - 1)" @keydown.enter.prevent="prendre(trouves[n])" @keydown.esc="ouvert = false"><ul v-if="ouvert && q.trim().length > 1" id="trouves" role="listbox"><li v-for="(l, i) in trouves" :key="l.code" role="option" :aria-selected="i === n"><button type="button" :class="{ ici: i === n }" @click="prendre(l)"><b>{{ l.nom }}</b><small>{{ nomsPays(l.pays, 3) }}</small></button></li><li v-if="!trouves.length" class="rien">Aucune langue trouvée. Essayez un autre nom ou un pays.</li></ul></div>
</template>

<script>
import Trait from './Trait.vue';
import { nomsPays, trouver } from './commun.js';

export default {
  components: { Trait }, props: { valeur: String, grand: Boolean, indice: { type: String, default: 'Une langue, un peuple, un pays' } }, emits: ['choisir', 'saisir'],
  data: () => ({ q: '', ouvert: false, n: 0 }), computed: { trouves() { return this.q.trim().length > 1 ? trouver(this.q) : []; } },
  watch: { valeur: { immediate: true, handler(v) { this.q = v || ''; } }, q(v) { this.n = 0; this.$emit('saisir', v); } },
  methods: { nomsPays, prendre(l) { if (!l) return; this.ouvert = false; this.q = this.grand ? '' : l.nom; this.$emit('choisir', l); }, quitter(e) { if (!this.$el.contains(e.relatedTarget)) this.ouvert = false; } },
};
</script>
