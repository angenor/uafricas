<script>
import { commun } from '../outils.js'
import Animal from '../composants/Animal.vue'
import Fenetre from '../composants/Fenetre.vue'
import Icone from '../composants/Icone.vue'
import Photo from '../composants/Photo.vue'
import Souvenir from '../composants/Souvenir.vue'

/** Un souvenir en grand, avec toutes ses paroles et ceux qui ont réagi. */
export default {
  components: { Animal, Fenetre, Icone, Photo, Souvenir },
  mixins: [commun],
  inject: ['app'],
  computed: {
    p() { return this.app.vu },
    n() { return this.p.photos.length },
    vues() { return this.publiques(this.p.r) },
  },
  created() { if (!this.p.complet) this.app.relire(this.p.id) },
  mounted() { document.addEventListener('keydown', this.touche) },
  unmounted() { document.removeEventListener('keydown', this.touche) },
  methods: {
    tourner(k) { this.app.image = (this.app.image + k + this.n) % this.n },
    touche(e) {
      if (this.n < 2 || /INPUT|TEXTAREA|SELECT/.test(e.target.tagName)) return
      if (e.key === 'ArrowRight') this.tourner(1)
      if (e.key === 'ArrowLeft') this.tourner(-1)
    },
  },
}
</script>

<template>
  <Fenetre :titre="p.titre" classe="theatre" nue>
    <button type="button" class="rond-haut fermer" aria-label="Fermer" @click="app.fermer()"><Icone nom="croix" /></button>
    <div v-if="n" class="scene">
      <Photo :key="app.image" :nom="p.photos[app.image]" :alt="p.photos[app.image]?.legende || p.titre" credit />
      <template v-if="n > 1"><button type="button" class="avant" aria-label="Photo précédente" @click="tourner(-1)"><Icone nom="retour" /></button><button type="button" class="apres" aria-label="Photo suivante" @click="tourner(1)"><Icone nom="suite" /></button></template>
    </div>
    <div class="lecture">
      <Souvenir :p="p" large :class="{ 'sans-image': n && p.type === 'photos' }" />
      <section v-if="vues.length" class="detail-pagne"><h3>Réactions</h3><p v-for="x in vues" :key="x.id"><Animal :nom="x.id" rond /><span>{{ x.nom }}</span><i><u :style="{ width: (100 * x.n) / vues[0].n + '%', background: x.couleur }"></u></i><b>{{ x.n }}</b></p></section>
    </div>
  </Fenetre>
</template>
