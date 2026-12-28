<script>
import { commun } from '../outils.js'
import Etoffe from './Etoffe.vue'
import Niveau from './Niveau.vue'

export default { components: { Etoffe, Niveau }, mixins: [commun], props: { p: Object }, inject: ['app'] }
</script>

<template>
  <button type="button" class="carte-fonds" @click="app.agrandir(p, 0)">
    <Etoffe :p="p" />
    <span class="bas"><b>{{ p.type === 'parole' ? tr('Proverbe') : contenu(p, 'titre') }}</b><small>{{ lieuDit(p.lieu) }}</small><Niveau :id="p.niveau" /></span>
  </button>
</template>
