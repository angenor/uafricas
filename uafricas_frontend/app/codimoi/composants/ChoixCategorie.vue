<script>
import Illus from './Illus.vue'
import { rubriqueDe, commun } from '../outils.js'
import { RUBRIQUES } from '../donnees/rubriques.js'

export default {
  mixins: [commun],
  components: { Illus },
  props: {
    modelValue: String,
    sujet: String,
    comptes: { type: Object, default: () => ({}) },
    tous: String,
    titre: { type: String, default: 'Catégorie' },
    discret: Boolean,
  },
  emits: ['update:modelValue', 'update:sujet'],
  data: () => ({ ouvert: false, deplie: false, RUBRIQUES }),
  computed: {
    choisie() {
      return rubriqueDe(this.modelValue || (this.tous ? '' : 'moments'))
    },
    valeur() {
      return this.modelValue || (this.tous ? '' : 'moments')
    },
  },
  mounted() {
    this.dehors = (e) => {
      if (!this.$el.contains(e.target)) this.ouvert = false
    }
    document.addEventListener('click', this.dehors)
  },
  unmounted() {
    document.removeEventListener('click', this.dehors)
  },
  methods: {
    choisir(id) {
      this.$emit('update:modelValue', id)
      this.$emit('update:sujet', '')
      this.ouvert = false
    },
    ouvrir() {
      this.ouvert = !this.ouvert
      if (this.ouvert) this.$nextTick(() => this.$el.querySelector('.mc-liste [aria-selected=true]')?.scrollIntoView({ block: 'nearest' }))
    },
  },
}
</script>

<template>
  <p v-if="discret && !modelValue && !deplie" class="mc-discret">
    <span class="bulle-cat"><Illus nom="souvenirs"></Illus></span>
    <span>
      Publié dans
      <b>Souvenirs de vie</b>
      <small>Par défaut · rien à choisir</small>
    </span>
    <button
      type="button"
      class="lien petit"
      @click="deplie = true; ouvert = true">
      Changer de catégorie
    </button>
  </p>
  <div v-else class="menu-cat" :class="{ ouvert }">
    <p class="mc-titre">{{ titre }}</p>
    <button type="button" class="mc-bouton" :aria-expanded="ouvert" aria-haspopup="listbox" @click="ouvrir">
      <span class="bulle-cat"><Illus :nom="valeur ? choisie.illus : 'souvenirs'"></Illus></span>
      <span class="mc-nom">
        <b>{{ valeur ? tr(choisie.nom) : tous }}</b>
        <small>{{ RUBRIQUES.length }} catégories</small>
      </span>
      <svg class="mc-fleche" viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6"></path></svg>
    </button>
    <ul v-if="ouvert" class="mc-liste" role="listbox" :aria-label="titre">
      <li v-if="tous">
        <button type="button" role="option" :aria-selected="!modelValue" @click="choisir('')">
          <span class="bulle-cat"><Illus nom="souvenirs"></Illus></span>
          <b>{{ tous }}</b>
        </button>
      </li>
      <li v-for="r in RUBRIQUES" :key="r.id">
        <button type="button" role="option" :aria-selected="valeur === r.id" @click="choisir(tous || r.id !== 'moments' ? r.id : '')">
          <span class="bulle-cat"><Illus :nom="r.illus"></Illus></span>
          <b>{{ tr(r.nom) }}</b>
          <i v-if="comptes[r.id]" class="nb-cat">{{ comptes[r.id] }}</i>
        </button>
      </li>
    </ul>
    <div v-if="modelValue && choisie.sujets?.length" class="sujets-cat">
      <span>Plus précis :</span>
      <button v-for="x in choisie.sujets" :key="x" type="button" :aria-pressed="sujet === x" @click="$emit('update:sujet', sujet === x ? '' : x)">{{ x }}</button>
    </div>
  </div>
</template>
