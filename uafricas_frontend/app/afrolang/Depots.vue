<template>
<div class="depots"><div v-if="presentes.length > 1 && !sortes" class="pretes"><button v-for="s in presentes" :key="s[0]" type="button" class="bouton" :aria-pressed="voir === s[0]" @click="voir = voir === s[0] ? '' : s[0]">{{ $al(s[1]) }}</button></div><ul v-if="liste.length" class="depot-liste"><li v-for="d in liste" :key="d.id" :class="'s-' + d.sorte"><Trait :nom="nomSorte(d.sorte)[2]"></Trait><p><a v-if="d.lien" :href="d.lien" target="_blank" rel="noopener nofollow">{{ d.titre }}</a><b v-else>{{ d.titre }}</b><small>{{ $al(nomSorte(d.sorte)[1]) }}<template v-if="d.statut !== 'publiee'">, {{ $al(d.statut === 'refusee' ? 'non retenue' : 'en relecture') }}</template></small></p><span v-if="!ETAT.depots.includes(d)" class="gouts"><button type="button" :aria-pressed="ETAT.gouts[d.id] === '+'" aria-label="J’aime" @click="gout(d, '+')"><Trait nom="aime"></Trait>{{ (d.aime || 0) + (ETAT.gouts[d.id] === '+' ? 1 : 0) }}</button><button type="button" :aria-pressed="ETAT.gouts[d.id] === '-'" aria-label="Je n’aime pas" @click="gout(d, '-')"><Trait nom="aimepas"></Trait></button></span><button v-if="ETAT.depots.includes(d)" type="button" class="lien" @click="oter(d)">{{ $al('Retirer') }}</button></li></ul><p v-else-if="!forme">{{ $al('Aucune ressource pour l’instant. Offrez la première.') }}</p>
  <form v-if="forme" class="bloc" @submit.prevent="proposer"><fieldset><legend>{{ $al('Que veux-tu partager ?') }}</legend><div class="pretes"><button v-for="s in SORTES" :key="s[0]" type="button" class="bouton" :aria-pressed="sorte === s[0]" @click="sorte = s[0]"><Trait :nom="s[2]"></Trait>{{ $al(s[1]) }}</button></div></fieldset><label>{{ $al('Titre') }}<input v-model="titre" maxlength="90" required></label><div class="paire"><label>{{ $al('Fichier') }}<input type="file" @change="prendre"></label><label>{{ $al('ou lien') }}<input v-model="lien" type="url" placeholder="https://" :disabled="!!fichier"></label></div><p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p><label class="coche"><input v-model="droit" type="checkbox" required><span>{{ $al('J’ai le droit de partager ce contenu, ou il est libre.') }}</span></label><button class="bouton plein">{{ $al('Proposer') }}</button></form>
  <button v-else type="button" class="bouton" @click="forme = true"><Trait nom="plus"></Trait>{{ $al('Ajouter une ressource') }}</button></div>
</template>

<script>
import * as Vue from 'vue';
import { ETAT, COMMUNS } from './services.js';
import { dicosDe } from './dictionnaires.js';
import Trait from './Trait.vue';
import { PAR_CODE } from './commun.js';
import { SORTES } from './dictionnaire.js';
import { gagner } from './jeux.js';

export default {
  components: { Trait }, props: { code: String, ouvert: Boolean, sortes: Array }, emits: ['annonce'],
  data() { return { SORTES, ETAT, forme: this.ouvert, sorte: 'document', titre: '', lien: '', fichier: '', brut: null, droit: false, erreur: '', voir: '' }; },
  computed: { socle() { const l = PAR_CODE.get(this.code); return l?.glotto ? [{ id: 'glotto-' + l.code, code: l.code, sorte: 'lien', titre: 'Fiche Glottolog : sources et bibliographie', lien: 'https://glottolog.org/resource/languoid/id/' + l.glotto, statut: 'publiee', aime: 0 }, ...dicosDe(l).slice(0, 3).map((x) => ({ id: 'dico-' + x[0] + '-' + l.code, code: l.code, sorte: 'lexique', titre: 'Dictionnaire ' + x[0] + ' : ' + x[2], lien: x[1], statut: 'publiee', aime: 0 }))] : []; }, liste() { return [...ETAT.depots, ...COMMUNS.ressources.filter((r) => !ETAT.depots.some((d) => d.id === r.id)), ...this.socle].filter((d) => d.code === this.code && (!this.voir || d.sorte === this.voir) && (!this.sortes || this.sortes.includes(d.sorte))); }, presentes() { return SORTES.filter((s) => [...ETAT.depots, ...COMMUNS.ressources].some((d) => d.code === this.code && d.sorte === s[0])); } },
  methods: {
    prendre(e) { const f = e.target.files[0]; this.erreur = ''; if (f && f.size > 50e6) { this.erreur = 'Fichier trop lourd : 50 Mo au plus.'; e.target.value = ''; return; } this.fichier = f ? f.name : ''; this.brut = f ? Vue.markRaw(f) : null; if (f && !this.titre) this.titre = f.name.replace(/\.[^.]+$/, ''); },
    proposer() { if (!this.fichier && !/^https?:\/\/\S+\.\S+/.test(this.lien.trim())) { this.erreur = 'Ajoutez un fichier ou un lien complet, qui commence par https://'; return; } ETAT.depots.unshift({ id: crypto.randomUUID(), statut: 'attente', brut: this.brut, code: this.code, sorte: this.sorte, titre: this.titre.trim(), lien: this.fichier ? '' : this.lien.trim(), fichier: this.fichier }); gagner(this.code); this.titre = ''; this.lien = ''; this.fichier = ''; this.droit = false; this.erreur = ''; this.forme = this.ouvert; this.$emit('annonce', 'Merci. Un relecteur vérifie, puis la ressource apparaît pour tous.'); },
    gout(d, g) { ETAT.gouts[d.id] = ETAT.gouts[d.id] === g ? '' : g; }, oter(d) { ETAT.depots.splice(ETAT.depots.findIndex((x) => x.id === d.id), 1); }, nomSorte: (k) => SORTES.find((s) => s[0] === k),
  },
};
</script>
