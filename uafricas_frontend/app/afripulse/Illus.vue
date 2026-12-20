<template>
<svg class="illus" aria-hidden="true" viewBox="0 0 48 48" v-html="dessin"></svg>
</template>

<script>
import { ILLUSTRATIONS } from './illustrations.js';

export default {
  props: { nom: { type: String, required: true } },
  computed: { dessin() { return ILLUSTRATIONS[this.nom] || ''; } },
};
</script>
