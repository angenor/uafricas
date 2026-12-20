<template>
<div class="parcours largeur"><header class="titre-page"><h1 tabindex="-1">{{ $al('Mes cinq minutes') }}</h1><ol class="semaine" aria-label="Cette semaine"><li v-for="(j, i) in semaine" :key="i" :class="{ fait: j.fait, ici: j.ici }">{{ j.x }}</li></ol></header>
  <section v-if="!l || !p || change" class="bloc"><h2 tabindex="-1">Choisis ta langue</h2><p class="discret">24 langues ont leurs premiers mots. Les autres arrivent avec leurs locuteurs.</p><div class="pretes"><button v-for="x in pretes" :key="x.code" type="button" class="bouton contour" :aria-pressed="x.code === code" @click="choisir(x.code)">{{ x.nom }}</button></div></section>
  <template v-else><ol class="pas"><li v-for="(s, i) in PAS" :key="s[1]" :class="{ fait: i < n, ici: i === n }" :aria-current="i === n ? 'step' : null"><Icone :nom="s[0]"></Icone>{{ $al(s[1]) }}</li></ol><section class="bloc etape"><p class="discret"><LienLangue :code="l.code"></LienLangue> <button type="button" class="lien petit" @click="change = true">{{ $al('Changer de langue') }}</button></p>
  <template v-if="n === 0"><h2 tabindex="-1">Écoute chaque mot</h2><p class="consigne-mots"><span>Touche le haut-parleur pour entendre.</span><span class="avance-mots" :aria-label="entendus.length + ' sur ' + mots.length + ' entendus'"><i v-for="m in mots" :key="m[0]" :class="{ on: entendus.includes(m[0]) }"></i><b>{{ entendus.length }}/{{ mots.length }}</b></span></p><ul class="mots cartes-mots"><li v-for="(m, i) in mots" :key="m[0]" :class="{ entendu: entendus.includes(m[0]) }" :style="{ '--i': i }"><small>{{ $al(m[1]) }}</small><b :lang="code" dir="auto">{{ m[2] }}</b><span class="jouer-mot" @click.capture="entendus.includes(m[0]) || entendus.push(m[0])"><Ecoute :mot="m[0] === 'bonjour' ? p.dit || m[2] : m[2]"></Ecoute></span><i class="coche-mot" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg></i></li></ul><button type="button" class="bouton plein grand suite-mots" :class="{ pret: entendus.length === mots.length }" :disabled="!entendus.length" @click="suivre">{{ $al('Continuer') }}<Trait nom="suite"></Trait></button></template>
  <template v-else-if="n === 1"><h2 tabindex="-1">Dis-le à voix haute</h2><ul class="mots"><li v-for="m in mots" :key="m[0]"><span>{{ $al(m[1]) }}</span><b :lang="code" dir="auto">{{ m[2] }}</b><button type="button" class="bouton contour" :aria-pressed="dits.includes(m[0])" @click="dits.includes(m[0]) ? dits.splice(dits.indexOf(m[0]), 1) : dits.push(m[0])">{{ dits.includes(m[0]) ? 'Dit' : 'Je l’ai dit' }}</button></li></ul><button type="button" class="bouton plein grand" :disabled="!dits.length" @click="suivre">{{ $al('Continuer') }}</button></template>
  <template v-else-if="n === 2"><h2 tabindex="-1">À quoi sert ce mot ?</h2><p class="geant" :lang="code" dir="auto">{{ question }}</p><div class="pretes"><button v-for="o in options" :key="o" type="button" class="bouton contour grand" :class="{ juste: rep && o === bon && rep === bon, faux: rep === o && o !== bon }" @click="repondre(o)">{{ $al(o) }}</button></div><p role="status" class="retour">{{ !rep ? '' : rep === bon ? 'Oui, c’est ça.' : 'Pas encore. Essaie un autre choix.' }}</p><button type="button" class="bouton plein grand" :disabled="rep !== bon" @click="suivre">{{ $al('Continuer') }}</button></template>
  <template v-else-if="n === 3"><h2 tabindex="-1">Parle à quelqu’un</h2><p class="discret">Réserve une place, ou appelle un proche et dis-lui « {{ p.bonjour }} ».</p><LigneSalle v-for="s in salles" :key="s.id" :s="s" @entrer="$emit('entrer', $event)" @annonce="$emit('annonce', $event)"></LigneSalle><button type="button" class="bouton plein grand" @click="suivre">C’est fait pour aujourd’hui</button></template>
  <template v-else><Etoffe :mot="p.bonjour" :colonnes="60" :haut="56"></Etoffe><h2 tabindex="-1">C’est fait pour aujourd’hui</h2><p>La perle {{ l.nom }} est dans ton collier. Reviens quand tu veux.</p><div class="rangee"><a class="bouton plein" href="#/jouer">Jouer encore</a><a class="bouton contour" :href="'#/langue/' + code">Voir la page {{ l.nom }}</a><button type="button" class="bouton contour" @click="change = true">Une autre langue</button></div></template></section></template></div>
