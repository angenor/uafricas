<script>
import Animal from './Animal.vue'
import { commun } from '../outils.js'
import { REACTIONS } from '../donnees/rubriques.js'

export default {
  mixins: [commun],
  components: { Animal },
  props: { x: Number, y: Number, sobre: Boolean, miennes: Array },
  emits: ['choisir', 'fermer'],
  data: () => ({ vise: null }),
  computed: {
    haut() {
      return REACTIONS.filter((r) => (this.sobre ? ['recueil', 'triste'].includes(r.id) : r.famille === 'emotion'))
    },
    bas() {
      return REACTIONS.filter((r) => r.famille === 'memoire')
    },
    tous() {
      const n = this.haut.length + this.bas.length,
        pas = 360 / n,
        d = -90 - (pas * (this.haut.length - 1)) / 2
      return [...this.haut, ...this.bas].map((r, i) => ({ ...r, a: ((d + i * pas) * Math.PI) / 180 }))
    },
    rayon() {
      return innerWidth < 560 ? 124 : 142
    },
    ici() {
      const m = this.rayon + 46
      return { x: Math.max(m, Math.min(innerWidth - m, this.x)), y: Math.max(m + 4, Math.min(innerHeight - m - 22, this.y)) }
    },
    mot() {
      return this.vise || (this.sobre ? { nom: 'Avec respect' } : { nom: 'Et vous ?' })
    },
  },
  mounted() {
    this.avant = document.activeElement
    this.$nextTick(() => this.$el.querySelector('button')?.focus({ preventScroll: true }))
  },
  unmounted() {
    this.avant?.focus?.({ preventScroll: true })
  },
  methods: {
    aller(e, n) {
      const b = [...this.$el.querySelectorAll('button')]
      b[(b.indexOf(document.activeElement) + n + b.length) % b.length].focus()
    },
  },
}
</script>

<template>
  <div
    class="voile-ronde"
    @pointerdown.self="$emit('fermer')"
    @keydown.esc.stop="$emit('fermer')"
    @keydown.right.prevent="aller($event, 1)"
    @keydown.left.prevent="aller($event, -1)">
    <div class="ronde" role="group" aria-label="Choisir une réaction" :style="{ left: ici.x + 'px', top: ici.y + 'px', '--rayon': rayon + 'px' }">
      <span class="centre-ronde" :class="{ plein: vise }">
        <b>{{ tr(mot.nom) }}</b>
      </span>
      <button
        v-for="(r, i) in tous"
        :key="r.id"
        type="button"
        :class="{ apporte: r.famille === 'memoire' }"
        :style="{ '--x': Math.cos(r.a) * rayon + 'px', '--y': Math.sin(r.a) * rayon + 'px', '--i': i }"
        :aria-pressed="miennes.includes(r.id)"
        @pointerenter="vise = r"
        @pointerleave="vise = null"
        @focus="vise = r"
        @click="$emit('choisir', r.id, $event)">
        <Animal :nom="r.id" rond></Animal>
        <span>{{ tr(r.nom) }}</span>
      </button>
    </div>
  </div>
</template>
