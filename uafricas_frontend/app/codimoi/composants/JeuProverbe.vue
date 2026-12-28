<script>
import { PROVERBES } from '../donnees/interface.js'
import { commun } from '../outils.js'
import Animal from './Animal.vue'

/** « Complétez le proverbe » : le début, trois fins, puis le sens. */
export default {
  components: { Animal },
  mixins: [commun],
  props: { plateau: Boolean },
  data: () => ({ PROVERBES, n: 0, rep: null, bons: 0 }),
  computed: {
    q() { return PROVERBES[this.n] },
    reponses() { return this.q[1].map((x, i) => [x, i]).sort((a, b) => ((a[1] * 2 + this.n + 1) % 3) - ((b[1] * 2 + this.n + 1) % 3)) },
  },
  methods: {
    repondre(i) { this.rep = i; if (!i) this.bons += 1 },
    suivant() { this.n += 1; this.rep = null },
    rejouer() { this.n = this.bons = 0; this.rep = null },
  },
}
</script>

<template>
  <div>
    <p v-if="plateau" class="suivi" :aria-label="q ? 'Question ' + (n + 1) + ' sur ' + PROVERBES.length : 'Partie finie'"><i v-for="(x, i) in PROVERBES" :key="i" :class="{ fait: i < n, ici: i === n }"></i></p>
    <template v-if="q">
      <component :is="plateau ? 'h2' : 'p'" class="amorce">{{ q[0] }}</component>
      <div class="reponses"><button v-for="x in reponses" :key="x[1]" type="button" :disabled="rep !== null" :class="{ juste: rep !== null && !x[1], faux: rep === x[1] && x[1] }" @click="repondre(x[1])">{{ x[0] }}</button></div>
      <div v-if="rep !== null" class="revelation" role="status">
        <Animal :nom="rep ? 'bizarre' : 'fierte'" rond />
        <p><b>{{ rep ? 'Presque !' : 'Bien dit !' }}</b> {{ q[2] }} <small>{{ q[3] }}</small></p>
        <button type="button" class="pilule ocre" @click="suivant">Suivant</button>
      </div>
    </template>
    <template v-else>
      <h2 class="amorce">{{ bons }} sur {{ PROVERBES.length }}</h2>
      <p>{{ bons > 5 ? 'Les anciens seraient fiers.' : 'Les proverbes s’apprennent en les entendant.' }}</p>
      <button type="button" class="pilule ocre" @click="rejouer">Rejouer</button>
    </template>
  </div>
</template>
