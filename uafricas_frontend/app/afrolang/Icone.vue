<template>
<svg class="icone" viewBox="0 0 48 48" aria-hidden="true" v-html="ICONES[nom]"></svg>
</template>

<script>
import { ICONES } from './commun.js';

export default {
  props: { nom: String }, data: () => ({ ICONES }),
};
</script>
