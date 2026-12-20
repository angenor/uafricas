<template>
<div class="voile" @click.self="$emit('fermer')" @keydown.esc="$emit('fermer')"><form class="fenetre" role="dialog" aria-modal="true" aria-labelledby="t-creer" @submit.prevent="valider"><header><h2 id="t-creer" tabindex="-1">Ouvrir une salle</h2><button type="button" class="rond" aria-label="Fermer" @click="$emit('fermer')"><Trait nom="croix"></Trait></button></header><label>Langue</label><Cherche :valeur="l ? l.nom : ''" @choisir="l = $event; erreur = ''"></Cherche><p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p><fieldset class="types petit"><legend>Type</legend><button v-for="(t, k) in TYPES" :key="k" type="button" :aria-pressed="type === k" @click="type = k"><Icone :nom="t.icone"></Icone><b>{{ t.nom }}</b></button></fieldset><fieldset v-if="type === 'cours'" class="pour-qui"><legend>Pour qui ?</legend><button v-for="p in [['adultes', 'Adultes'], ['enfants', 'Enfants, avec parents et anciens'], ['tous', 'Tous âges']]" :key="p[0]" type="button" :aria-pressed="pour === p[0]" @click="pour = p[0]">{{ p[1] }}</button></fieldset><label>Titre de la salle<input v-model="titre" maxlength="70" placeholder="Ex. Au marché"></label><p v-if="l" class="apercu-salle"><span class="etiq-type"><Icone :nom="TYPES[type].icone"></Icone>{{ TYPES[type].nom }}</span><span class="etiq-langue">{{ l.nom }}</span><b>{{ titre.trim() || "Ton titre ici" }}</b></p><label>Quand<select v-model="quand"><option value="0">Maintenant</option><option value="60">Dans une heure</option><option value="1440">Demain, à la même heure</option><option value="10080">La semaine prochaine</option></select></label><label class="coche"><input v-model="prive" type="checkbox"><span><b>Salle privée</b>Seules les personnes qui ont le code peuvent entrer.</span></label><button class="bouton plein grand">Ouvrir la salle</button></form></div>
</template>

<script>
import { ETAT } from './services.js';
import { TYPES } from './contenus.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Cherche from './Cherche.vue';
import { PAR_CODE } from './commun.js';

export default {
  components: { Cherche, Icone, Trait }, props: { code: String }, emits: ['fermer', 'fait'], data() { return { TYPES, l: PAR_CODE.get(this.code) || null, type: 'causerie', pour: 'adultes', titre: '', prive: false, quand: '60', erreur: '' }; },
  methods: { valider() { if (!this.l) { this.erreur = 'Choisissez la langue de la salle.'; return; } const prive = this.prive, A = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789', x = crypto.getRandomValues(new Uint8Array(6)); const s = { id: crypto.randomUUID(), debut: Date.now() + +this.quand * 6e4, code: this.l.code, type: this.type, pour: this.type === 'cours' ? this.pour : undefined, titre: this.titre.trim() || { cours: 'Première leçon', causerie: 'Saluer et se présenter', nid: 'Jouer et chanter', pratique: 'Se retrouver pour parler', atelier: 'Écrire ensemble' }[this.type], guide: 'moi', dans: +this.quand, pris: 1, places: { cours: 20, causerie: 6, nid: 8, pratique: 15, atelier: 12 }[this.type], niveau: 'Tous niveaux', prive, codeSecret: prive ? [...x].map((n) => A[n % A.length]).join('') : '' }; ETAT.creees.push(s); this.$emit('fait', s); } },
};
</script>
