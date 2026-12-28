<script>
import { commun, paysDe } from '../outils.js'

/** Les deux pays qu'un souvenir relie. */
export default {
  mixins: [commun],
  props: { p: Object },
  computed: { rives: (c) => (c.p.rive && paysDe(c.p).length > 1 ? [paysDe(c.p)[0], paysDe(c.p).at(-1)] : null) },
}
</script>

<template>
  <p v-if="rives">
    <span><img :src="drapeau(rives[0])" alt="" width="20" height="14" />{{ nomPays(rives[0]) }}</span>
    <i aria-hidden="true">⇄</i>
    <span><img :src="drapeau(rives[1])" alt="" width="20" height="14" />{{ nomPays(rives[1]) }}</span>
    <slot />
  </p>
</template>
