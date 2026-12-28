<script>
import { commun } from '../outils.js'
import Icone from './Icone.vue'
import Parole from './Parole.vue'
import Portrait from './Portrait.vue'

/** Les paroles sous un souvenir : la première seule, puis toutes à la demande. */
export default {
  components: { Icone, Parole, Portrait },
  mixins: [commun],
  props: { p: Object, tout: Boolean },
  inject: ['app'],
  data: () => ({ ouvert: false, mot: '', cible: null, tete: null, reponse: '', envoi: false }),
  computed: {
    visibles() { return this.tout || this.ouvert ? this.p.mots : this.p.mots.slice(0, 1) },
    invite() {
      return {
        cheznous: ['Comment dit-on, ou comment fait-on, chez vous ?', 'Peuple, lieu, et votre version'],
        reconnais: ['Que reconnaissez-vous ?', 'Une personne, un lieu, une date, un objet'],
      }[this.p.apport]
    },
  },
  methods: {
    /** Appelé par le bouton « Dire un mot » de la carte. */
    async parler() {
      this.ouvert = !this.ouvert
      if (!this.ouvert) return
      if (this.p.nbMots > this.p.mots.length) await this.app.chargerParoles(this.p)
      this.$nextTick(() => this.$refs.champ?.focus())
    },
    async dire() {
      const t = this.mot.trim()
      if (!t || this.envoi) return
      this.envoi = true
      if (await this.app.dire(this.p, t, { apport: this.p.apport })) {
        this.mot = ''
        this.ouvert = true
      }
      this.envoi = false
    },
    repondre(tete, c) {
      this.tete = tete
      this.cible = c
      this.reponse = c !== tete && c.qui !== 'moi' ? '@' + this.membre(c.qui).nom.split(' ')[0] + ' ' : ''
      this.$nextTick(() => [this.$refs.champReponse].flat()[0]?.focus())
    },
    async envoyerReponse() {
      const t = this.reponse.trim()
      if (!t || this.envoi) return
      this.envoi = true
      if (await this.app.dire(this.p, t, { parent: this.cible.id })) this.tete = null
      this.envoi = false
    },
    enlever(liste, c) {
      liste.splice(liste.indexOf(c), 1)
      this.p.nbMots -= 1 + (c.reponses?.length || 0)
    },
  },
}
</script>

<template>
  <div class="echos">
    <template v-for="c in visibles" :key="c.id">
      <Parole :c="c" @repondre="repondre(c, c)" @retiree="enlever(p.mots, c)" />
      <div v-if="c.reponses.length || tete === c" class="reponses">
        <Parole v-for="r in c.reponses" :key="r.id" :c="r" reponse @repondre="repondre(c, r)" @retiree="enlever(c.reponses, r)" />
        <form v-if="tete === c" class="ecrire repondre-form" @submit.prevent="envoyerReponse">
          <Portrait qui="moi" />
          <input ref="champReponse" v-model="reponse" type="text" maxlength="400" :placeholder="'Répondre à ' + membre(cible.qui).nom + '…'" :aria-label="'Répondre à ' + membre(cible.qui).nom" />
          <button class="rond-haut" aria-label="Envoyer la réponse" :disabled="!reponse.trim() || envoi"><Icone nom="envoyer" /></button>
          <button type="button" class="lien petit" @click="tete = null">Annuler</button>
        </form>
      </div>
    </template>
    <button v-if="!ouvert && !tout && p.nbMots > 1" type="button" class="lien petit" @click="parler">{{ tr('Lire les {n} paroles', { n: p.nbMots }) }}</button>
    <p v-if="invite" class="suite-apport">{{ invite[0] }}</p>
    <form class="ecrire" @submit.prevent="dire">
      <Portrait qui="moi" />
      <input ref="champ" v-model="mot" type="text" maxlength="400" :placeholder="invite ? invite[1] : p.sobre ? 'Un nom, un lieu, une pensée…' : tr('Dites quelque chose…')" :aria-label="invite ? invite[0] : 'Votre parole'" />
      <button class="rond-haut" aria-label="Envoyer" :disabled="!mot.trim() || envoi"><Icone nom="envoyer" /></button>
    </form>
  </div>
</template>
