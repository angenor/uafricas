<script>
import Icone from './Icone.vue'

/** Une fenêtre au-dessus de la page : Échap, retour du clavier, page figée derrière. */
export default {
  components: { Icone },
  props: { titre: String, classe: String, nue: Boolean },
  inject: ['app'],
  mounted() {
    this.avant = document.activeElement
    this.debord = document.documentElement.style.overflow
    document.documentElement.style.overflow = 'hidden'
    document.addEventListener('keydown', this.touche)
    this.$nextTick(() => (this.$el.querySelector('textarea, input[type=text], [data-premier]') || this.$el.querySelector('.rond-haut'))?.focus({ preventScroll: true }))
  },
  unmounted() {
    document.documentElement.style.overflow = this.debord
    document.removeEventListener('keydown', this.touche)
    if (this.avant?.isConnected) this.avant.focus({ preventScroll: true })
  },
  methods: {
    touche(e) {
      // La Ronde s'ouvre par-dessus une fenêtre : Échap la ferme d'abord.
      if (e.key === 'Escape') { if (this.app.ronde) this.app.ronde = null; else this.app.fermer(); return }
      if (e.key !== 'Tab') return
      const l = [...this.$el.querySelectorAll('a[href], button:not(:disabled), input:not(:disabled), select, textarea, summary, audio')].filter((x) => x.offsetParent)
      if (!l.length) return
      if (e.shiftKey && document.activeElement === l[0]) { e.preventDefault(); l.at(-1).focus() }
      else if (!e.shiftKey && document.activeElement === l.at(-1)) { e.preventDefault(); l[0].focus() }
    },
  },
}
</script>

<template>
  <div class="voile" :class="'v-' + classe" @click.self="app.fermer()">
    <div role="dialog" aria-modal="true" :aria-label="titre" :class="nue ? classe : ['fenetre', classe]">
      <header v-if="!nue"><h2>{{ titre }}</h2><button type="button" class="rond-haut" aria-label="Fermer" @click="app.fermer()"><Icone nom="croix" /></button></header>
      <slot />
    </div>
  </div>
</template>
