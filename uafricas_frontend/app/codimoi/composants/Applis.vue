<script>
import { APPLIS } from '../donnees/interface.js'
import Icone from './Icone.vue'
import Illus from './Illus.vue'

export default { components: { Icone, Illus }, data: () => ({ APPLIS }) }
</script>

<template>
  <div class="applis"><NuxtLink v-for="a in APPLIS" :key="a.id" :to="a.lien"><span class="medaillon"><Illus :nom="a.illus" /></span><span><b>{{ a.nom }}</b><small>{{ a.texte }}</small></span><Icone nom="suite" class="fleche" /></NuxtLink></div>
</template>
