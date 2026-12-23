<template>
<div class="fiche-pays">
  <div class="tete-pays"><svg :viewBox="pays.cadre" aria-hidden="true"><defs><linearGradient id="relief-pays" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#FFC75A"></stop><stop offset=".5" stop-color="#EE8A3E"></stop><stop offset="1" stop-color="#B04E1A"></stop></linearGradient></defs><path :d="pays.trace" fill="url(#relief-pays)"></path></svg><div><h2 id="t-fenetre">{{ nom }}</h2><p v-if="capitale">{{ capitale }}</p></div></div>
  <ul>
    <li><button type="button" @click="$emit('partir'); voirBesoins({ pays: nom })"><img src="/afrodiapertise/images/nav-travail.svg" alt="" width="34" height="34"><span>{{ accorder(offres, 'offre d’emploi', 'offres d’emploi') }}</span><Icone nom="suite"></Icone></button></li>
    <li><button type="button" @click="$emit('partir'); voirConges({ pays: nom })"><img src="/afrodiapertise/images/nav-conges.svg" alt="" width="34" height="34"><span>{{ accorder(departs, 'congé sabbatique', 'congés sabbatiques') }}</span><Icone nom="suite"></Icone></button></li>
    <li><button type="button" @click="$emit('partir'); voirExperts({ pays: nom })"><img src="/afrodiapertise/images/nav-experts.svg" alt="" width="34" height="34"><span>{{ accorder(experts, 'expert') }}</span><Icone nom="suite"></Icone></button></li>
  </ul>
  <a class="bouton plein" :href="fiche" target="_blank" rel="noopener">Fiche Afripulse<Icone nom="dehors"></Icone></a>
  <button type="button" class="lien" @click="$emit('partir'); versPont(nom)">Tracer mon pont</button>
</div>
</template>

<script>
import { FICHES_AFRIPULSE, ficheAfripulse } from './afripulse.js';
import Icone from './Icone.vue';
import { accorder, paysAfrique } from './composants.js';

export default {
  components: { Icone },
  inject: ['voirBesoins', 'voirConges', 'voirExperts', 'versPont'],
  props: { nom: { type: String, required: true }, offres: { type: Number, default: 0 }, departs: { type: Number, default: 0 }, experts: { type: Number, default: 0 } },
  emits: ['partir'],
  computed: { pays() { return paysAfrique(this.nom); }, capitale() { return FICHES_AFRIPULSE[this.nom]?.capitale; }, fiche() { return ficheAfripulse(this.nom); }, },
  methods: { accorder },
};
</script>
