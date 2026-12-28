<script>
import Icone from './Icone.vue'
import Illus from './Illus.vue'
import Gestes from './Gestes.vue'
import Langue from './Langue.vue'
import { commun, paysDe } from '../outils.js'
import { MOTIFS } from '../donnees/interface.js'

export default {
  mixins: [commun],
  components: { Icone, Illus, Gestes, Langue },
  props: { liste: Array, preferes: { type: Array, default: () => [] } },
  inject: ['app'],
  data: () => ({ i: 0, pays: '', sens: false, MOTIFS }),
  computed: {
    lots() {
      const m = {}
      this.liste.forEach((p) => {
        for (const x of paysDe(p)) m[x] = (m[x] || 0) + 1
      })
      const pref = (x) => (this.preferes.includes(x) ? 0 : 1)
      return Object.entries(m).sort((a, b) => pref(a[0]) - pref(b[0]) || a[0].localeCompare(b[0], 'fr'))
    },
    choisis() {
      return this.pays ? this.liste.filter((p) => paysDe(p).includes(this.pays)) : this.liste
    },
    p() {
      return this.choisis[this.i % this.choisis.length]
    },
  },
  created() {
    const x = this.lots.find((y) => this.preferes.includes(y[0]))
    if (x) this.aller(x[0])
  },
  methods: {
    suivant(n) {
      this.i = (this.i + n + this.choisis.length) % this.choisis.length
      this.sens = false
    },
    aller(x) {
      this.pays = this.pays === x ? '' : x
      this.i = 0
      this.sens = false
    },
    hasard() {
      let n
      do n = Math.floor(Math.random() * this.choisis.length)
      while (n === this.i && this.choisis.length > 1)
      this.i = n
      this.sens = false
    },
  },
}
</script>

<template>
  <section class="tour" :style="{ '--t': '#3A2417', '--m': MOTIFS.bogolan.image }" aria-labelledby="t-tour">
    <div class="tissu">
      <header>
        <span class="badge-tour">
          <Illus nom="carte"></Illus>
          {{ tr('Tour d’Afrique') }}
        </span>
        <h2 id="t-tour">{{ tr('{n} proverbes, un continent', { n: liste.length }) }}</h2>
        <button type="button" class="de" :aria-label="tr('Au hasard')" :title="tr('Au hasard')" @click="hasard">
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <rect x="3" y="3" width="18" height="18" rx="5" fill="none" stroke="currentColor" stroke-width="2" />
            <circle cx="8.5" cy="8.5" r="1.6" />
            <circle cx="15.5" cy="15.5" r="1.6" />
            <circle cx="12" cy="12" r="1.6" />
            <circle cx="15.5" cy="8.5" r="1.6" />
            <circle cx="8.5" cy="15.5" r="1.6" />
          </svg>
        </button>
      </header>
      <div class="pays" role="group" aria-label="Choisir un pays">
        <button v-for="x in lots" :key="x[0]" type="button" :aria-pressed="pays === x[0]" @click="aller(x[0])">
          {{ nomPays(x[0]) }}
          <i v-if="x[1] > 1">{{ x[1] }}</i>
        </button>
      </div>
      <div class="dicton" :key="p.id">
        <span class="guillemet" aria-hidden="true">“</span>
        <blockquote>{{ contenu(p, 'titre') }}</blockquote>
        <p class="origine">
          <Icone nom="lieu"></Icone>
          {{ lieuDit(p.lieu) }}
        </p>
        <Langue :p="p"></Langue>
        <p v-if="sens" class="sens">
          <b>{{ tr('Le sens') }}</b>
          {{ contenu(p, 'texte') }}
        </p>
        <button v-else type="button" class="voir-sens" @click="sens = true">
          <Illus nom="calebasse"></Illus>
          {{ tr('Quel est le sens ?') }}
        </button>
      </div>
      <footer class="tourner">
        <button type="button" aria-label="Proverbe précédent" @click="suivant(-1)"><Icone nom="retour"></Icone></button>
        <span class="avance"><i :style="{ width: (100 * ((i % choisis.length) + 1)) / choisis.length + '%' }"></i></span>
        <span class="num">{{ tr('{i} sur {n}', { i: (i % choisis.length) + 1, n: choisis.length }) }}</span>
        <button type="button" aria-label="Proverbe suivant" @click="suivant(1)"><Icone nom="suite"></Icone></button>
      </footer>
    </div>
    <Gestes :p="p" @ronde="app.ouvrirRonde" @dire="app.agrandir(p, 0)" @passer="app.passer(p)" @garder="app.garder(p)" />
  </section>
</template>
