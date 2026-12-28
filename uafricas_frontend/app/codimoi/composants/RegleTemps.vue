<script>
import { commun } from '../outils.js'
import { position, anneeA, direAn, GRADUATIONS } from '../temps.js'

export default {
  mixins: [commun],
  props: { modelValue: Number, reperes: { type: Array, default: () => [] }, fige: Boolean },
  emits: ['update:modelValue', 'touche'],
  data: () => ({ GRADUATIONS }),
  computed: {
    x() {
      return position(this.modelValue)
    },
  },
  methods: {
    position,
    direAn,
    bouger(e) {
      this.$emit('update:modelValue', anneeA(+e.target.value))
      this.$emit('touche')
    },
    pas(n) {
      this.$emit('update:modelValue', Math.max(-3100, Math.min(2026, this.modelValue + n)))
      this.$emit('touche')
    },
  },
}
</script>

<template>
  <div class="regle-temps" :class="{ fige }" :style="{ '--x': x + '%' }">
    <span class="rail"><i v-for="m in reperes" :key="m.nom" :style="{ left: position(m.an) + '%' }"></i></span>
    <input
      type="range"
      min="0"
      max="100"
      step="0.050"
      :value="x"
      :disabled="fige"
      aria-label="Choisir une année"
      :aria-valuetext="direAn(modelValue)"
      @input="bouger"
      @keydown.left.prevent="pas(-10)"
      @keydown.right.prevent="pas(10)" />
    <span class="graduations" aria-hidden="true">
      <b v-for="(g, i) in GRADUATIONS" :key="g" :class="{ rare: [1, 2, 4, 6, 9].includes(i) }" :style="{ left: position(g) + '%' }">{{ direAn(g) }}</b>
    </span>
  </div>
</template>
