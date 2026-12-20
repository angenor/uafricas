<template>
<div class="atlas v5"><aside class="atlas-gauche"><header><div><h1 tabindex="-1">{{ $al('Toutes les langues') }}</h1><p class="principe-l"><b>Une langue, une salle.</b> Fais vivre la tienne avec les autres.</p></div><p class="compte-langues" role="status"><b>{{ trouvees.length.toLocaleString('fr-FR') }}</b> {{ trouvees.length > 1 ? 'langues' : 'langue' }}<template v-if="pays">, {{ nomPays(pays) }}</template></p></header>
  <label class="champ-recherche"><Trait nom="chercher"></Trait><input v-model="q" type="search" placeholder="Cherche ta langue et fais-la vivre dans sa salle" :aria-label="$al('Nom de langue')"></label>
  <div class="segments lieux-v63" role="group" aria-label="Lieu"><button v-for="x in [['', 'Partout', 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18'], ['afrique', 'Afrique', 'M9 3l5 1 2 3 4 1-1 4-3 3-1 5-3 1-2-4-1-4-4-2 1-4z'], ['hors', 'Hors d’Afrique', 'M3 15l8-2 6-8 2 1-3 7 5 1 1 2-6 1-3 6-2-1 1-6-8 1z']]" :key="x[0]" type="button" :aria-pressed="lieu === x[0]" @click="lieu = x[0]; cadrer(x[0])"><svg class="trait" viewBox="0 0 24 24" aria-hidden="true"><path :d="x[2]"></path></svg>{{ $al(x[1]) }}</button></div>
  <div class="filtres-ligne"><button type="button" class="lien" :aria-expanded="plusFiltres" @click="plusFiltres = !plusFiltres"><Trait nom="plus"></Trait>{{ plusFiltres ? 'Moins de filtres' : 'Famille, transmission' }}</button><button v-if="filtre" type="button" class="lien" @click="effacer">{{ $al('Effacer les filtres') }}</button></div>
  <div v-if="plusFiltres" class="filtres-plus"><label>{{ $al('Famille') }}<select v-model="famille"><option value="">Toutes</option><option v-for="f in FAMILLES" :key="f">{{ f }}</option></select></label><label>{{ $al('Transmission') }}<select v-model="vie"><option value="">Vivantes</option><option v-for="i in [4, 3, 2, 1, 0]" :key="i" :value="i">{{ $al(VIE[i].nom) }}</option></select></label></div>
  <p v-if="pays" class="pays-choisi"><span>Pays</span><b>{{ nomPays(pays) }}</b><button type="button" class="rond" aria-label="Retirer le pays" @click="pays = ''"><Trait nom="croix"></Trait></button></p>
  <ul class="index" @scroll="plus"><li v-for="l in trouvees.slice(0, max)" :key="l.code"><a :href="'#/langue/' + l.code" class="carte-l"><span class="pastille-l" :style="{ '--c': couleurFamille(l.famille) }" aria-hidden="true">{{ initiale(l.nom) }}</span><span class="txt-l"><b>{{ l.nom }}<em v-if="PHRASES[l.code]" class="prete" title="Premiers mots à écouter">Prête</em></b><span class="pays-l"><img v-if="l.pays[0]" :src="'/afrolang/images/drapeaux/' + l.pays[0].toLowerCase() + '.webp'" alt="" loading="lazy" @error="$event.target.remove()">{{ l.pays.length ? nomsPays(l.pays, 2) : 'Lieu à préciser' }}</span></span><span class="etat-l" :class="'v' + l.vie"><span class="barres-l" aria-hidden="true"><i v-for="k in 4" :key="k" :class="{ on: l.vie != null && k <= l.vie }"></i></span>{{ l.vie == null ? 'À renseigner' : $al(VIE[l.vie].nom) }}</span></a></li><li v-if="!trouvees.length" class="rien">Aucune langue ici. <button type="button" class="lien" @click="effacer">Effacer les filtres</button></li></ul>
  <p class="source">Glottolog (CC BY 4.0), noms Unicode CLDR.</p></aside>
  <section class="atlas-droite"><header><div class="segments vues" role="group" aria-label="Chercher par"><button type="button" :aria-pressed="vue === 'carte'" @click="vue = 'carte'"><Trait nom="carte"></Trait>La carte</button><button type="button" :aria-pressed="vue === 'pays'" @click="vue = 'pays'"><Trait nom="liste"></Trait>Les pays</button></div>
    <div v-if="vue === 'carte'" class="choix couleur-perles" role="group" aria-label="Couleur des perles"><button type="button" :aria-pressed="mode === 'famille'" @click="mode = 'famille'">Familles</button><button type="button" :aria-pressed="mode === 'vie'" @click="mode = 'vie'">Transmission</button></div><button type="button" class="hasard-langue" title="Ouvrir une langue au hasard" @click="auHasard"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="3.5" y="3.5" width="17" height="17" rx="4"></rect><circle cx="8.5" cy="8.5" r="1.4"></circle><circle cx="15.5" cy="8.5" r="1.4"></circle><circle cx="12" cy="12" r="1.4"></circle><circle cx="8.5" cy="15.5" r="1.4"></circle><circle cx="15.5" cy="15.5" r="1.4"></circle></svg>Au hasard</button></header>
    <template v-if="vue === 'carte'"><div class="cadre-zoom" :class="{ zoome: z > 1, glisse }" @wheel.prevent="roue" @pointerdown="saisir" @pointermove="glisser" @pointerup="lacher" @pointercancel="lacher" @pointerleave="lacher" @click.capture="avale"><Perles :langues="LANGUES" :visibles="filtre ? affichees : null" :cadre="cadre" :instant="glisse" :mode="mode" @ouvrir="aller('langue/' + $event.code)"></Perles><div class="zoom" role="group" aria-label="Zoom de la carte" @pointerdown.stop><button type="button" aria-label="Agrandir la carte" title="Agrandir" @click.stop="zoomer(1.6)">+</button><button type="button" aria-label="Réduire la carte" title="Réduire" :disabled="z <= 1" @click.stop="zoomer(1 / 1.6)">−</button><button type="button" aria-label="Toute la carte" title="Toute la carte" :disabled="z <= 1" @click.stop="z = 1"><Trait nom="carte"></Trait></button></div><p class="astuce-zoom v52" :class="{ petite: z > 1 }"><span v-if="z === 1"><b>+</b>Agrandis</span><span v-if="z === 1"><Trait nom="carte"></Trait>Glisse</span><span class="salle-astuce"><i></i>Touche une perle : tu entres dans la salle de sa langue pour parler avec les autres</span></p></div><ul class="legende-ligne"><li v-for="x in legende" :key="x[0]"><i :style="{ background: x[1] }"></i>{{ x[0] }}</li></ul></template>
    <div v-else class="liste-pays deux-colonnes"><section v-for="g in groupes" :key="g.id"><h2>{{ g.nom }}<small>{{ g.l.length }} pays, {{ g.dit }}</small></h2><ul><li v-for="c in g.l" :key="c[0]"><button type="button" :aria-pressed="pays === c[0]" @click="choisirPays(c[0])"><img :src="'/afrolang/images/drapeaux/' + c[0].toLowerCase() + '.webp'" alt="" loading="lazy" @error="$event.target.style.visibility = 'hidden'"><span>{{ c[1] }}</span><small>{{ c[2] }}</small></button></li></ul></section></div></section></div>
