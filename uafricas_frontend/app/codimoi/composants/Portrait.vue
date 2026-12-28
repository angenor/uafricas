<script>
import { initiales, membre } from '../outils.js'

export default {
  props: { qui: String },
  data: () => ({ casse: false }),
  computed: { m: (c) => membre(c.qui), lettres: (c) => (c.qui === 'moi' && !c.m.prenom ? 'V' : initiales(c.m.prenom || c.m.nom)) },
}
</script>

<template>
  <span class="portrait" aria-hidden="true">
    <img v-if="m.logo" src="/logos/logo-africans.png" alt="" class="logo-portrait" />
    <img v-else-if="m.photo && !casse" :src="m.photo" alt="" loading="lazy" @error="casse = true" />
    <b v-else>{{ lettres }}</b>
  </span>
</template>
