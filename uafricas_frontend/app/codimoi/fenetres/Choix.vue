<script>
import { RUBRIQUES } from '../donnees/rubriques.js'
import { REGIONS } from '../donnees/regions.js'
import { REGLAGES, commun, paysDuNavigateur, simplifier } from '../outils.js'
import Fenetre from '../composants/Fenetre.vue'
import Icone from '../composants/Icone.vue'
import Illus from '../composants/Illus.vue'

/** Mes choix : traduction, pays, sujets. */
export default {
  components: { Fenetre, Icone, Illus },
  mixins: [commun],
  inject: ['app'],
  data: () => ({ RUBRIQUES, REGIONS, REGLAGES, q: '' }),
  computed: {
    ici() { const x = paysDuNavigateur(); return x && !this.app.choix.pays.includes(x) ? x : '' },
    regions() {
      const q = simplifier(this.q)
      return REGIONS.map((r) => ({ nom: r.nom, pays: r.pays.filter((x) => simplifier(this.nomPays(x.nom) + ' ' + x.nom).includes(q)) })).filter((r) => r.pays.length)
    },
  },
  methods: {
    effacer() { this.app.choix = { pays: [], rubriques: [] }; this.app.garderEtat() },
    voir() { this.app.garderEtat(); this.app.filtrer({}, 'tout') },
  },
}
</script>

<template>
  <Fenetre :titre="tr('Mes choix')" classe="mes-choix">
    <div class="corps">
      <section v-if="REGLAGES.langue !== 'fr'"><label class="case"><input v-model="REGLAGES.traduire" type="checkbox" @change="app.garderEtat()" /><span><b>{{ tr('Traduire les souvenirs dans ma langue') }}</b>{{ tr('Le texte d’origine reste toujours à un geste.') }}</span></label></section>
      <section>
        <h3>{{ tr('Mes pays et mes origines') }}</h3>
        <input v-model="q" type="search" :placeholder="tr('Chercher un pays')" :aria-label="tr('Chercher un pays')" />
        <p v-if="ici && !q" class="suggere">{{ tr('Vous êtes ici ?') }}<button type="button" @click="app.suivre('pays', ici)"><Icone nom="plus" />{{ nomPays(ici) }}</button></p>
        <div v-for="r in regions" :key="r.nom" class="region"><h4>{{ tr(r.nom) }}</h4><div class="puces"><button v-for="x in r.pays" :key="x.code" type="button" :aria-pressed="app.choix.pays.includes(x.nom)" @click="app.suivre('pays', x.nom)">{{ nomPays(x.nom) }}</button></div></div>
      </section>
      <section>
        <h3>{{ tr('Mes sujets') }}</h3>
        <div class="puces"><button v-for="r in RUBRIQUES" :key="r.id" type="button" :aria-pressed="app.choix.rubriques.includes(r.id)" @click="app.suivre('rubriques', r.id)"><Illus :nom="r.illus" />{{ tr(r.nom) }}</button></div>
        <p>{{ tr('Un souvenir sur quatre vient d’ailleurs, pour continuer à découvrir.') }}</p>
      </section>
    </div>
    <footer><button type="button" class="lien petit" @click="effacer">{{ tr('Tout effacer') }}</button><button type="button" class="bouton grand plein" @click="voir">{{ tr('Voir mes souvenirs') }}</button></footer>
  </Fenetre>
</template>
