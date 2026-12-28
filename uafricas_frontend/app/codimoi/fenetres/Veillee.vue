<script>
import { REACTIONS } from '../donnees/rubriques.js'
import { commun } from '../outils.js'
import Animal from '../composants/Animal.vue'
import Etoffe from '../composants/Etoffe.vue'
import Fenetre from '../composants/Fenetre.vue'
import Icone from '../composants/Icone.vue'
import Portrait from '../composants/Portrait.vue'

/** Les veillées du jour, l'une après l'autre. Toucher l'image met en pause. */
export default {
  components: { Animal, Etoffe, Fenetre, Icone, Portrait },
  mixins: [commun],
  inject: ['app'],
  data: () => ({ REACTIONS, i: 0, pause: false }),
  computed: {
    v() { return this.app.accueil.veillees[this.app.veillee] },
    p() { return this.v.souvenirs[Math.min(this.i, this.v.souvenirs.length - 1)] },
    gestes() { return this.p.sobre ? ['recueil', 'reconnais'] : ['jaime', 'fierte', 'rire', 'bizarre', 'reconnais'] },
  },
  mounted() { document.addEventListener('keydown', this.touche); this.pause = matchMedia('(prefers-reduced-motion: reduce)').matches },
  unmounted() { document.removeEventListener('keydown', this.touche) },
  methods: {
    touche(e) { if (e.key === 'ArrowRight') this.suite(1); if (e.key === 'ArrowLeft') this.suite(-1) },
    suite(n) {
      const i = this.i + n
      if (i >= 0 && i < this.v.souvenirs.length) { this.i = i; return }
      if (n > 0 && !this.app.veilleesVues.includes(this.v.id)) this.app.veilleesVues.push(this.v.id)
      const autre = this.app.veillee + n
      if (autre < 0) return
      if (autre >= this.app.accueil.veillees.length) return this.app.fermer()
      this.app.veillee = autre
      this.i = 0
    },
  },
}
</script>

<template>
  <Fenetre :titre="'La veillée de ' + membre(v.qui).nom" classe="ecran-veillee" nue>
    <Etoffe :key="p.id" :p="p" class="veillee-fond" />
    <div class="jauges"><i v-for="(x, k) in v.souvenirs" :key="v.id + k" :class="{ pleine: k < i, court: k === i, pause }" @animationend="suite(1)"></i></div>
    <header><Portrait :qui="v.qui" /><b>{{ membre(v.qui).nom }}</b><button type="button" class="rond-haut" :aria-label="pause ? 'Reprendre' : 'Mettre en pause'" @click="pause = !pause"><Icone :nom="pause ? 'jouer' : 'pause'" /></button><button type="button" class="rond-haut" aria-label="Fermer" @click="app.fermer()"><Icone nom="croix" /></button></header>
    <button type="button" class="zone" aria-label="Précédent" @click="suite(-1)"></button><button type="button" class="zone droite" aria-label="Suivant" @click="suite(1)"></button>
    <footer>
      <p v-if="p.photos.length">{{ contenu(p, 'titre') }}</p>
      <audio v-if="p.voix" :src="p.voix" controls preload="none" @play="pause = true"></audio>
      <div><button v-for="r in gestes" :key="r" type="button" :aria-label="reaction(r).nom" :aria-pressed="p.miennes.includes(r)" @click="app.reagir(p, r, $event)"><Animal :nom="r" rond /></button><button type="button" class="pilule" @click="app.agrandir(p, 0)">Lire et répondre</button></div>
    </footer>
  </Fenetre>
</template>
