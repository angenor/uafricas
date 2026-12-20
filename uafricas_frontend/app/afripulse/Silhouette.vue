<template>
<svg class="silhouette" :viewBox="marge" aria-hidden="true"><defs><clipPath :id="'forme-' + code"><path :d="forme.trace"></path></clipPath></defs><path :d="forme.trace" class="lisere"></path><image :href="'/afripulse/images/drapeaux/' + code + '.webp'" :x="forme.cadre[0]" :y="forme.cadre[1]" :width="forme.cadre[2]" :height="forme.cadre[3]" preserveAspectRatio="xMidYMid slice" :clip-path="'url(#forme-' + code + ')'"></image></svg>
</template>

<script>
import { FORMES } from './carte.js';

export default {
  props: { code: { type: String, required: true } },
  computed: {
    forme() { return FORMES[this.code]; },
    marge() { const [x, y, l, h] = this.forme.cadre, m = Math.max(l, h) * .06; return [x - m, y - m, l + 2 * m, h + 2 * m].join(' '); },
  },
};
</script>
