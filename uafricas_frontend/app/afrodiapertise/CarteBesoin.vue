<template>
<article class="billet" :class="'t-' + (besoin.temps || 'heure')">
  <div class="talon"><img v-if="domaine.id" :src="'/afrodiapertise/images/' + domaine.id + '.svg'" :alt="domaine.nom" width="66" height="66"><b>{{ duree }}</b></div>
  <div class="corps">
    <svg v-if="contour" class="contour" aria-hidden="true" :viewBox="contour.cadre"><path :d="contour.trace"></path></svg>
    <p class="ou"><Icone nom="lieu"></Icone>{{ besoin.ville || 'La ville' }}, {{ besoin.pays || 'le pays' }}<em v-if="besoin.urgent">Urgent</em></p>
    <h3><a v-if="!apercu" :href="lien('besoin/' + besoin.id)" @click.prevent="aller('besoin/' + besoin.id)">{{ besoin.titre }}</a><template v-else>{{ besoin.titre || 'Le titre de votre annonce' }}</template></h3>
    <p class="discret">{{ besoin.structure || 'Votre structure' }}</p>
    <ul><li v-if="depart">Départ le {{ depart }}</li><li v-else-if="lieu.id">{{ lieu.nom }}</li><li v-if="limite">Avant le {{ limite }}</li></ul>
  </div>
</article>
</template>

<script>
import { TEMPS, CADRES, CONTRATS, LIEUX, DUREES } from './reference.js';
import Icone from './Icone.vue';
import { trouver, domaineDe, paysAfrique } from './composants.js';

export default {
  components: { Icone },
  inject: ['lien', 'aller'],
  props: { besoin: { type: Object, required: true }, apercu: Boolean },
  computed: {
    temps() { return trouver(TEMPS, this.besoin.temps); },
    domaine() { return domaineDe(this.besoin); },
    lieu() { return trouver(LIEUX, this.besoin.lieu); },
    cadre() { return trouver(CADRES, this.besoin.cadre); },
    duree() { return trouver(DUREES, this.besoin.duree).nom || trouver(CONTRATS, this.besoin.contrat).nom || 'Le contrat'; },
    limite() { return this.besoin.limite ? new Date(this.besoin.limite + 'T12:00').toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ') : ''; },
    depart() { return this.besoin.debutLe ? new Date(this.besoin.debutLe + 'T12:00').toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }).replace(/^1 /, '1er ') : ''; },
    contour() { return paysAfrique(this.besoin.pays); },
  },
};
</script>
