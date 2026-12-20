<template>
<svg class="trait" aria-hidden="true" viewBox="0 0 24 24"><path :d="trace"></path></svg>
</template>

<script>
import { ICONES } from './composants.js';

export default {
  props: { nom: { type: String, required: true } },
  computed: { trace() { return ICONES[this.nom]; } },
};
</script>
