<script>
import { MOTIFS } from '../donnees/interface.js'
import { commun } from '../outils.js'
import Illus from './Illus.vue'
import Photo from './Photo.vue'

/** L'image d'un souvenir en vignette : sa photo, sinon son étoffe et ses mots, sinon sa rubrique. */
export default {
  components: { Illus, Photo },
  mixins: [commun],
  props: { p: Object, sansMots: Boolean },
  computed: { fond: (c) => (c.p.type === 'parole' && MOTIFS[c.p.motif] ? { background: MOTIFS[c.p.motif].image + ' ' + MOTIFS[c.p.motif].fond } : null) },
}
</script>

<template>
  <Photo v-if="p.photos.length" :nom="p.photos[0]" />
  <span v-else class="etoffe" :style="fond">
    <q v-if="fond && !sansMots">{{ contenu(p, 'titre') }}</q>
    <Illus v-else-if="!fond" :nom="rubriqueDe(p.rubrique)?.illus || 'souvenirs'" />
  </span>
</template>
