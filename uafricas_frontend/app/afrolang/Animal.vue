<template>
<i class="animal" :class="{ rond }" :style="rond ? { background: c } : null"><svg viewBox="0 0 64 64" aria-hidden="true"><use :href="'#a-' + id"></use></svg></i>
</template>

<script>
import { avisDe, poserDessins } from './ronde.js';

export default {
  props: { id: String, rond: Boolean },
  computed: { c() { return avisDe(this.id)?.c; } }, mounted: poserDessins,
};
</script>
