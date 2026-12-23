<template>
<article class="expert" :style="{ '--profil': profil.couleur || '#A74916' }">
  <div class="portrait"><img :src="expert.photo" alt="" width="132" height="132"><span>{{ profil.nom || 'Votre profil' }}</span></div>
  <div class="corps">
    <h3><a v-if="!apercu" :href="lien('expert/' + expert.id)" @click.prevent="aller('expert/' + expert.id)">{{ expert.nom }}</a><template v-else>{{ expert.nom }}</template></h3>
    <p>{{ expert.metier || 'Votre métier' }}</p>
    <p class="chemin"><span>{{ expert.ville || 'Votre ville' }}</span><svg viewBox="0 0 60 20" aria-hidden="true"><path d="M4 16Q30-6 56 16"></path><circle cx="4" cy="16" r="3"></circle><circle cx="56" cy="16" r="3"></circle></svg><span>{{ vers }}<small v-if="expert.pays.length > 1"> +{{ expert.pays.length - 1 }}</small></span></p>
    <ul><li v-if="domaine.id"><img :src="'/afrodiapertise/images/' + domaine.id + '.svg'" alt="" width="24" height="24">{{ domaine.nom }}</li><li v-for="t in offres.slice(0, 1)" :key="t.id">{{ t.nom }}</li></ul>
  </div>
</article>
</template>

<script>
import { TEMPS, LIENS_AFRIQUE } from './reference.js';
import Icone from './Icone.vue';
import { trouver, domaineDe } from './composants.js';

export default {
  components: { Icone },
  inject: ['lien', 'aller'],
  props: { expert: { type: Object, required: true }, apercu: Boolean },
  computed: {
    profil() { return trouver(LIENS_AFRIQUE, this.expert.lien); },
    domaine() { return domaineDe(this.expert); },
    vers() { return this.expert.pays[0] || 'Afrique'; },
    offres() { return TEMPS.filter((t) => this.expert.temps.includes(t.id)); },
  },
};
</script>
