<script>
import Fenetre from '../composants/Fenetre.vue'
import Illus from '../composants/Illus.vue'

export default { components: { Fenetre, Illus }, inject: ['app'] }
</script>

<template>
  <Fenetre titre="C’est quoi Codimoi ?" classe="aide">
    <div class="corps">
      <p class="serif">La mémoire numérique de l’Afrique et de ses diasporas</p>
      <p>L’histoire, les traditions et les savoirs de l’Afrique et des peuples afrodescendants peuvent se perdre avec le temps. Ici, chacun peut les documenter, les préserver et les partager.</p>
      <ul>
        <li><Illus nom="parole" /><span><b>Partagez vos récits</b>Histoires, témoignages, traditions et pratiques</span></li>
        <li><Illus nom="calebasse" /><span><b>Patrimoine immatériel</b>Proverbes, adages, citations, contes et savoirs</span></li>
        <li><Illus nom="passeport" /><span><b>Bibliothèque mémorielle</b>Photos, documents et sons, classés par thème</span></li>
        <li><Illus nom="alliance" /><span><b>La Ronde</b>Des animaux pour dire ce que l’on ressent et ce que l’on apporte</span></li>
      </ul>
      <button type="button" class="bouton grand plein" @click="app.composer()">Publier un souvenir</button>
    </div>
  </Fenetre>
</template>
