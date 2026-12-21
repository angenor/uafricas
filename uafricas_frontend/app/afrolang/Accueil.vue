<template>
<div class="accueil">
  <section class="ouverture"><Perles ref="perles" :langues="vives" :visibles="visibles" collier :appels="appels" consigne="Touche un point : tu entres dans la salle de sa langue" @ouvrir="aller('langue/' + $event.code)"></Perles><div class="largeur"><div class="appel"><div class="titre-appel"><h1 tabindex="-1">AfroLang</h1><button type="button" class="cest-quoi" @click="$emit('aide')"><Trait nom="aide"></Trait>{{ $al('C’est quoi AfroLang ?') }}</button></div><p class="devise"><b>{{ nombre(vivantes) }}</b> langues africaines et afrodescendantes.<br><em>Laquelle veux-tu entendre ?</em></p><Cherche grand indice="Cherche ta langue et fais-la vivre dans sa salle" @choisir="aller('langue/' + $event.code)" @saisir="q = $event"></Cherche><p class="essais"><span>Essaie</span><button v-for="c in ['wol', 'fuc', 'swh', 'hat', 'mos', 'yor']" :key="c" type="button" @click="aller('langue/' + c)"><i :style="{ background: couleurFamille(PAR_CODE.get(c).famille) }"></i>{{ PAR_CODE.get(c).nom }}</button><a class="plus-essais" href="#/langues" aria-label="Toutes les langues" title="Toutes les langues">+</a></p><div class="jour-hero"><div class="ecoute-jour" :class="{ joue }"><button type="button" class="haut-parleur" :aria-label="'Écouter le bonjour en ' + jour.l.nom" @click="ecouterJour"><Trait nom="son"></Trait></button><a :href="'#/langue/' + jour.l.code"><span>Langue du jour<b>{{ jour.l.nom }}</b></span><Trait nom="suite"></Trait></a></div><p v-if="entendu"><b :lang="jour.l.code" dir="auto">{{ jour.p.bonjour }}</b>{{ jour.p.sens }}. <a :href="'#/langue/' + jour.l.code">Entrer dans sa salle</a></p><div v-if="enDirect" class="direct-v52"><Transition name="direct-tour" mode="out-in"><a :key="enDirect.id" class="direct-une" :href="'#/langue/' + enDirect.code"><span class="badge-direct"><i class="vif"></i>En direct</span><span class="direct-texte"><b>{{ enDirect.titre }}</b><small><img v-if="PAR_CODE.get(enDirect.code).pays[0]" :src="'/afrolang/images/drapeaux/' + PAR_CODE.get(enDirect.code).pays[0].toLowerCase() + '.webp'" alt="">{{ PAR_CODE.get(enDirect.code).nom }}<template v-if="enDirect.pris"> · {{ enDirect.pris }} {{ enDirect.pris > 1 ? 'personnes' : 'personne' }}</template></small></span><em>Entrer<Trait nom="suite"></Trait></em></a></Transition></div></div></div></div></section>
  <section class="largeur portes-couleur v60"><button type="button" class="terre" @click="surprendre"><Icone nom="langues"></Icone><span><b>{{ $al('Surprends-moi') }}</b>{{ $al('Une langue au hasard') }}</span></button><a class="vert" href="#/transmettre"><Icone nom="transmettre"></Icone><span><b>{{ $al('Interroge tes aînés') }}</b>{{ $al('Une voix, un mot sauvé') }}</span></a><a class="brun" :href="'#/dictionnaire' + (ETAT.maLangue ? '/' + ETAT.maLangue : '')"><Icone nom="livre"></Icone><span><b>{{ $al('Un mot pour ma langue') }}</b>{{ $al('Remplis le dictionnaire') }}</span></a><a class="nuit" href="#/alliances"><Icone nom="alliances"></Icone><span><b>{{ $al('Trouve tes cousins') }}</b>{{ $al('La carte des alliances') }}</span></a><a class="orange cinq-porte" href="#/parcours"><Icone nom="ecouter"></Icone><span><b>{{ $al('Mes cinq minutes') }}</b>{{ avance ? avance + ' pas sur 4 aujourd’hui' : 'Un petit pas par jour' }}</span></a><a class="or" href="#/jouer"><Icone nom="jouer"></Icone><span><b>{{ $al('Mes activités') }}</b>{{ $al('Jeux et quiz, une perle à gagner') }}</span></a></section>
  </div>