</template>

<script>
import { ETAT } from './services.js';
import Etoffe from './Etoffe.vue';
import { PHRASES, USAGES, MEMBRES } from './contenus.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Portrait from './Portrait.vue';
import Ecoute from './Ecoute.vue';
import Cherche from './Cherche.vue';
import LienLangue from './LienLangue.vue';
import { PAR_CODE } from './commun.js';
import LigneSalle from './LigneSalle.vue';
import { toutesSalles } from './ecrans.js';
import { AU_HASARD, MELANGE, frapper, gagner } from './jeux.js';
import { aujourdhui, PAS, avancee } from './parcours.js';

export default {
  components: { Cherche, Icone, Trait, Ecoute, Etoffe, LigneSalle, Portrait, LienLangue }, emits: ['entrer', 'annonce', 'creer'],
  data: () => ({ PAS, USAGES, n: 0, change: false, entendus: [], dits: [], rep: '', question: '', options: [], bon: '', MEMBRES }),
  computed: {
    code: () => ETAT.maLangue, l() { return PAR_CODE.get(this.code); }, p() { return PHRASES[this.code]; }, mots() { return USAGES.filter((u) => this.p?.[u[0]]).slice(0, 3).map((u) => [u[0], u[1], this.p[u[0]]]); },
    pretes: () => Object.keys(PHRASES).map((c) => PAR_CODE.get(c)).sort((a, b) => a.nom.localeCompare(b.nom, 'fr')), salles() { const s = toutesSalles(); return [...s.filter((x) => x.code === this.code), ...s.filter((x) => x.code !== this.code)].slice(0, 2); }, semaine() { const d = new Date(), j = (d.getDay() + 6) % 7; return ['L', 'M', 'M', 'J', 'V', 'S', 'D'].map((x, i) => { const t = new Date(d); t.setDate(d.getDate() - j + i); return { x, fait: ETAT.jours.includes(t.toISOString().slice(0, 10)), ici: i === j }; }); },
  },
  created() { this.n = avancee(); if (this.n === 2) this.preparer(); },
  methods: {
    choisir(c) { ETAT.maLangue = c; this.change = false; this.n = 0; this.entendus = []; this.dits = []; this.garder(); }, garder() { ETAT.parcours = { jour: aujourdhui(), code: this.code, n: this.n }; },
    preparer() { const q = AU_HASARD(this.mots); this.bon = q[1]; this.options = MELANGE(USAGES.map((u) => u[1])).slice(0, 4); if (!this.options.includes(this.bon)) this.options[0] = this.bon; this.question = q[2]; this.rep = ''; },
    suivre() { this.n += 1; if (this.n === 2) this.preparer(); if (this.n === 4) { if (!ETAT.jours.includes(aujourdhui())) ETAT.jours.push(aujourdhui()); gagner(this.code); frapper(2); frapper(2, 0.14); } this.garder(); this.$nextTick(() => this.$el.querySelector('h2, h1')?.focus()); },
    repondre(o) { if (this.rep === this.bon) return; this.rep = o; frapper(o === this.bon ? 2 : 0); },
  },
};
</script>
