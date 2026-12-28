<script>
import { ACTIVITES } from '../donnees/interface.js'
import { commun } from '../outils.js'
import Icone from './Icone.vue'
import Illus from './Illus.vue'

export default { components: { Icone, Illus }, mixins: [commun], data: () => ({ ACTIVITES }) }
</script>

<template>
  <section class="bloc-rail">
    <h2>{{ tr('Activités') }}</h2>
    <div class="activites"><NuxtLink v-for="a in ACTIVITES" :key="a.nom" :to="a.lien"><span class="medaillon"><Illus :nom="a.illus" /></span><Icone nom="suite" class="fleche" /><b>{{ a.nom }}</b><small>{{ a.texte }}</small></NuxtLink></div>
  </section>
</template>