</template>

<script>
import { REGLAGES } from './langues.js';
import { ETAT } from './services.js';
import Etoffe from './Etoffe.vue';
import { simplifier, tambouriner } from './etoffe.js';
import { PHRASES } from './contenus.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Ecoute from './Ecoute.vue';
import Cherche from './Cherche.vue';
import { nomsPays, LANGUES, PAR_CODE, trouver, voixDe, aller } from './commun.js';
import Perles from './Perles.vue';
import { couleurFamille } from './perles.js';
import LigneSalle from './LigneSalle.vue';
import { toutesSalles } from './ecrans.js';
import { AU_HASARD } from './jeux.js';
import { PAS, avancee } from './parcours.js';

export default {
  components: { Cherche, Perles, Icone, Trait, Etoffe, Ecoute, LigneSalle }, emits: ['entrer', 'annonce', 'creer', 'aide'],
  data: () => ({ PAR_CODE, ETAT, PAS, q: '', plus: false, joue: false, entendu: false, tourDirect: Math.floor(Math.random() * 1000) }),
  mounted() { this.tDirect = setInterval(() => { if (!document.hidden && this.directs.length > 1) this.tourDirect += 1; }, 8000); },
  unmounted() { clearInterval(this.tDirect); },
  computed: {
    avance: () => avancee(),
    vives() { return LANGUES.filter((l) => l.vie !== 0); },
    visibles() { const c = simplifier(this.q.trim()); if (c.length < 2) return null; const s = new Set(trouver(this.q, 3000).map((l) => l.code)); return s.size ? s : null; },
    metier() { const c = Object.keys(PHRASES); return (this.plus ? c : c.slice(0, 4)).map((k) => ({ l: PAR_CODE.get(k), p: PHRASES[k] })); },
    salles() { return toutesSalles().slice(0, 3); }, directs: () => toutesSalles().filter((s) => s.dans <= 0 && (!s.publique || s.pris > 0)).sort((a, b) => (b.pris || 0) - (a.pris || 0)),
    // Les perles qui clignotent : d'abord les Amériques, puis la salle en direct, la langue du jour et quelques langues prêtes.
    appels() { const c = ['jam', 'hat', 'srn', 'pap', this.enDirect?.code, this.jour?.l?.code, 'wol', 'swh', 'yor', 'lin', 'zul', 'amh']; return [...new Set(c.filter(Boolean))]; },
    // Une salle en direct différente chaque jour, s'il y en a plusieurs.
    enDirect() { const d = this.directs; if (!d.length) return null; return d[this.tourDirect % d.length]; }, jour() { const c = Object.keys(PHRASES), d = new Date(), n = Math.floor((d - new Date(d.getFullYear(), 0, 0)) / 864e5); const k = c[n % c.length]; return { l: PAR_CODE.get(k), p: PHRASES[k] }; }, vivantes() { return LANGUES.filter((l) => l.vie !== 0).length; },
  },
  methods: { couleurFamille, ecouterJour() { const v = voixDe(this.jour.l.code, this.jour.p.bonjour); if (v) { const a = new Audio(v[0]); this.joue = true; this.entendu = true; a.onended = a.onerror = () => { this.joue = false; }; a.play().catch(() => { this.joue = false; }); return; } const t = tambouriner(this.jour.p.dit || this.jour.p.bonjour); this.joue = true; this.entendu = true; setTimeout(() => { this.joue = false; }, t || 400); }, aller, nomsPays, surprendre() { aller('langue/' + AU_HASARD(Object.keys(PHRASES))); }, nombre: (n) => n.toLocaleString(REGLAGES.langue) },
};
</script>
