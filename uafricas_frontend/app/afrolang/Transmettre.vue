<template>
<div class="transmettre v14 largeur"><header class="tete-aines"><div><h1 tabindex="-1">{{ $al('Interroge tes aînés') }}</h1><p>Une question, une voix, un mot sauvé pour les jeunes de demain.</p></div><p class="compteur-voix"><b>{{ sauvees }}</b>{{ sauvees > 1 ? 'voix sauvées' : 'voix sauvée' }}</p></header>
  <div class="studio-aines"><section class="cartes-q" aria-label="Choisis ta question"><header><h2>Choisis ta question</h2><button type="button" class="bouton" :disabled="etat === 'ecoute'" @click="hasard"><Trait nom="suite"></Trait>Au hasard</button></header><div class="grille-q"><button v-for="(q, i) in QUESTIONS" :key="i" type="button" :aria-pressed="n === i" :disabled="etat === 'ecoute'" @click="n = i"><Icone :nom="ICONES_Q[i]"></Icone><b>{{ q[0] }}</b><span>{{ q[1] }}</span></button></div></section>
  <section class="studio" :class="etat"><div class="langue-studio"><span>Langue de ton aîné</span><Cherche :valeur="l ? l.nom : ''" indice="Choisis la langue" @choisir="l = $event; souci = ''"></Cherche></div>
    <template v-if="etat === 'pret' || etat === 'ecoute'"><p class="question-studio">{{ QUESTIONS[n][1] }}</p><div class="tissage-studio"><Etoffe v-if="niveaux.length" :niveaux="niveaux.slice(-60)" :haut="80"></Etoffe><ol v-else class="conseils"><li><b>1</b>Demande son accord</li><li><b>2</b>Pose la question</li><li><b>3</b>Écoute sans couper</li></ol></div>
      <div class="micro-studio"><button v-if="etat === 'pret'" type="button" class="gros-micro" :aria-label="'Enregistrer : ' + QUESTIONS[n][1]" @click="enregistrer"><Trait nom="micro"></Trait></button><button v-else type="button" class="gros-micro en-cours" aria-label="Arrêter l’enregistrement" @click="arreter"><Trait nom="arret"></Trait></button><p><b>{{ etat === 'ecoute' ? chrono : 'Appuie pour enregistrer' }}</b>{{ etat === 'ecoute' ? 'J’écoute… appuie pour finir' : 'Jusqu’à deux minutes' }}</p><button v-if="etat === 'pret'" type="button" class="lien" @click="exemple">Essayer avec un exemple</button></div><p v-if="souci" class="erreur" role="alert">{{ souci }}</p></template>
    <form v-else-if="etat === 'relire'" class="relire-studio" @submit.prevent="donner"><h2>Écoute, puis confie cette voix</h2><audio v-if="son" :src="son" controls></audio><Etoffe v-else :niveaux="niveaux.slice(0, 60)" :haut="50"></Etoffe><div class="paire"><label>Ce que tu as entendu<input v-model="mot" :lang="l.code" dir="auto" placeholder="Écris comme tu peux"></label><label>Ce que cela veut dire<input v-model="sens" placeholder="En français"></label></div><fieldset class="acces"><legend>Qui peut l’écouter ?</legend><label v-for="x in [['famille', 'Ma famille'], ['langue', 'Les membres de la langue'], ['public', 'Tout le monde']]" :key="x[0]"><input v-model="usage" type="radio" :value="x[0]"><span>{{ x[1] }}</span></label></fieldset><label class="coche"><input v-model="accord" type="checkbox" required><span><b>Mon aîné est d’accord</b>Il peut faire retirer sa voix à tout moment.</span></label><label class="coche"><input v-model="ia" type="checkbox"><span>Peut aussi servir aux outils numériques (facultatif)</span></label><div class="boutons"><button class="bouton plein grand">Confier cette voix</button><button type="button" class="lien" @click="encore">Recommencer</button></div></form>
    <div v-else class="merci-studio"><span class="perle-merci" aria-hidden="true"></span><h2>Une voix sauvée en {{ l.nom }}</h2><p>Un locuteur la relit. À sa publication : <b>+20 points</b> et la perle {{ l.nom }} dans ton collier.</p><div class="boutons"><button type="button" class="bouton plein grand" @click="encore">Une autre question</button><button type="button" class="bouton grand" @click="aller('langue/' + l.code)">Voir la salle {{ l.nom }}</button></div></div></section></div>
  <p class="note">Maquette : les voix restent sur cet appareil. Sur le site, elles sont relues par un gardien de la langue avant publication.</p></div>
