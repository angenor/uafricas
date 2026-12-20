<template>
<div class="decouvrir v35 largeur"><header class="tete-decouvrir"><h1 tabindex="-1">{{ $al('Découvrir') }}</h1><p>Aller plus loin que les mots : les peuples, la langue commune, l’avenir des langues.</p></header><div class="portes-decouvrir"><a v-for="x in PORTES" :key="x[0]" :href="'#/' + x[0]" :class="'porte-' + x[0]" :style="{ '--a': TEINTES_PORTE[x[0]][0], '--f': TEINTES_PORTE[x[0]][1] }"><span class="tag-porte">{{ TEINTES_PORTE[x[0]][2] }}</span><Icone :nom="x[1]"></Icone><p class="chiffre-porte"><b>{{ x[3] }}</b>{{ x[4] }}</p><h2>{{ x[2] }}</h2><p v-if="x[0] === 'academie'" class="dit-porte message-fort"><b>Crezbafuli+</b><span>la langue africaine commune.</span><strong>Elle n’en remplace aucune.</strong></p><p v-else class="dit-porte">{{ x[5] }}</p><em>{{ TEINTES_PORTE[x[0]][3] }}<Trait nom="suite"></Trait></em></a></div><section class="soeurs v63"><h2>Nos langues vivent aussi ici <small>Les autres maisons d’AfricanS</small></h2><div><a v-for="v in VERS" :key="v[0]" :class="'s-' + v[0]" :href="'https://www.africans-world.org' + ADRESSES[v[0]]" target="_blank" rel="noopener" :title="v[2]"><i class="ic-soeur"><Icone :nom="{ codimoi: 'bulles', librafrica: 'livre', humantech: 'mentor', africamood: 'ecouter', centres: 'atelier', africalive: 'rencontrer' }[v[0]]"></Icone></i><b>{{ v[1] }}</b><span>{{ v[2] }}</span><em>Visiter<Trait nom="dehors"></Trait></em></a></div></section></div>
</template>

<script>
import { VERS, ADRESSES } from './contenus.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import { LANGUES } from './commun.js';
import { ALLIANCES } from './alliances.js';
import { CONCESSIONS } from './village.js';

export default {
  // Découvrir : ce qui va plus loin que les mots, et les autres applications d'AfricanS.
  components: { Icone, Trait }, data: () => ({ VERS, ADRESSES, alerte: LANGUES.filter((l) => l.vie === 1).length, TEINTES_PORTE: { alliances: ['#A74916', '#FFF1D6', 'Jeu', 'Trouver mes cousins'], academie: ['#187A18', '#EAF4E5', 'Participe', 'Proposer un mot'], observatoire: ['#B3261E', '#FCE9E4', 'Agis', 'Voir où agir'], village: ['#C98A00', '#FFF6DD', 'Visite', 'Entrer au village'] } }),
  // [couleur, fond, étiquette, bouton] : une couleur par porte, dans la charte AfricanS.
  computed: { PORTES() { return [['academie', 'sym-academie', 'Académie', 13, 'langues de départ', 'Crezbafuli+, la langue africaine commune. Elle n’en remplace aucune.'], ['observatoire', 'sym-observatoire', 'Observatoire', this.alerte, 'langues en danger', 'Qui parle encore, qui transmet, et où agir d’abord.'], ['alliances', 'sym-alliances', 'Cousins à plaisanterie', ALLIANCES.length, 'alliances entre peuples', 'Se taquiner pour ne pas se battre. Trouve tes cousins sur la carte.'], ['village', 'sym-village', 'Le village AfricanS', CONCESSIONS.length, 'univers à visiter', 'Toutes les maisons, toutes les applications.']]; } },
};
</script>
