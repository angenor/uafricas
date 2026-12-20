<template>
<div class="observatoire v52 largeur"><header class="tete-obs"><Icone nom="sym-observatoire"></Icone><div><h1 tabindex="-1">Observatoire des langues</h1><p class="grand">Qui parle encore, qui transmet, et où agir d’abord.</p></div><div class="choix-pays-obs v63" @focusout="($event.relatedTarget && $el.querySelector('.choix-pays-obs').contains($event.relatedTarget)) || (ouvrePays = false)" @keydown.esc="ouvrePays = false"><button type="button" class="bouton-pays" :aria-expanded="ouvrePays" aria-haspopup="listbox" @click="ouvrePays = !ouvrePays; qPays = ''; ouvrePays && $nextTick(() => $el.querySelector('.cherche-pays input')?.focus())"><img v-if="pays" :src="drapeau(pays)" alt=""><span v-else class="globe-pays"><Trait nom="carte"></Trait></span><span><small>Pays</small><b>{{ pays ? (listePays.find((p) => p[0] === pays) || [0, pays])[1] : 'Tous les pays' }}</b></span><svg class="chevron-pays" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6"></path></svg></button>
      <div v-if="ouvrePays" class="liste-pays-obs"><label class="cherche-pays"><Trait nom="chercher"></Trait><input v-model="qPays" type="search" placeholder="Chercher un pays" aria-label="Chercher un pays"></label><ul role="listbox" aria-label="Pays"><li><button type="button" role="option" :aria-selected="!pays" @click="pays = ''; ouvrePays = false"><span class="globe-pays"><Trait nom="carte"></Trait></span>Tous les pays</button></li><li v-for="p in listePays.filter((x) => !qPays.trim() || simplifier(x[1]).includes(simplifier(qPays)))" :key="p[0]"><button type="button" role="option" :aria-selected="pays === p[0]" @click="pays = p[0]; ouvrePays = false"><img :src="drapeau(p[0])" alt="" loading="lazy" @error="$event.target.style.visibility = 'hidden'">{{ p[1] }}<Trait v-if="pays === p[0]" nom="coche"></Trait></button></li></ul></div></div></header>
  <nav class="sommaire-page" aria-label="Sur cette page"><span>Sur cette page</span><button v-for="x in [['o-etats', 'Les 5 états'], ['o-liste', 'Les langues'], ['o-pays', 'Où agir'], ['o-plan', 'Le plan d’urgence']]" :key="x[0]" type="button" @click="defiler(x[0])">{{ x[1] }}<Trait nom="suite"></Trait></button></nav>
  <section id="o-etats" class="etats-obs"><h2><b>{{ total.toLocaleString('fr-FR') }}</b> langues suivies{{ pays ? ' · ' + nomPays(pays) : '' }}<small>Touche un état pour voir ses langues.</small></h2><div class="barre-obs" aria-hidden="true"><i v-for="v in vies.filter((v) => v.n)" :key="v.i" :style="{ flexGrow: v.n, background: teinte(v.i) }" :class="{ actif: etat === v.i }"></i></div>
  <div class="cartes-etat" role="group" aria-label="Choisir un état"><button v-for="v in vies" :key="v.i" type="button" :aria-pressed="etat === v.i" :style="{ '--t': teinte(v.i) }" @click="choisir(v.i)"><svg viewBox="0 0 48 48" aria-hidden="true" v-html="PLANTES[v.i]"></svg><b>{{ v.n.toLocaleString('fr-FR') }}</b><strong>{{ $al(VIE[v.i].nom) }}</strong><small>{{ VIE[v.i].dit }}</small><em>Voir les langues<Trait nom="suite"></Trait></em></button></div>
  <button v-if="inconnu" type="button" class="a-renseigner" :aria-pressed="etat === -1" @click="choisir(-1)">Transmission à renseigner pour <b>{{ accorder(inconnu, 'langue') }}</b>. Tu en parles une ? Aide-nous<Trait nom="suite"></Trait></button></section>
  <section id="o-liste" class="liste-obs" :style="{ '--t': teinte(etat) }"><header><div><span class="pastille-etat"></span><h2>{{ titreEtat }}<small>{{ accorder(choisies.length, 'langue') }}{{ pays ? ' · ' + nomPays(pays) : '' }}{{ etat === 1 || etat === 2 ? ', les moins documentées en premier' : '' }}</small></h2></div><input v-if="choisies.length > 12" v-model="cherche" type="search" placeholder="Chercher une langue ou un pays" aria-label="Chercher dans cette liste"></header>
  <p v-if="!vues.length" class="vide-obs">Aucune langue ici, selon la source.</p>
  <ol v-else><li v-for="l in vues.slice(0, max)" :key="l.code"><a :href="'#/langue/' + l.code" class="lien-obs"><span class="init-obs">{{ l.nom.charAt(0) }}</span><span><b>{{ l.nom }}</b><small><img v-if="l.pays[0]" :src="drapeau(l.pays[0])" alt="" loading="lazy">{{ nomsPays(l.pays, 2) || 'Pays à préciser' }}</small><small class="doc-obs">{{ l.doc == null ? 'Documentation inconnue' : DOC[l.doc] }}</small></span></a><a v-if="etat !== 0" class="rec-obs" :href="'#/transmettre/' + l.code" :aria-label="'Enregistrer un aîné en ' + l.nom"><Icone nom="micro"></Icone></a></li></ol>
  <button v-if="vues.length > max" type="button" class="bouton clair voir-obs" @click="max += 48">Voir {{ Math.min(48, vues.length - max) }} de plus · {{ vues.length - max }} restantes</button></section>
  <section class="appel-obs"><div><b>Tu parles une langue en danger ?</b><span>Ou tu connais un aîné qui la parle ? Dix minutes de sa voix peuvent la sauver.</span></div><a class="bouton plein" href="#/transmettre"><Icone nom="micro"></Icone>Interroger un aîné</a></section>
  <div id="o-pays" class="deux-obs"><section v-if="!pays"><h2>Où le recul touche le plus de langues</h2><p class="note">Langues en recul ou aux derniers locuteurs. Touche un pays.</p><ol class="pays-obs"><li v-for="(p, k) in parPays" :key="p.c"><button type="button" @click="allerPays(p.c)"><em>{{ k + 1 }}</em><img :src="drapeau(p.c)" alt=""><span>{{ nomPays(p.c) }}</span><i :style="{ '--n': p.r / parPays[0].r }"></i><b>{{ p.r }}</b><small>sur {{ p.n }}</small></button></li></ol></section><section v-else><h2>{{ nomPays(pays) }}</h2><button type="button" class="bouton clair" @click="pays = ''">Revenir à tous les pays</button></section><section><h2>Ce qui est déjà décrit</h2><p class="note">Pour les langues encore parlées.</p><ol class="docs-obs"><li v-for="d in docs" :key="d.i" :style="{ '--n': d.n / Math.max(1, ...docs.map((x) => x.n)) }"><span>{{ DOC[d.i] }}</span><i></i><b>{{ d.n.toLocaleString('fr-FR') }}</b></li></ol></section></div>
  <section id="o-plan" class="plan-obs"><h2>Le plan d’urgence pour une langue</h2><ol><li><Icone nom="rencontrer"></Icone><em>1</em><b>Trouver</b><span>Les derniers locuteurs, avec leur accord.</span></li><li><Icone nom="micro"></Icone><em>2</em><b>Enregistrer</b><span>Mots, récits et chants, avec leur famille.</span></li><li><Icone nom="livre"></Icone><em>3</em><b>Écrire</b><span>Un premier lexique avec une université.</span></li><li><Icone nom="nid"></Icone><em>4</em><b>Leçons pour enfants</b><span>Les anciens parlent aux petits enfants.</span></li></ol></section>
  <p class="note">Source : Glottolog, données sous licence CC BY 4.0. Les états de transmission viennent d’études d’années différentes ; ils sont à confirmer avec les communautés et les universités. Le nombre de locuteurs reste à recueillir.</p></div>
