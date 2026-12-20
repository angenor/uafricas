<template>
<span class="photo" :class="{ dessinee: !adresse }">
  <img v-if="adresse" :src="adresse" alt="" loading="lazy" :style="de.vise ? { objectPosition: de.vise } : null">
  <template v-else><svg v-if="forme" aria-hidden="true" :viewBox="forme.cadre.join(' ')"><path :d="forme.trace"></path></svg><Illus v-if="dessin" :nom="dessin"></Illus></template>
  <small v-if="credit && adresse && de.credit">Photo : {{ de.credit }}</small>
</span>
</template>

<script>
import { FORMES } from './carte.js';
import Illus from './Illus.vue';
import { adressePhoto } from './composants.js';

export default {
  props: { de: { type: Object, required: true }, pays: { type: String, default: '' }, petite: Boolean, credit: Boolean, dessin: { type: String, default: '' } },
  components: { Illus },
  computed: {
    adresse() { return adressePhoto(this.de.photo, this.petite); },
    forme() { return FORMES[this.pays]; },
  },
};
</script>
