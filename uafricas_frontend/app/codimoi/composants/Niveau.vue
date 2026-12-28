<script>
import { commun } from '../outils.js'
import { NIVEAUX } from '../donnees/interface.js'

export default {
  mixins: [commun],
  props: { id: String },
  data: () => ({ NIVEAUX }),
}
</script>

<template>
  <span class="niveau" :class="'n-' + id" :title="NIVEAUX[id].aide">{{ tr(NIVEAUX[id].nom) }}</span>
</template>
