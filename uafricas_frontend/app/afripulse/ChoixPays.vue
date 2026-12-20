<template>
<div class="choix-pays">
  <Drapeau v-if="valeur && !ouvert" :code="valeur"></Drapeau><Icone v-else nom="chercher"></Icone>
  <input ref="champ" v-model="mot" type="text" role="combobox" autocomplete="off" :aria-label="nom" :aria-expanded="ouvert" :placeholder="valeur && !ouvert ? nomPays(valeur) : invite" :class="{ plein: valeur }" @focus="ouvert = true" @blur="quitter" @keydown.down.prevent="bouger(1)" @keydown.up.prevent="bouger(-1)" @keydown.enter.prevent="choisir(plats[rang])" @keydown.esc="$refs.champ.blur()">
  <div v-if="ouvert" ref="liste" class="liste-choix" role="listbox">
    <template v-for="g in vus" :key="g.nom"><p v-if="g.nom">{{ g.nom }}</p><button v-for="c in g.codes" :key="c" type="button" role="option" :aria-selected="c === valeur" :class="{ vise: plats[rang] === c }" tabindex="-1" @mousedown.prevent="choisir(c)"><Drapeau :code="c"></Drapeau>{{ nomPays(c) }}</button></template>
    <p v-if="!plats.length">Aucun pays trouvé.</p>
  </div>
</div>
</template>

<script>
import Icone from './Icone.vue';
import Drapeau from './Drapeau.vue';
import { simplifier, nomPays } from './composants.js';

export default {
  components: { Icone, Drapeau },
  props: { groupes: { type: Array, required: true }, valeur: { type: String, default: '' }, invite: { type: String, default: 'Tapez un pays…' }, nom: { type: String, default: 'Pays' } },
  emits: ['choisir'],
  data() { return { mot: '', ouvert: false, rang: 0 }; },
  computed: {
    vus() { const q = simplifier(this.mot); return this.groupes.map((g) => ({ nom: g.nom, codes: g.codes.filter((c) => !q || simplifier(nomPays(c)).split(' ').some((m) => m.startsWith(q)) || simplifier(nomPays(c)).startsWith(q)) })).filter((g) => g.codes.length); },
    plats() { return this.vus.flatMap((g) => g.codes); },
  },
  methods: {
    nomPays,
    choisir(c) { if (!c) return; this.$emit('choisir', c); this.mot = ''; this.ouvert = false; this.$refs.champ.blur(); },
    bouger(n) { this.ouvert = true; this.rang = Math.max(0, Math.min(this.plats.length - 1, this.rang + n)); this.$nextTick(() => this.$refs.liste?.querySelector('.vise')?.scrollIntoView({ block: 'nearest' })); },
    quitter() { setTimeout(() => { this.ouvert = false; this.mot = ''; }, 160); },
  },
  watch: { mot() { this.rang = 0; } },
};
</script>
