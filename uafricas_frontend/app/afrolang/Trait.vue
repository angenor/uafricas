<template>
<svg class="trait" viewBox="0 0 24 24" aria-hidden="true"><path :d="TRAITS[nom]"></path></svg>
</template>

<script>
import { TRAITS } from './commun.js';

export default {
  props: { nom: String }, data: () => ({ TRAITS }),
};
</script>
