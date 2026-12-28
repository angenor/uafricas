<script>
import { imageDe } from '../outils.js'

export default { props: { nom: [String, Object], alt: { type: String, default: '' }, credit: Boolean }, computed: { adresse: (c) => imageDe(c.nom) } }
</script>

<template>
  <span class="photo">
    <img :src="adresse" :alt="alt" loading="lazy" />
    <small v-if="credit && nom?.credit">Photo : {{ nom.credit }}</small>
  </span>
</template>
