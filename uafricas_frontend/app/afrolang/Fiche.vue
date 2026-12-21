<template>
<div class="fiche v8 v10"><section class="hero-langue"><div class="largeur hero-grille"><div class="hero-texte"><p class="famille-hero">{{ l.famille }}</p><h1 tabindex="-1">{{ l.nom }}</h1><p v-if="l.pays.length" class="pays-hero"><span v-for="c in l.pays.slice(0, 6)" :key="c"><img :src="'/afrolang/images/drapeaux/' + c.toLowerCase() + '.webp'" alt="" @error="$event.target.remove()">{{ nomPays(c) }}</span><span v-if="l.pays.length > 6">et {{ l.pays.length - 6 }} autres</span></p><p v-else class="pays-hero">Lieu à préciser</p><p v-if="DESCRIPTIONS[l.code]" class="decrite-hero">{{ DESCRIPTIONS[l.code] }}</p>
    <div v-if="p" class="bonjour-hero"><Ecoute :mot="p.bonjour" :code="l.code"></Ecoute><p><small>Dis bonjour</small><b :lang="l.code" dir="auto">{{ p.bonjour }}</b><span>{{ p.sens }}</span></p><button type="button" class="bouton ocre" :disabled="aPerle" @click="saluer">{{ aPerle ? 'Dans mon collier' : 'Je l’ai dit !' }}</button></div></div>
    <button type="button" class="salle-hero" @click="$emit('entrer', publique)"><span class="badge-enligne"><i></i>En ligne<small>24 h/24</small></span><p class="principe"><span>Une langue</span><i>=</i><span>une salle</span></p><b>Apprends le {{ l.nom }} avec les autres</b><span class="presence-hero"><template v-if="publique.pris"><b>{{ publique.pris }}</b> {{ publique.pris > 1 ? 'personnes en ce moment' : 'personne en ce moment' }}</template><template v-else>Sois le premier à entrer</template><template v-if="prevues"> · {{ prevues }} {{ prevues > 1 ? 'rencontres prévues' : 'rencontre prévue' }}</template></span><span class="atouts-hero"><span>Écouter</span><span>Parler</span><span>Tableau</span><span>Ressources</span></span><em>Entrer dans la salle<Trait nom="suite"></Trait></em></button></div></section>
  <div class="largeur actions-langue trois">
    <div v-if="publies && une" class="action dico-pret"><p class="nb-dicos"><b>{{ publies }}</b>{{ publies > 1 ? 'dictionnaires répertoriés' : 'dictionnaire répertorié' }}</p><small class="sur-ref">{{ une.etiquette }}</small><a class="ref-dico" :href="une.lien" target="_blank" rel="noopener"><Icone nom="livre"></Icone><span><b>{{ une.titre }}</b><small>{{ une.qui }}</small></span><Trait nom="dehors"></Trait></a><div class="liens-dico"><a v-if="enLigne" class="bouton plein" :href="enLigne[1]" target="_blank" rel="noopener">Consulter en ligne<Trait nom="dehors"></Trait></a><a class="lien" :href="'#/dictionnaire/' + l.code">Voir les {{ publies }}</a></div></div>
    <a v-else class="action dico-action" :href="'#/dictionnaire/' + l.code"><svg class="anneau" viewBox="0 0 80 80" aria-hidden="true"><circle cx="40" cy="40" r="34" class="fond-anneau"></circle><circle cx="40" cy="40" r="34" class="plein-anneau" :style="{ strokeDasharray: (mots / 100 * 213.6) + ' 213.6' }"></circle><text x="40" y="45">{{ mots }}</text></svg><b>Son dictionnaire</b><span>{{ mots }} mots sur 100 pour commencer</span><span class="publies">{{ publies ? publies + (publies > 1 ? ' dictionnaires publiés existent' : ' dictionnaire publié existe') : 'Aucun dictionnaire répertorié. Aide à écrire le premier !' }}</span><em>Donner un mot<Trait nom="suite"></Trait></em></a>
    <form class="action beau-mot" @submit.prevent="offrir"><Icone nom="academie"></Icone><b>Un beau mot pour la langue commune</b><template v-if="!offert"><input v-model="beau" required maxlength="40" :lang="l.code" dir="auto" :placeholder="'Un mot ' + l.nom" :aria-label="'Un beau mot en ' + l.nom"><input v-model="beauSens" maxlength="80" placeholder="Ce qu’il veut dire" aria-label="Ce qu’il veut dire"><button class="bouton plein">Offrir à l’Académie</button></template><p v-else class="merci-mot"><b>{{ offert }}</b>Merci. L’Académie le relit. <button type="button" class="lien" @click="offert = ''">Un autre</button></p></form>
    <section class="action etat-monde" :class="'v' + l.vie"><Icone nom="veiller"></Icone><b>Son état</b><p class="etat-grand"><strong>{{ l.vie == null ? 'À renseigner' : $al(VIE[l.vie].nom) }}</strong><span class="jauge-etat" aria-hidden="true"><i v-for="i in 4" :key="i" :class="{ on: l.vie != null && i <= l.vie }"></i></span></p><p class="etat-dit">{{ l.vie == null ? 'Transmission à renseigner.' : VIE[l.vie].dit }}</p><ul class="faits"><li v-if="l.pays.length">{{ l.pays.length }} {{ l.pays.length > 1 ? 'pays' : 'pays' }}</li><li>{{ l.famille }}</li><li>{{ l.doc == null ? 'Écrits à renseigner' : DOC[l.doc] }}</li><li>Locuteurs : à renseigner</li></ul><p v-if="voisines.length" class="voisines"><span>Langues proches :</span><a v-for="v in voisines" :key="v.code" :href="'#/langue/' + v.code">{{ v.nom }}</a></p><a class="source" :href="'https://glottolog.org/resource/languoid/id/' + l.glotto" target="_blank" rel="noopener">Source : Glottolog</a></section>
  </div>
  <nav class="largeur plus-langue" aria-label="Autres gestes"><a v-if="p" class="pill-jouer" href="#/jouer/salut"><Icone nom="jouer"></Icone>Jouer en {{ l.nom }}</a><a :href="'#/transmettre/' + l.code"><Trait nom="micro"></Trait>Enregistrer un aîné</a><a :href="'#/deposer/' + l.code"><Trait nom="dossier"></Trait>Partager une ressource<small v-if="ressources">{{ ressources }}</small></a><button type="button" @click="$emit('creer', l.code)"><Trait nom="plus"></Trait>Proposer une rencontre</button><a href="/afrolang/rencontre"><Trait nom="cadenas"></Trait>Rejoindre avec un code</a><button v-if="p" type="button" @click="apprendre"><Trait nom="son"></Trait>Mes cinq minutes</button><button type="button" :aria-pressed="gardee" @click="garder"><Trait nom="main"></Trait>{{ gardee ? 'J’aide cette langue' : 'Aider cette langue' }}</button></nav><section v-if="rencontres.length" class="largeur rencontres-langue" aria-labelledby="t-rencontres"><h2 id="t-rencontres">Rencontres</h2><LigneSalle v-for="s in rencontres" :key="s.id" :s="s" @entrer="$emit('entrer', $event)" @annonce="$emit('annonce', $event)"></LigneSalle></section></div>