</template>

<script>
import { FAMILLES } from './inventaire.js';
import Etoffe from './Etoffe.vue';
import { simplifier, lettres } from './etoffe.js';
import { PHRASES } from './contenus.js';
import Trait from './Trait.vue';
import Cherche from './Cherche.vue';
import { nomPays, nomsPays, VIE, LANGUES, accorder, aller } from './commun.js';
import Perles from './Perles.vue';
import { COULEURS_FAMILLE, AUTRE_FAMILLE, couleurFamille, TEINTE_VIE } from './perles.js';
import { ZONES, AFRIQUE_ONU } from './ecrans.js';

export default {
  components: { Cherche, Perles, Trait, Etoffe }, props: { depart: String },
  data() { return { PHRASES, LANGUES, VIE, q: '', pays: this.depart || '', famille: '', vie: '', lieu: '', mode: 'famille', max: 60, FAMILLES, zone: 0, ZONES, vue: 'carte', plusFiltres: false, z: 1, cx: -17.25, cy: 1.25, glisse: false }; },
  computed: {
    trouvees() { const c = simplifier(this.q.trim()); return LANGUES.filter((l) => (!c || l.cle.includes(c)) && (!this.lieu || (this.lieu === 'hors') === !!l.diaspora) && (!this.pays || l.pays.includes(this.pays)) && (!this.famille || l.famille === this.famille) && (this.vie === '' ? l.vie !== 0 : l.vie === +this.vie)); },
    affichees() { return new Set(this.trouvees.map((l) => l.code)); },
    cadre() { if (this.z <= 1) return null; const a = 75.75 / this.z, b = 36.75 / this.z; return [this.cx - a, this.cx + a, this.cy - b, this.cy + b]; },
    filtre() { return this.q || this.lieu || this.pays || this.famille || this.vie !== ''; },
    groupes() {
      const n = {}; for (const l of LANGUES) if (l.vie !== 0) for (const p of l.pays) n[p] = (n[p] || 0) + 1;
      const tri = (l) => l.map((c) => [c, nomPays(c), n[c] || 0]).filter((x) => x[2]).sort((a, b) => a[1].localeCompare(b[1], 'fr'));
      const af = new Set(AFRIQUE_ONU); return [{ id: 'afrique', nom: 'Afrique', dit: 'États membres de l’ONU', l: tri(AFRIQUE_ONU) }, { id: 'diaspora', nom: 'Afrodescendants', dit: 'Amériques, Caraïbes, océan Indien', l: tri(Object.keys(n).filter((c) => !af.has(c))) }];
    },
    lettres() { return this.groupes.map((g) => ({ ...g, l: g.l.reduce((m, x) => { const k = x[1][0].toUpperCase().normalize('NFD')[0]; (m[k] ||= []).push(x); return m; }, {}) })); },
    legende() { return this.mode === 'vie' ? [...VIE].map((v, i) => [v.nom, TEINTE_VIE[i]]).slice(1).reverse() : [...Object.entries(COULEURS_FAMILLE), ['Autres familles', AUTRE_FAMILLE]]; },
  },
  watch: { trouvees() { this.max = 60; }, z(v) { if (v <= 1) { this.cx = -17.25; this.cy = 1.25; } } },
  methods: {
    // Une langue au hasard, parmi celles que montrent les filtres.
    auHasard() { const l = this.trouvees.length ? this.trouvees : LANGUES; this.aller('langue/' + l[Math.floor(Math.random() * l.length)].code); },
    aller, nomPays, nomsPays, accorder, couleurFamille, initiale: (n) => (n.replace(/^[^\p{L}]+/u, '')[0] || '?').toUpperCase(), teinteVie: (v) => (v == null ? '#655A4A' : TEINTE_VIE[v]),
    zoomer(f, fx = 0.5, fy = 0.5) { const z = Math.min(14, Math.max(1, +(this.z * f).toFixed(3))); if (z > 1) { const v = this.cadre || [-93, 58.5, -35.5, 38], lon = v[0] + fx * (v[1] - v[0]), lat = v[3] - fy * (v[3] - v[2]); this.cx = lon - (fx - 0.5) * 151.5 / z; this.cy = lat + (fy - 0.5) * 73.5 / z; } this.z = z; },
    roue(e) { const r = e.currentTarget.getBoundingClientRect(); this.zoomer(e.deltaY < 0 ? 1.3 : 1 / 1.3, (e.clientX - r.left) / r.width, (e.clientY - r.top) / r.height); },
    saisir(e) { this.p0 = this.z > 1 ? [e.clientX, e.clientY, this.cx, this.cy] : null; this.bouge = false; },
    glisser(e) { if (!this.p0) return; const r = e.currentTarget.getBoundingClientRect(), dx = e.clientX - this.p0[0], dy = e.clientY - this.p0[1]; if (!this.bouge && Math.abs(dx) + Math.abs(dy) < 6) return; this.bouge = true; this.glisse = true; this.cx = this.p0[2] - dx / r.width * 151.5 / this.z; this.cy = this.p0[3] + dy / r.height * 73.5 / this.z; },
    lacher() { this.p0 = null; setTimeout(() => { this.glisse = false; }, 0); },
    avale(e) { if (this.bouge) { e.stopPropagation(); this.bouge = false; } },
    cadrer(k) { if (k === 'hors') { this.z = 2.4; this.cx = -68; this.cy = 12; } else if (k === 'afrique') { this.z = 1.7; this.cx = 17; this.cy = 2; } else this.z = 1; },
    choisirPays(c) { this.pays = this.pays === c ? '' : c; this.lieu = ''; this.$nextTick(() => this.$el.querySelector('.index')?.scrollTo({ top: 0 })); },
    effacer() { this.q = ''; this.lieu = ''; this.pays = ''; this.famille = ''; this.vie = ''; },
    plus(e) { const t = e.target; if (t.scrollTop + t.clientHeight > t.scrollHeight - 120 && this.max < this.trouvees.length) this.max += 60; },
  },
};
</script>
