<script>
import { ICONES } from '../donnees/interface.js'

export default { props: { nom: String }, computed: { trace: (c) => ICONES[c.nom] } }
</script>

<template>
  <svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="trace" /></svg>
</template>
