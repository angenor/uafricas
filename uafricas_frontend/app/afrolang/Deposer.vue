<template>
<div class="deposer largeur"><header class="titre-page"><h1 tabindex="-1">{{ $al('Partager une ressource') }}</h1></header><label>{{ $al('Dans quelle langue ?') }}</label><Cherche :valeur="l ? l.nom : ''" @choisir="aller('deposer/' + $event.code)"></Cherche><Depots v-if="l" :code="l.code" ouvert @annonce="$emit('annonce', $event)"></Depots><p v-else class="discret">{{ $al('Documents, lexiques, alphabets, vidéos, sons et liens enrichissent la salle publique de la langue.') }}</p></div>
</template>

<script>
import Cherche from './Cherche.vue';
import { PAR_CODE, aller } from './commun.js';
import Depots from './Depots.vue';

export default {
  components: { Cherche, Depots }, props: { code: String }, emits: ['annonce'], computed: { l() { return PAR_CODE.get(this.code); } }, methods: { aller },
};
</script>
