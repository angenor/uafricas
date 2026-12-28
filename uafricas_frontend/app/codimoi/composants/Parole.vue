<script>
import { commun } from '../outils.js'
import { aimerParole, retirer } from '../service.js'
import Animal from './Animal.vue'
import Icone from './Icone.vue'
import Portrait from './Portrait.vue'

/** Une parole ou une réponse, avec ses gestes. */
export default {
  components: { Animal, Icone, Portrait },
  mixins: [commun],
  props: { c: Object, reponse: Boolean },
  emits: ['repondre', 'retiree'],
  inject: ['app'],
  methods: {
    async aimer() {
      const r = await this.app.essayer(() => aimerParole(this.c.id, !this.c.moi))
      if (r) Object.assign(this.c, { n: r.n, moi: r.aime })
    },
    async oter() {
      if ((await this.app.essayer(() => retirer('paroles', this.c.id))) !== undefined) this.$emit('retiree')
    },
  },
}
</script>

<template>
  <div class="echo" :class="{ reponse }">
    <Portrait :qui="c.qui" />
    <p v-if="c.masque" class="masquee"><Icone nom="drapeau" />Parole masquée : l’équipe la vérifie.</p>
    <p v-else>
      <b>{{ membre(c.qui).nom }}</b>
      <span v-if="c.r" class="apport" :style="{ '--c': reaction(c.r)?.couleur }">{{ c.r === 'cheznous' ? 'Chez nous aussi' : 'Reconnaît' }}</span>
      {{ c.t }}
    </p>
    <div v-if="!c.masque" class="echo-actions">
      <button type="button" class="aime" :aria-label="'J’aime cette parole, ' + (c.n || 0)" :aria-pressed="!!c.moi" @click="aimer"><Animal nom="jaime" />{{ c.n || '' }}</button>
      <button type="button" class="repondre" @click="$emit('repondre')"><Icone nom="message" />Répondre<i v-if="c.reponses?.length">{{ c.reponses.length }}</i></button>
      <button v-if="c.qui === 'moi'" type="button" class="signal" aria-label="Retirer ma parole" title="Retirer" @click="oter"><Icone nom="croix" /></button>
      <button v-else type="button" class="signal" aria-label="Signaler cette parole" title="Signaler" @click="app.demanderSignalement('parole', c.id, () => { c.masque = true })"><Icone nom="drapeau" /></button>
    </div>
  </div>
</template>
