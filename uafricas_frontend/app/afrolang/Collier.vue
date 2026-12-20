<template>
<div class="collier-page v18 largeur"><header class="tete-collier"><div class="titre-collier"><span class="perle-titre" aria-hidden="true"><i></i><i></i><i></i></span><div><h1 tabindex="-1">{{ $al('Mon collier') }}</h1><p class="avance-collier"><span class="jauge-collier" :style="{ '--p': Math.min(1, perles.length / but) }"><b>{{ perles.length }}</b>/{{ but }}</span><span>{{ !perles.length ? 'Salue ta première langue : elle devient ta première perle.' : perles.length >= but ? 'Bravo ! Ton ' + nomRang.toLowerCase() + ' est complet.' : 'Encore ' + (but - perles.length) + (but - perles.length > 1 ? ' perles' : ' perle') + ' pour le ' + nomRang.toLowerCase() + '.' }}</span></p></div></div><ol class="rangs-collier" aria-label="Les rangs du collier"><li v-for="r in RANGS" :key="r[0]" :class="{ fait: perles.length >= r[0], ici: r[0] === but }"><b>{{ r[0] }}</b>{{ r[1] }}</li></ol></header>
  <div class="atelier-collier"><section class="vitrine"><p class="explique-collier v63"><span><i class="perle-mini"></i><b>1 perle = 1 langue saluée</b></span><span><i class="perle-mini couleurs"></i>Sa couleur = sa famille de langues</span></p><svg class="rang-perles" viewBox="0 0 1000 340" role="img" :aria-label="perles.length + ' perles sur ' + but"><path :d="fil"></path><g v-for="p in places" :key="p.i" :transform="'translate(' + p.x + ' ' + p.y + ')'" :class="{ neuve: p.l && p.l.code === vient }"><title v-if="p.l">{{ p.l.nom }}</title><circle :r="but > 30 ? 9 : but > 12 ? 17 : 26" :fill="p.l ? couleurFamille(p.l.famille) : '#FFFDF8'" :class="{ vide: !p.l }"></circle><circle v-if="p.l" :cx="but > 30 ? -3 : -7" :cy="but > 30 ? -3 : -7" :r="but > 30 ? 2.500 : 6" fill="#FFFDF8" opacity=".55"></circle></g></svg><ul v-if="perles.length" class="mes-perles"><li v-for="l in perles" :key="l.code"><a :href="'#/langue/' + l.code"><i :style="{ background: couleurFamille(l.famille) }"></i>{{ l.nom }}</a></li></ul><p v-else class="vide-collier">Ton collier attend sa première perle.</p><ul v-if="familles.length" class="familles-collier" aria-label="Familles de langues"><li v-for="f in familles" :key="f[0]"><i :style="{ background: f[1] }"></i>{{ f[0] }}</li></ul></section>
  <aside class="cote-collier"><section class="gagner-perle"><h2>Gagner une perle</h2><ol><li><b>1</b>Écoute et répète un bonjour, juste en dessous</li><li><b>2</b><a href="#/jouer">Gagne une manche d’un jeu</a></li><li><b>3</b><a href="#/langues">Entre dans la salle d’une langue</a></li></ol></section><section><h2>Prochaines perles</h2><ul class="prochaines-l"><li v-for="s in suggestions" :key="s[0]"><Ecoute :mot="s[1].bonjour" :code="s[0]"></Ecoute><p><b :lang="s[0]" dir="auto">{{ s[1].bonjour }}</b><a :href="'#/langue/' + s[0]">{{ nomDe(s[0]) }}</a><small v-if="voixDe(s[0], s[1].bonjour)" class="voix-vraie"><i></i>Vraie voix · {{ voixDe(s[0], s[1].bonjour)[1] }}</small></p><button type="button" class="bouton" @click="saluer(s[0])">Je l’ai dit</button></li></ul><p class="note">Écoute la vraie voix, répète à voix haute, puis touche « Je l’ai dit ». Pas encore de voix ? Prête la tienne.</p></section>
  <section><h2>Mes apports</h2><ul class="bilan-mini"><li v-for="b in bilan" :key="b[0]"><a :href="b[2]"><b>{{ b[1] }}</b>{{ b[0] }}</a></li></ul></section></aside></div></div>
</template>

<script>
import { ETAT } from './services.js';
import Etoffe from './Etoffe.vue';
import { PHRASES } from './contenus.js';
import Trait from './Trait.vue';
import Ecoute from './Ecoute.vue';
import { PAR_CODE, voixDe, aller } from './commun.js';
import { COULEURS_FAMILLE, couleurFamille } from './perles.js';
import { frapper, gagner } from './jeux.js';

export default {
  // Mon collier : une perle par langue saluée. Les prochaines se gagnent ici même, en un geste.
  components: { Trait, Etoffe, Ecoute }, emits: ['annonce'], data: () => ({ PALIERS: [5, 12, 24, 54], RANGS: [[5, 'Premier rang'], [12, 'Petit collier'], [24, 'Grand collier'], [54, 'Collier des 54']], vient: '' }),
  computed: {
    perles: () => ETAT.collier.map((c) => PAR_CODE.get(c)).filter(Boolean), but() { return this.PALIERS.find((p) => p > this.perles.length) || this.perles.length + 10; },
    places() { const n = this.but; return Array.from({ length: n }, (_, i) => { const t = (i + 0.5) / n, x = 60 + t * 880; return { i, x, y: 40 + Math.sin(t * Math.PI) * 250, l: this.perles[i] }; }); },
    fil: () => 'M' + Array.from({ length: 61 }, (_, i) => (60 + i / 60 * 880).toFixed(1) + ' ' + (40 + Math.sin(i / 60 * Math.PI) * 250).toFixed(1)).join('L'),
    nomRang() { return (this.RANGS.find((r) => r[0] === this.but) || [0, 'Rang suivant'])[1]; },
    familles() { const m = new Map(); for (const l of this.perles) { const c = couleurFamille(l.famille); m.set(c, COULEURS_FAMILLE[l.famille] ? l.famille : 'Autres familles'); } return [...m].map(([c, f]) => [f, c]); },
    suggestions() { return Object.keys(PHRASES).filter((c) => !ETAT.collier.includes(c)).sort((a, b) => !!voixDe(b, PHRASES[b].bonjour) - !!voixDe(a, PHRASES[a].bonjour)).slice(0, 3).map((c) => [c, PHRASES[c]]); },
    bilan: () => [['Voix données', ETAT.voix.length, '#/transmettre'], ['Mots donnés', ETAT.dico.length, '#/dictionnaire'], ['Places réservées', ETAT.reservees.length, '#/langues'], ['Mots pour la langue commune', Object.values(ETAT.propositions).flat().length + ETAT.mots.length, '#/academie']],
  },
  methods: { voixDe, couleurFamille, nomDe: (c) => PAR_CODE.get(c).nom, aller, saluer(c) { if (gagner(c)) { this.vient = c; frapper(2); frapper(2, 0.14); setTimeout(() => { this.vient = ''; }, 1200); } } },
};
</script>