</template>

<script>
import { ETAT } from './services.js';
import Etoffe from './Etoffe.vue';
import { QUESTIONS } from './contenus.js';
import Icone from './Icone.vue';
import Trait from './Trait.vue';
import Cherche from './Cherche.vue';
import { PAR_CODE, SON_HQ, ENREGISTREUR, aller } from './commun.js';
import { frapper, gagner } from './jeux.js';

export default {
  // « Interroge tes aînés » : un studio de poche. Une question, une voix, un mot sauvé.
  components: { Cherche, Icone, Trait, Etoffe }, props: { code: String }, emits: ['annonce'],
  data() { return { QUESTIONS, ICONES_Q: ['livre', 'bulles', 'atelier', 'transmettre', 'ecouter', 'nid'], l: PAR_CODE.get(this.code) || PAR_CODE.get(ETAT.maLangue) || null, n: 0, etat: 'pret', niveaux: [], son: '', mot: '', sens: '', accord: false, usage: 'public', ia: false, souci: '', duree: 0 }; },
  computed: { sauvees: () => ETAT.voix.length, chrono() { return Math.floor(this.duree / 60) + ':' + String(this.duree % 60).padStart(2, '0'); } },
  beforeUnmount() { this.couper(); },
  methods: {
    aller,
    hasard() { let k = this.n; while (k === this.n) k = Math.floor(Math.random() * QUESTIONS.length); this.n = k; frapper(1); },
    async enregistrer() {
      if (!this.l) { this.souci = 'Choisis d’abord la langue de ton aîné.'; return; }
      this.souci = ''; this.niveaux = []; this.son = ''; this.duree = 0;
      try { this.flux = await navigator.mediaDevices.getUserMedia({ audio: SON_HQ() }); } catch (e) { this.souci = 'Le micro n’est pas disponible. Autorise-le dans le navigateur, ou essaie avec un exemple.'; return; }
      const C = window.AudioContext || window.webkitAudioContext, c = new C(), a = c.createAnalyser(); a.fftSize = 512; c.createMediaStreamSource(this.flux).connect(a); this.ctx = c; const d = new Uint8Array(a.fftSize), morceaux = [];
      if (window.MediaRecorder) { this.mr = ENREGISTREUR(this.flux); this.mr.ondataavailable = (e) => morceaux.push(e.data); const type = this.mr.mimeType; this.mr.onstop = () => { this.son = URL.createObjectURL(new Blob(morceaux, { type })); }; this.mr.start(); }
      this.etat = 'ecoute'; this.t = setInterval(() => { this.duree += 1; }, 1000); this.h = setInterval(() => { a.getByteTimeDomainData(d); let s = 0; for (const v of d) s += ((v - 128) / 128) ** 2; this.niveaux.push(Math.min(1, Math.sqrt(s / d.length) * 5)); if (this.niveaux.length >= 900) this.arreter(); }, 140);
    },
    exemple() { if (!this.l) { this.souci = 'Choisis d’abord la langue de ton aîné.'; return; } this.souci = ''; this.niveaux = []; this.duree = 0; this.etat = 'ecoute'; let i = 0; this.t = setInterval(() => { this.duree += 1; }, 1000); this.h = setInterval(() => { i += 1; this.niveaux.push(Math.abs(Math.sin(i * 0.55) * Math.sin(i * 0.13)) * 0.95 + 0.04); if (i >= 46) this.arreter(); }, 60); },
    couper() { clearInterval(this.h); clearInterval(this.t); if (this.mr?.state === 'recording') this.mr.stop(); this.flux?.getTracks().forEach((t) => t.stop()); this.ctx?.close(); this.mr = this.flux = this.ctx = null; },
    arreter() { this.couper(); this.etat = 'relire'; frapper(2); },
    donner() { ETAT.voix.push({ id: crypto.randomUUID(), statut: 'attente', code: this.l.code, question: QUESTIONS[this.n][1], niveaux: this.niveaux.slice(0, 120).map((x) => +x.toFixed(2)), son: this.son, mot: [this.mot, this.sens].filter(Boolean).join(' : '), usage: this.usage, ia: this.ia }); gagner(this.l.code); frapper(2); frapper(2, 0.14); this.etat = 'fait'; this.$emit('annonce', 'Voix confiée. Un locuteur va la relire.'); },
    encore() { this.etat = 'pret'; this.niveaux = []; this.son = ''; this.mot = ''; this.sens = ''; this.accord = false; this.duree = 0; this.n = (this.n + 1) % QUESTIONS.length; },
  },
};
</script>
