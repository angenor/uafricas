<script>
import { reaction } from '../outils.js'

export default { props: { nom: String, rond: Boolean }, computed: { fond: (c) => (c.rond ? { background: reaction(c.nom)?.couleur } : null) } }
</script>

<template>
  <i class="animal" :class="{ rond }" :style="fond"><svg viewBox="0 0 64 64" aria-hidden="true"><use :href="'#a-' + nom" /></svg></i>
</template>
