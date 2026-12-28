<script>
import { commun } from '../outils.js'
import { ajouterRegard, marquer, modifier, retirer } from '../service.js'
import Icone from './Icone.vue'
import Illus from './Illus.vue'
import Portrait from './Portrait.vue'
import Rives from './Rives.vue'

/** D'où vient un souvenir gardé hors d'Afrique, et ce que les personnes concernées en disent. */
export default {
  components: { Icone, Illus, Portrait, Rives },
  mixins: [commun],
  props: { p: Object },
  inject: ['app'],
  data: () => ({ ouvert: false, regard: '' }),
  methods: {
    async reconnaitre() {
      const p = this.p
      const oui = !p.jeMeReconnais
      if ((await this.app.essayer(() => marquer(p.id, 'reconnu', oui))) === undefined) return
      p.jeMeReconnais = oui
      p.reconnus += oui ? 1 : -1
      this.app.annoncer(oui ? 'Merci. L’auteur est prévenu : il pourra vous écrire en privé.' : 'C’est retiré.')
    },
    async rendu() {
      if (await this.app.essayer(() => modifier(this.p.id, { rendu: true }))) this.app.annoncer('Bravo. Le souvenir est marqué comme rendu.')
    },
    async ajouter() {
      const texte = this.regard.trim()
      if (!texte) return
      const r = await this.app.essayer(() => ajouterRegard(this.p.id, texte))
      if (!r) return
      this.p.regards.push({ id: r.id, texte, qui: 'moi' })
      this.regard = ''
      this.app.annoncer('Merci. Votre regard est ajouté sous le souvenir.')
    },
    async oter(g) {
      if ((await this.app.essayer(() => retirer('regards', g.id))) !== undefined) this.cacher(g)
    },
    cacher(g) { this.p.regards = this.p.regards.filter((x) => x.id !== g.id) },
  },
}
</script>

<template>
  <div class="provenance" :class="{ rendu: p.rendu }">
    <div class="prov-ligne">
      <span class="prov-ic"><Illus :nom="p.rendu ? 'alliance' : p.provenance === 'archive' ? 'coffre' : 'passeport'" /></span>
      <p>
        <b>{{ p.provenance === 'archive' ? 'Archive publique' : 'Hérité en Occident' }}</b>
        <span>{{ p.detenteur || 'Provenance à préciser' }}</span>
      </p>
      <em v-if="p.rendu" class="prov-etat ok">Rendu</em>
      <em v-else-if="p.rendre" class="prov-etat">À rendre</em>
    </div>
    <Rives :p="p" class="prov-rives"><small>Regard d’époque</small></Rives>
    <div class="prov-actions">
      <button v-if="p.qui !== 'moi'" type="button" :aria-pressed="!!p.jeMeReconnais" @click="reconnaitre">
        <Icone :nom="p.jeMeReconnais ? 'coche' : 'drapeau'" />Je me reconnais<i v-if="p.reconnus">{{ p.reconnus }}</i>
      </button>
      <button v-else-if="p.rendre && !p.rendu" type="button" @click="rendu"><Icone nom="coche" />J’ai rendu ce souvenir</button>
      <button type="button" :aria-expanded="ouvert" @click="ouvert = !ouvert">
        <Icone nom="plume" />Regard des concernés<i v-if="p.regards.length">{{ p.regards.length }}</i>
      </button>
    </div>
    <div v-if="ouvert" class="regards">
      <p v-for="g in p.regards" :key="g.id">
        <Portrait :qui="g.qui" />
        <span><b>{{ membre(g.qui).nom }}</b>{{ g.texte }}</span>
        <button v-if="g.qui === 'moi'" type="button" class="signal" aria-label="Retirer mon regard" title="Retirer" @click="oter(g)"><Icone nom="croix" /></button>
        <button v-else type="button" class="signal" aria-label="Signaler ce regard" title="Signaler" @click="app.demanderSignalement('regard', g.id, () => cacher(g))"><Icone nom="drapeau" /></button>
      </p>
      <form @submit.prevent="ajouter">
        <input v-model="regard" type="text" maxlength="400" placeholder="Ce que cette image ne dit pas, vu de chez nous…" aria-label="Le regard des concernés" />
        <button type="submit" class="pilule ocre" :disabled="!regard.trim()">Ajouter</button>
      </form>
    </div>
  </div>
</template>