</template>

<script>
import { sansAccent, simplifier } from './etoffe.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import { nomPays, nomsPays, VIE, DOC, LANGUES, accorder } from './commun.js';
import { TEINTE_VIE } from './perles.js';
import { PLANTES } from './ecrans.js';

export default {
  components: { Trait, Icone }, data: () => ({ ouvrePays: false, qPays: '', VIE, DOC, PLANTES, pays: '', etat: 1, max: 12, cherche: '' }),
  computed: {
    base() { return LANGUES.filter((l) => !this.pays || l.pays.includes(this.pays)); }, total() { return this.base.length; },
    vies() { return [4, 3, 2, 1, 0].map((i) => ({ i, n: this.base.filter((l) => l.vie === i).length })); }, inconnu() { return this.base.filter((l) => l.vie == null).length; },
    docs() { return [3, 2, 1, 0].map((i) => ({ i, n: this.base.filter((l) => l.doc === i && l.vie !== 0).length })); },
    choisies() { return this.base.filter((l) => (this.etat === -1 ? l.vie == null : l.vie === this.etat)).sort((a, b) => (a.doc ?? -1) - (b.doc ?? -1) || a.nom.localeCompare(b.nom, 'fr')); },
    vues() { const q = sansAccent(this.cherche.trim()); return q ? this.choisies.filter((l) => sansAccent(l.nom).includes(q) || l.pays.some((p) => sansAccent(nomPays(p)).includes(q))) : this.choisies; },
    alerte() { return this.base.filter((l) => l.vie === 1); },
    parPays() { const m = {}; for (const l of LANGUES) if (l.vie !== 0) for (const p of l.pays) { m[p] ||= { c: p, n: 0, r: 0 }; m[p].n += 1; if (l.vie === 1 || l.vie === 2) m[p].r += 1; } return Object.values(m).sort((a, b) => b.r - a.r).slice(0, 10); },
    listePays() { return [...new Set(LANGUES.flatMap((l) => l.pays))].map((c) => [c, nomPays(c)]).sort((a, b) => a[1].localeCompare(b[1], 'fr')); },
    titreEtat() { return this.etat === -1 ? 'À renseigner' : VIE[this.etat].nom; },
  },
  methods: {
    nomPays, nomsPays, accorder, teinte: (i) => (i < 0 ? '#E8DCC6' : TEINTE_VIE[i]),
    choisir(i) { this.etat = i; this.max = 12; this.cherche = ''; this.$nextTick(() => document.getElementById('o-liste')?.scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth', block: 'start' })); },
    allerPays(c) { this.pays = c; this.choisir(this.etat); },
    defiler(id) { document.getElementById(id)?.scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth', block: 'start' }); },
    drapeau: (c) => '/afrolang/images/drapeaux/' + c.toLowerCase() + '.webp', simplifier,
  },
};
</script>
