<template>
<article class="ligne-salle" :class="{ direct: s.dans <= 0 }"><p class="quand"><i v-if="s.dans <= 0" class="vif"></i>{{ direQuand(s.dans) }}</p><Icone :nom="t.icone"></Icone><div class="quoi"><h3>{{ s.titre }} <span v-if="exemple" class="exemple">Exemple</span></h3><p><a :href="'#/langue/' + s.code">{{ l.nom }}</a>, {{ t.nom.toLowerCase() }}<b v-if="s.pour" class="pour-lecon" :class="'p-' + s.pour">{{ s.pour === 'enfants' ? 'Enfants' : s.pour === 'adultes' ? 'Adultes' : 'Tous âges' }}</b> de {{ t.duree }} min. {{ s.niveau }}.<span v-if="s.prive" class="prive"><Trait nom="cadenas"></Trait>Avec code</span></p></div><p class="guide"><Portrait :qui="s.guide"></Portrait><span>{{ MEMBRES[s.guide].nom }}<small>{{ MEMBRES[s.guide].ville }}</small></span></p><p class="places"><b>{{ s.places - s.pris - (mienne ? 1 : 0) }}</b> {{ $al('places libres') }}</p><button v-if="s.dans <= 0 || s.guide === 'moi'" type="button" class="bouton plein" @click="$emit('entrer', s)">{{ $al('Entrer') }}</button><button v-else type="button" class="bouton" :class="{ pris: mienne }" :aria-pressed="mienne" @click="reserver">{{ $al(mienne ? 'Réservée' : 'Réserver') }}</button></article>
</template>

<script>
import { ETAT, SERVICES } from './services.js';
import Etoffe from './Etoffe.vue';
import { PHRASES, TYPES, MEMBRES } from './contenus.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Portrait from './Portrait.vue';
import { PAR_CODE } from './commun.js';
import { direQuand } from './ecrans.js';

export default {
  components: { Icone, Trait, Portrait, Etoffe }, props: { s: Object }, emits: ['entrer', 'annonce'],
  data: () => ({ TYPES, MEMBRES, PHRASES }), computed: { l() { return PAR_CODE.get(this.s.code); }, t() { return TYPES[this.s.type]; }, mienne() { return ETAT.reservees.includes(this.s.id); }, exemple() { return SERVICES.mode !== 'api' && !ETAT.creees.includes(this.s); } },
  methods: { direQuand, reserver() { const i = ETAT.reservees.indexOf(this.s.id); if (i < 0) ETAT.reservees.push(this.s.id); else ETAT.reservees.splice(i, 1); this.$emit('annonce', i < 0 ? 'Place réservée. Un rappel partira une heure avant.' : 'Réservation annulée.'); } },
};
</script>
