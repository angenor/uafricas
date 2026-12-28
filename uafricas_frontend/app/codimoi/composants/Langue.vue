<script>
import { REGLAGES, traduitIci, commun } from '../outils.js'

export default {
  mixins: [commun],
  props: { p: Object },
  data: () => ({ REGLAGES }),
  computed: {
    possible() {
      return !!this.p.trad?.[REGLAGES.langue]
    },
    traduit() {
      return traduitIci(this.p)
    },
  },
}
</script>

<template>
  <p v-if="REGLAGES.langue !== 'fr' && p.qui !== 'moi'" class="langue-souvenir">
    <template v-if="traduit">
      {{ tr('Traduction automatique') }}
      <button type="button" @click="p.original = true">{{ tr('Voir l’original') }}</button>
    </template>
    <template v-else>
      {{ tr('En français') }}
      <button v-if="possible && REGLAGES.traduire" type="button" @click="p.original = false">{{ tr('Voir la traduction') }}</button>
    </template>
  </p>
</template>
