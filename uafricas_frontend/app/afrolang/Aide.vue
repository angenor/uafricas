<template>
<div class="voile" @click.self="$emit('fermer')" @keydown.esc="$emit('fermer')"><div class="fenetre aide-al v5" role="dialog" aria-modal="true" aria-labelledby="t-aide"><header><h2 id="t-aide" tabindex="-1">{{ ['C’est quoi AfroLang ?', 'Ce que tu peux y faire', 'Pourquoi AfroLang'][n] }}</h2><button type="button" class="rond" aria-label="Fermer" @click="$emit('fermer')"><Trait nom="croix"></Trait></button></header>
  <template v-if="n === 0"><p class="accroche">La maison des langues africaines et afrodescendantes.</p><p class="sous-accroche">Ici, on les écoute, on les parle et on les transmet, ensemble.</p><dl class="chiffres-aide"><div><dd>{{ vivantes.toLocaleString('fr-FR') }}</dd><dt>langues vivantes</dt></div><div><dd>{{ pays }}</dd><dt>pays et territoires</dt></div><div><dd>{{ alerte }}</dd><dt>langues en danger</dt></div></dl><p class="note">Chaque perle de la carte est une langue. Source : Glottolog.</p></template>
  <ul v-else-if="n === 1" class="faire"><li v-for="x in FAIRE" :key="x[1]"><button type="button" @click="aller(x[3])"><Icone :nom="x[0]"></Icone><b>{{ x[1] }}</b><span>{{ x[2] }}</span></button></li></ul>
  <template v-else><ol class="buts"><li v-for="x in BUTS" :key="x[1]"><Icone :nom="x[0]"></Icone><p><b>{{ x[1] }}</b>{{ x[2] }}</p></li></ol><div class="boutons"><button type="button" class="bouton plein grand" @click="aller('parcours')">Mes cinq minutes</button><button type="button" class="bouton grand" @click="aller('langues')">Explorer la carte</button></div></template>
  <footer><span class="points" aria-hidden="true"><i v-for="i in 3" :key="i" :class="{ ici: i - 1 === n }"></i></span><span class="boutons"><button v-if="n" type="button" class="bouton" @click="n -= 1">Retour</button><button type="button" class="bouton plein" @click="suite">{{ n < 2 ? 'Suivant' : 'C’est parti' }}</button></span></footer></div></div>
</template>

<script>
import Etoffe from './Etoffe.vue';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import { LANGUES, aller } from './commun.js';

export default {
  components: { Icone, Trait, Etoffe }, emits: ['fermer'],
  data: () => ({ n: 0, vivantes: LANGUES.filter((l) => l.vie !== 0).length, pays: new Set(LANGUES.flatMap((l) => l.pays)).size, alerte: LANGUES.filter((l) => l.vie === 1).length,
    FAIRE: [['ecouter', 'Écouter', 'Une langue en un geste, sans compte', 'langues'], ['rencontrer', 'Parler', 'Des salles en direct avec des natifs', 'langues'], ['jouer', 'Mes activités', 'Jeux et quiz, une perle par langue', 'jouer'], ['transmettre', 'Transmettre', 'La voix d’un aîné, un mot, une ressource', 'transmettre']],
    BUTS: [['veiller', 'Préserver', 'Les langues les plus menacées, transmises aux jeunes.'], ['apprendre', 'Faire vivre', 'À l’école, au travail, dans les médias et le numérique.'], ['alliances', 'Unir', 'La diversité des langues comme lien entre les peuples.']] }),
  mounted() { this.$el.querySelector('h2').focus(); },
  methods: { aller(r) { location.hash = '#/' + r; this.$emit('fermer'); }, suite() { if (this.n < 2) { this.n += 1; this.$nextTick(() => this.$el.querySelector('h2').focus()); } else this.$emit('fermer'); } },
};
</script>
