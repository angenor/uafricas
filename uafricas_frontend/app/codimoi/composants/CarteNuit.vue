<script>
import { commun } from '../outils.js'
import { surCarte, versMonde } from '../temps.js'
import { CARTE_AFRIQUE } from '../donnees/carte.js'

export default {
  mixins: [commun],
  props: { an: Number, vivants: Array, choisi: String, moments: { type: Array, default: () => [] }, muet: Boolean, marque: Array, verite: Object },
  emits: ['choisir', 'moment', 'viser'],
  data: () => ({ CARTE_AFRIQUE }),
  methods: {
    surCarte,
    zone(r) {
      const [x, y] = surCarte(r.lon, r.lat)
      return { cx: x, cy: y, rx: r.rx * 6.2, ry: r.ry * 6.3 }
    },
    viser(e) {
      const p = this.$refs.svg.createSVGPoint()
      p.x = e.clientX
      p.y = e.clientY
      const q = p.matrixTransform(this.$refs.svg.getScreenCTM().inverse())
      this.$emit('viser', versMonde(q.x, q.y))
    },
  },
}
</script>

<template>
  <svg
    ref="svg"
    class="carte-nuit"
    :class="{ muet }"
    viewBox="-12 -10 470 500"
    :role="muet ? 'application' : 'group'"
    :aria-label="muet ? 'Carte de l’Afrique : touchez le lieu' : 'Royaumes vivants en ' + an"
    @click="muet && viser($event)">
    <path class="terre" :d="CARTE_AFRIQUE.d"></path>
    <g
      v-for="r in vivants"
      :key="r.id"
      class="royaume"
      :class="{ ici: choisi === r.id }"
      tabindex="0"
      role="button"
      :aria-label="r.nom"
      :aria-pressed="choisi === r.id"
      @click.stop="$emit('choisir', r)"
      @keydown.enter.prevent="$emit('choisir', r)"
      @keydown.space.prevent="$emit('choisir', r)">
      <title>{{ r.nom }} : touchez pour lire son histoire</title>
      <ellipse v-bind="zone(r)"></ellipse>
      <circle class="onde-royaume" v-bind="{ cx: zone(r).cx, cy: zone(r).cy }" r="7"></circle>
      <circle class="prise" v-bind="{ cx: zone(r).cx, cy: zone(r).cy }" r="15"></circle>
      <circle class="foyer" v-bind="{ cx: zone(r).cx, cy: zone(r).cy }" r="5"></circle>
      <text v-if="choisi !== r.id" class="nom-survol" :x="Math.max(70, Math.min(380, zone(r).cx))" :y="zone(r).cy - 14">{{ r.nom }}</text>
    </g>
    <text
      v-for="r in vivants.filter((x) => x.id === choisi)"
      :key="'t' + r.id"
      class="nom-royaume"
      :x="Math.max(70, Math.min(380, zone(r).cx))"
      :y="zone(r).cy - zone(r).ry - 9">
      {{ r.nom }}
    </text>
    <g
      v-for="m in moments"
      :key="m.nom"
      class="moment"
      tabindex="0"
      role="button"
      :aria-label="m.nom"
      :transform="'translate(' + surCarte(m.lon, m.lat).join(' ') + ')'"
      @click.stop="$emit('moment', m)"
      @keydown.enter.prevent="$emit('moment', m)">
      <circle class="prise" r="15"></circle>
      <path d="M0-9 2.600-2.600 9 0 2.600 2.600 0 9-2.600 2.600-9 0-2.600-2.600z"></path>
    </g>
    <template v-if="verite">
      <line v-if="marque" class="ecart" :x1="surCarte(...marque)[0]" :y1="surCarte(...marque)[1]" :x2="zone(verite).cx" :y2="zone(verite).cy"></line>
      <ellipse class="verite" v-bind="zone(verite)"></ellipse>
    </template>
    <g v-if="marque" class="epingle" :transform="'translate(' + surCarte(...marque).join(' ') + ')'">
      <path d="M0 0c-8-11-11-15-11-21a11 11 0 0 1 22 0c0 6-3 10-11 21z"></path>
      <circle cy="-21" r="4"></circle>
    </g>
  </svg>
</template>
