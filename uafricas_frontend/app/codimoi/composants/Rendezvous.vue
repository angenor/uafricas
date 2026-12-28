<script>
import { commun } from '../outils.js'
import Icone from './Icone.vue'

export default { components: { Icone }, mixins: [commun], props: { p: Object }, inject: ['app'] }
</script>

<template>
  <section class="bloc-rail evenement">
    <p class="jour"><span>{{ p.jour[0] }}</span><b>{{ p.jour[1] }}</b>{{ p.jour[2] }}</p>
    <div>
      <h2>{{ contenu(p, 'titre') }}</h2>
      <p>{{ [lieuDit(p.lieu), p.donnees.heure].filter(Boolean).join(' · ') }}</p>
      <p v-if="p.viennent"><b>{{ p.viennent }}</b> {{ p.viennent > 1 ? 'personnes viennent' : 'personne vient' }}</p>
      <button v-if="!p.vient" type="button" class="pilule ocre" @click="app.venir(p, true)">J’y vais</button>
      <p v-else class="rdv-ok"><Icone nom="coche" />J’y serai</p>
    </div>
    <div v-if="p.vient" class="rdv-suite">
      <p>C’est noté ! Et maintenant :</p>
      <button type="button" @click="app.agenda(p)"><span><b>Ajouter à mon agenda</b><small>Un rappel la veille</small></span></button>
      <button type="button" @click="app.inviter(p)"><span><b>Inviter un proche</b><small>Venez à deux, c’est mieux</small></span></button>
      <NuxtLink to="/codi-moi/coffre"><span><b>Préparer mes photos</b><small>Rangez-les dans votre coffre</small></span></NuxtLink>
      <NuxtLink to="/evenements" class="rdv-lien">Plus d’évènements sur Africalive<Icone nom="suite" /></NuxtLink>
      <button type="button" class="lien petit" @click="app.venir(p, false)">Je n’y vais plus</button>
    </div>
  </section>
</template>