</template>

<script>
import { ETAT, COMMUNS } from './services.js';
import Etoffe from './Etoffe.vue';
import { PHRASES, DESCRIPTIONS, DICTIONNAIRES } from './contenus.js';
import { DICOS_PUBLIES, dicoUne } from './dictionnaires.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Portrait from './Portrait.vue';
import Ecoute from './Ecoute.vue';
import { nomPays, nomsPays, VIE, DOC, LANGUES, PAR_CODE, accorder, aller } from './commun.js';
import { combien } from './dictionnaire.js';
import { toutesSalles } from './ecrans.js';
import LigneSalle from './LigneSalle.vue';
import { frapper, gagner } from './jeux.js';

export default {
  // La page d'une langue : quatre gestes sur un écran. La salle publique de la langue est ouverte en permanence.
  components: { Etoffe, Ecoute, Icone, Trait, Portrait, LigneSalle }, props: { code: String }, emits: ['entrer', 'annonce', 'creer'],
  data: () => ({ VIE, DOC, DESCRIPTIONS, beau: '', beauSens: '', offert: '' }),
  computed: {
    l() { return PAR_CODE.get(this.code) || PAR_CODE.get('wol'); }, p() { return PHRASES[this.l.code]; }, aPerle() { return ETAT.collier.includes(this.l.code); }, gardee() { return ETAT.gardees.includes(this.l.code); },
    salles() { return toutesSalles().filter((s) => s.code === this.l.code); }, rencontres() { return this.salles.filter((s) => !s.publique && s.adresse); },
    publique() { return this.salles.find((s) => s.publique) || this.salles.find((s) => s.dans <= 0 && !s.prive && !s.adresse) || { id: 'pub-' + this.l.code, code: this.l.code, type: 'pratique', titre: 'Salle publique', guide: 'afrolang', dans: 0, pris: 0, places: 5000, niveau: 'Tous niveaux', publique: true }; },
    presence() { const s = this.publique, n = this.salles.filter((x) => x.dans > 0).length; return (s.pris ? s.pris + ' personnes en ce moment' : 'Ouverte à tous, à toute heure') + (n ? ', ' + n + (n > 1 ? ' rencontres prévues' : ' rencontre prévue') : ''); },
    mots() { return combien(this.l.code); }, prevues() { return this.salles.filter((x) => x.dans > 0).length; }, publies() { return DICOS_PUBLIES[this.l.code]?.[0] || 0; }, une() { return dicoUne(this.l.code); }, enLigne() { return (DICTIONNAIRES[this.l.code] || [])[0] || null; }, ressources() { const c = this.l.code; return [...ETAT.depots, ...COMMUNS.ressources].filter((d) => d.code === c && d.statut !== 'refusee').length; },
    lieu() { return this.l.pays.length ? (this.l.signes ? 'Signée' : this.l.vie === 0 ? 'Autrefois parlée' : 'Parlée') + ' : ' + nomsPays(this.l.pays, 5) : 'Lieu à préciser'; },
    voisines() { if (this.l.lon == null) return []; return LANGUES.filter((x) => x !== this.l && x.famille === this.l.famille && x.vie !== 0 && x.lon != null).map((x) => [Math.hypot(x.lon - this.l.lon, x.lat - this.l.lat), x]).sort((a, b) => a[0] - b[0]).slice(0, 4).map((x) => x[1]); },
  },
  methods: {
    aller, accorder, nomPays,
    saluer() { if (gagner(this.l.code)) { frapper(2); frapper(2, 0.14); this.$emit('annonce', 'Une perle de plus dans ton collier.'); } },
    apprendre() { ETAT.maLangue = this.l.code; ETAT.parcours = null; aller('parcours'); },
    garder() { const i = ETAT.gardees.indexOf(this.l.code); if (i < 0) ETAT.gardees.push(this.l.code); else ETAT.gardees.splice(i, 1); this.$emit('annonce', i < 0 ? 'Merci. Un relecteur te contactera pour confirmer.' : 'Proposition retirée.'); },
    offrir() { const m = this.beau.trim(); if (!m) return; ETAT.mots.push({ id: crypto.randomUUID(), statut: 'attente', code: this.l.code, mot: m, pourquoi: [this.beauSens.trim() && 'Sens : ' + this.beauSens.trim(), 'Offert par le ' + this.l.nom].filter(Boolean).join('. ') }); this.offert = m; this.beau = ''; this.beauSens = ''; gagner(this.l.code); this.$emit('annonce', 'Mot offert à l’Académie. Il sera relu avant le débat.'); },
  },
};
</script>
