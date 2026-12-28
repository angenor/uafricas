<script>
import Icone from './Icone.vue'
import Illus from './Illus.vue'
import Animal from './Animal.vue'
import { reaction, publiques, commun } from '../outils.js'

export default {
  mixins: [commun],
  components: { Icone, Illus, Animal },
  props: { p: Object },
  emits: ['ronde', 'dire', 'passer', 'garder'],
  computed: {
    partages() {
      return this.p.r.partage || 0
    },
    emotion() {
      return this.p.miennes.find((x) => reaction(x).famille !== 'memoire')
    },
    total() {
      return publiques(this.p.r).reduce((s, x) => s + x.n, 0)
    },
    trois() {
      return publiques(this.p.r)
        .sort((a, b) => b.n - a.n)
        .slice(0, 3)
    },
  },
  methods: {
    ouvrir(e) {
      const b = e.currentTarget.getBoundingClientRect()
      this.$emit('ronde', this.p, b.left + b.width / 2, b.top + b.height / 2)
    },
  },
}
</script>

<template>
  <div class="gestes-fil">
    <div v-if="total || p.nbMots || partages" class="compte">
      <span v-if="total" class="pile"><Animal v-for="x in trois" :key="x.id" :nom="x.id" rond></Animal></span>
      <b v-if="total">{{ total }}</b>
      <span class="a-droite">
        <button v-if="p.nbMots" type="button" @click="$emit('dire', p)">{{ accorder(p.nbMots, 'parole') }}</button>
        <span v-if="partages">{{ accorder(partages, 'partage') }}</span>
      </span>
    </div>
    <div class="gestes">
      <button type="button" class="reagir" :class="{ fait: emotion }" aria-haspopup="true" @click="ouvrir">
        <Animal :nom="emotion || (p.sobre ? 'recueil' : 'jaime')"></Animal>
        <span>{{ tr(emotion ? reaction(emotion).nom : 'Réagir') }}</span>
      </button>
      <button type="button" :aria-label="'Dire un mot, ' + accorder(p.nbMots, 'parole')" @click="$emit('dire', p)">
        <svg class="ic-geste" viewBox="0 0 32 32" aria-hidden="true">
          <path
            d="M6 6.5h20a3.5 3.5 0 0 1 3.5 3.5v10a3.5 3.5 0 0 1-3.5 3.5H14l-6.2 4.6c-.7.5-1.6 0-1.6-.8v-3.8H6A3.5 3.5 0 0 1 2.5 20V10A3.5 3.5 0 0 1 6 6.5z"
            fill="#E0761F" />
          <path d="M6 6.5h20a3.5 3.5 0 0 1 3.5 3.5v3C22 11 12 11 2.5 13v-3A3.5 3.5 0 0 1 6 6.5z" fill="#FFC24B" opacity=".55" />
          <circle cx="10" cy="15" r="2" fill="#FFFDF8" />
          <circle cx="16" cy="15" r="2" fill="#FFFDF8" />
          <circle cx="22" cy="15" r="2" fill="#FFFDF8" />
        </svg>
        <span>{{ tr('Dire un mot') }}</span>
      </button>
      <button type="button" :aria-label="'Partager, ' + accorder(partages, 'partage')" @click="$emit('passer', p)">
        <svg class="ic-geste" viewBox="0 0 32 32" aria-hidden="true">
          <path d="M29 3.5 2.8 14.2c-.9.4-.9 1.7 0 2l7.2 3 2.6 8.3c.3.9 1.4 1.1 2 .4l4-4.4 6.9 5c.7.5 1.7.1 1.9-.8L30.4 4.8c.2-.9-.6-1.6-1.4-1.3z" fill="#187A18" />
          <path d="M10 19.2 27.6 6.4 14.7 21.6l-2.1 5.9z" fill="#A74916" />
          <path d="M10 19.2 27.6 6.4 14.7 21.6z" fill="#FFC24B" />
        </svg>
        <span>{{ tr('Partager') }}</span>
      </button>
      <button
        type="button"
        class="garder"
        :aria-label="p.garde ? 'Gardé dans ma calebasse' : 'Garder dans ma calebasse'"
        :aria-pressed="!!p.garde"
        @click="$emit('garder', p)">
        <Illus nom="calebasse"></Illus>
        <span>{{ tr(p.garde ? 'Gardé' : 'Garder') }}</span>
      </button>
    </div>
  </div>
</template>
