<template>
<a v-if="l" class="lien-langue" :href="'#/langue/' + l.code" :title="'Ouvrir la page de la langue ' + l.nom" @click.stop>{{ dit || nom || l.nom }}<Trait nom="suite"></Trait></a><span v-else>{{ nom }}</span>
</template>

<script>
import Trait from './Trait.vue';
import { PAR_CODE } from './commun.js';

export default {
  components: { Trait }, props: { code: String, nom: String, dit: String },
  computed: { l() { return PAR_CODE.get(this.code) || null; } },
};
</script>
