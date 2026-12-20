<template>
<div class="contribuer-page largeur"><header class="titre-page"><div><h1 tabindex="-1">Mes apports</h1><p class="grand">Les points arrivent quand un apport est confirmé.</p></div><p class="mes-points"><b>{{ points }}</b> points</p></header><div class="apports"><button v-for="a in APPORTS" :key="a.id" type="button" @click="ouvrir(a)"><Icone :nom="a.icone"></Icone><b>{{ a.nom }}</b><span>{{ a.dit }}</span><em>+{{ a.pts }}</em></button></div><section><h2>Déjà donnés</h2><p v-if="!liste.length">Rien encore. Un seul mot suffit pour commencer.</p><ul v-else class="suivi-apports"><li v-for="(x, i) in liste" :key="i"><b>{{ x[0] }}</b><span>{{ x[1] }}</span><em>{{ x[2] }}</em></li></ul></section></div>
</template>

<script>
import { ETAT } from './services.js';
import Icone from './Icone.vue';
import { PAR_CODE } from './commun.js';
import { APPORTS, mesPoints, ETATS_ENVOI } from './plateforme.js';

export default {
  components: { Icone }, emits: ['creer'], data: () => ({ APPORTS }),
  computed: { points: mesPoints, liste: () => [...ETAT.dico.map((m) => ['Mot', PAR_CODE.get(m.code)?.nom + ', ' + m.mot, m]), ...ETAT.depots.map((d) => ['Ressource', d.titre, d]), ...ETAT.voix.map((v) => ['Voix', PAR_CODE.get(v.code)?.nom + ', ' + v.question, v]), ...ETAT.alliances.map((x) => ['Alliance', x.a + ' et ' + x.b, x]), ...ETAT.mots.map((x) => ['Langue commune', x.mot, x])].map((x) => [x[0], x[1], ETATS_ENVOI[x[2].statut || 'attente']]).concat(ETAT.creees.map((s) => ['Salle', s.titre, s.prive ? 'Privée' : 'Visible']), ETAT.gardees.map((c) => ['Aide', PAR_CODE.get(c)?.nom, 'En attente'])) },
  methods: { ouvrir(a) { if (a.va === 'salle') this.$emit('creer', ''); else location.hash = '#/' + a.va; } },
};
</script>
