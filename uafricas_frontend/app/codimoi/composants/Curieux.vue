<script>
import Animal from './Animal.vue'
import { publiques, commun } from '../outils.js'

export default {
  mixins: [commun],
  components: { Animal },
  props: { r: Object, miennes: { type: Array, default: () => [] } },
  emits: ['voir'],
  computed: {
    vus() {
      const l = publiques(this.r).slice(0, 4),
        t = l.reduce((s, x) => s + x.n, 0)
      return l.map((x) => ({ ...x, h: Math.round(38 + 40 * Math.sqrt(x.n / t)) }))
    },
    total() {
      return publiques(this.r).reduce((s, x) => s + x.n, 0)
    },
  },
}
</script>

<template>
  <button v-if="total" type="button" class="curieux" :aria-label="'Réactions : ' + vus.map((v) => v.n + ' ' + v.nom).join(', ')" @click="$emit('voir')">
    <span v-for="(v, i) in vus" :key="v.id" :class="{ mien: miennes.includes(v.id) }" :style="{ width: v.h + 'px', height: v.h + 'px', '--i': i }">
      <Animal :nom="v.id"></Animal>
    </span>
  </button>
</template>
