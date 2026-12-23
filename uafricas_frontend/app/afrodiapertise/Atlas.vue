<template>
<div class="atlas">
  <CarteMonde :base="base" :pays="pays" :lieu="vit" :comptes="comptes" :visages="visages" @pays="surPays" @lieu="surLieu" @visage="aller('expert/' + $event)" @monde="$emit('pays', ''); $emit('vit', '')"></CarteMonde>
  <section class="resultats" aria-label="Résultats">
    <header>
      <div><h2>{{ pays || vit || 'Choisissez un pays' }}</h2><p aria-live="polite">{{ accorder(liste.length, mot) }}<template v-if="FICHES_AFRIPULSE[pays]">, capitale : {{ FICHES_AFRIPULSE[pays].capitale }}</template></p></div>
      <button v-if="pays || vit" type="button" class="fermer" aria-label="Tous les pays" @click="$emit('pays', ''); $emit('vit', '')">×</button>
    </header>
    <a v-if="pays" class="bouton contour" :href="ficheAfripulse(pays)" target="_blank" rel="noopener">Fiche Afripulse<Icone nom="dehors"></Icone></a>
    <button v-else-if="vit" type="button" class="bouton contour" @click="$emit('communaute', vit)">La communauté</button>
    <Feuillets v-if="liste.length" :liste="liste" :hauteur="60" :largeur="200" :colonnes="1" :repli="5" :ecart="5"><template #default="{ vus }"><a v-for="x in vus" :key="x.id" class="mini" :href="lien(adresse(x))" @click.prevent="aller(adresse(x))"><img :src="estExpert ? x.photo : '/afrodiapertise/images/' + x.domaine + '.svg'" alt="" width="48" height="48"><span><b>{{ estExpert ? x.nom : x.titre }}</b><small>{{ estExpert ? x.metier : x.ville + ', ' + x.pays }}</small><small>{{ estExpert ? x.ville : detail(x) }}</small></span></a></template></Feuillets>
    <template v-else><p class="serif">Rien ici pour ces choix</p><slot name="vide"></slot></template>
  </section>
</div>
</template>

<script>
import { CONTRATS, DUREES } from './reference.js';
import { FICHES_AFRIPULSE, ficheAfripulse } from './afripulse.js';
import Icone from './Icone.vue';
import { trouver, accorder } from './composants.js';
import CarteMonde from './CarteMonde.vue';
import Feuillets from './Feuillets.vue';
import { VUE_MONDE, VUE_AFRIQUE } from './carte-monde.js';

export default {
  components: { CarteMonde, Feuillets, Icone },
  inject: ['lien', 'aller'],
  props: { genre: { type: String, required: true }, liste: { type: Array, required: true }, comptes: { type: Object, required: true }, visages: { type: Array, default: () => [] }, pays: { type: String, default: '' }, vit: { type: String, default: '' } },
  emits: ['pays', 'vit', 'communaute'],
  data: () => ({ FICHES_AFRIPULSE, CONTRATS, DUREES }),
  computed: { base() { return this.estExpert ? VUE_MONDE : VUE_AFRIQUE; }, estExpert() { return this.genre === 'experts'; }, mot() { return { experts: 'expert', conges: 'départ', travail: 'offre' }[this.genre]; } },
  methods: {
    accorder, ficheAfripulse,
    adresse(x) { return (this.estExpert ? 'expert/' : 'besoin/') + x.id; },
    detail(b) { return b.debutLe ? trouver(DUREES, b.duree).nom + ', dès le ' + new Date(b.debutLe + 'T12:00').toLocaleDateString('fr-FR', { day: 'numeric', month: 'short' }) : trouver(CONTRATS, b.contrat).nom; },
    surLieu(nom) { if (this.estExpert) this.$emit('vit', nom); else this.$emit('communaute', nom); },
    surPays(nom) { this.$emit('pays', nom === this.pays ? '' : nom); },
  },
};
</script>
