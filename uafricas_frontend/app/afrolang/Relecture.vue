<template>
<div class="relecture largeur"><header class="titre-page"><h1 tabindex="-1">Relecture</h1><p class="mes-points"><b>{{ tout.length }}</b> à relire</p></header><div class="pretes"><button type="button" class="bouton" :aria-pressed="!filtre" @click="filtre = ''">Tout</button><button v-for="(s, k) in SORTES_RELECTURE" :key="k" type="button" class="bouton" :aria-pressed="filtre === k" @click="filtre = k">{{ s[0] }}</button></div><ul class="a-relire"><li v-for="x in liste" :key="x.sorte + x.id"><Icone :nom="SORTES_RELECTURE[x.sorte][1]"></Icone><p><b>{{ titre(x) }}</b><small>{{ [langue(x), detail(x)].filter(Boolean).join('. ') }}</small></p><audio v-if="x.son" :src="x.son" controls></audio><button type="button" class="bouton plein" :disabled="occupe === x.id" @click="decider(x, 'publiee')">Publier</button><button type="button" class="bouton" :disabled="occupe === x.id" @click="decider(x, 'refusee')">Refuser</button></li></ul><p v-if="!liste.length" class="discret">Rien à relire.</p></div>
</template>

<script>
import { SERVICES } from './services.js';
import Icone from './Icone.vue';
import { PAR_CODE } from './commun.js';
import { CENT } from './dictionnaire.js';
import { SORTES_RELECTURE, enRelecture } from './relecture.js';

export default {
  components: { Icone }, emits: ['annonce'], data: () => ({ SORTES_RELECTURE, filtre: '', occupe: '' }),
  computed: { tout: enRelecture, liste() { return this.tout.filter((x) => !this.filtre || x.sorte === this.filtre); } },
  methods: {
    langue: (x) => PAR_CODE.get(x.code)?.nom || '',
    titre(x) { return x.sorte === 'dico' ? `${x.mot} = ${x.n != null ? CENT[x.n].fr : x.sens}` : x.sorte === 'alliances' ? `${x.a} et ${x.b}` : x.titre || x.mot || x.question; },
    detail(x) { return x.sorte === 'alliances' ? `${x.lieu}. À confirmer par : ${x.source}` : x.sorte === 'depots' ? x.lien || x.fichier : x.ou || x.pourquoi || ''; },
    async decider(x, statut) { this.occupe = x.id; try { await SERVICES.decider(x.sorte, x.id, statut); this.$emit('annonce', statut === 'publiee' ? 'Publié. La personne reçoit ses points.' : 'Refusé. La personne est prévenue.'); } catch (e) { this.$emit('annonce', e.message); } this.occupe = ''; },
  },
};
</script>
