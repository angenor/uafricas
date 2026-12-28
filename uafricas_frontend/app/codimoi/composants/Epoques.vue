<script>
import Photo from './Photo.vue'
import { commun } from '../outils.js'

export default {
  mixins: [commun],
  components: { Photo },
  props: { avant: Array, apres: Array, anime: Boolean, alt: String },
  data() {
    return { x: this.anime ? 100 : 50, tire: false }
  },
  mounted() {
    if (!this.anime) return
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
      this.x = 50
      return
    }
    const d = performance.now() + 500,
      pas = (t) => {
        if (this.tire) return
        const k = Math.max(0, Math.min(1, (t - d) / 1700))
        this.x = 100 - 50 * (1 - (1 - k) ** 4)
        if (k < 1) requestAnimationFrame(pas)
      }
    requestAnimationFrame(pas)
  },
  methods: {
    debut(e) {
      if (e.target.closest('button, a, input')) return
      this.tire = true
      e.currentTarget.setPointerCapture(e.pointerId)
      this.suit(e)
    },
    suit(e) {
      if (!this.tire) return
      const b = this.$el.getBoundingClientRect()
      this.x = Math.max(0, Math.min(100, (100 * (e.clientX - b.left)) / b.width))
    },
  },
}
</script>

<template>
  <div class="epoques" :class="{ tire }" :style="{ '--x': x + '%' }" @pointerdown="debut" @pointermove="suit" @pointerup="tire = false" @pointercancel="tire = false">
    <Photo :nom="avant[0]" :alt="alt + ', ' + avant[1]"></Photo>
    <Photo class="dessus" :nom="apres[0]" :alt="alt + ', ' + apres[1]"></Photo>
    <span class="fente" aria-hidden="true">
      <b :style="{ opacity: x > 12 ? 1 : 0 }">{{ avant[1] }}</b>
      <i></i>
      <b :style="{ opacity: x < 84 ? 1 : 0 }">{{ tr(apres[1]) }}</b>
    </span>
    <input v-model.number="x" type="range" min="0" max="100" class="masque" :aria-label="'Remonter le temps, de ' + apres[1] + ' à ' + avant[1]" />
    <slot></slot>
  </div>
</template>
