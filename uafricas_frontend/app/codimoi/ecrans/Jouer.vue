<script>
import { ACTIVITES, MOTIFS, PROVERBES } from '../donnees/interface.js'
import Illus from '../composants/Illus.vue'
import JeuProverbe from '../composants/JeuProverbe.vue'
import OuEtQuand from '../composants/OuEtQuand.vue'
import Photo from '../composants/Photo.vue'

export default {
  components: { Illus, JeuProverbe, OuEtQuand, Photo },
  inject: ['app'],
  data: () => ({
    ACTIVITES, MOTIFS,
    jeux: [
      { id: 'carte', illus: 'carte', nom: 'Où et quand ?', texte: 'Trouvez le royaume sur la carte, puis son époque', aide: '5 manches · 1000 points' },
      { id: 'proverbe', illus: 'calebasse', nom: 'Complétez le proverbe', texte: 'Choisissez la bonne fin parmi trois', aide: PROVERBES.length + ' proverbes du site' },
    ],
  }),
}
</script>

<template>
  <div class="largeur jouer">
    <header class="jeux-tete bandeau-page"><div class="bandeau-txt"><p class="biblio-compte"><b>2</b> jeux de quelques minutes</p><h1 tabindex="-1">Jouer</h1><p>Testez ce que vous savez de l’Afrique. Choisissez votre jeu :</p></div></header>
    <div class="choix-jeu" role="group" aria-label="Choisir un jeu">
      <button v-for="j in jeux" :key="j.id" type="button" :aria-pressed="app.jeuChoisi === j.id" @click="app.jeuChoisi = j.id"><span class="medaillon-jeu"><Illus :nom="j.illus" /></span><span><b>{{ j.nom }}</b>{{ j.texte }}<small class="meta-jeu">{{ j.aide }}</small></span><em class="etat-jeu">{{ app.jeuChoisi === j.id ? 'En cours' : 'Jouer' }}</em></button>
    </div>
    <OuEtQuand v-if="app.jeuChoisi === 'carte'" />
    <section v-else class="plateau"><JeuProverbe plateau /></section>
    <h2 class="grand-titre">Les autres activités</h2>
    <div class="jeux"><NuxtLink v-for="a in ACTIVITES" :key="a.nom" :to="a.lien"><Photo v-if="a.photo" :nom="a.photo" /><span v-else class="etoffe" :style="{ background: MOTIFS[a.motif].image }"><Illus :nom="a.illus" /></span><b>{{ a.nom }}</b><em>{{ a.texte }}</em></NuxtLink></div>
  </div>
</template>
