<script>
import Icone from './Icone.vue'
import { simplifier, nomPays, commun } from '../outils.js'
import { REGIONS } from '../donnees/regions.js'
import { CARTE_AFRIQUE, FORMES, FORMES_NEUTRES } from '../donnees/carte.js'

export default {
  mixins: [commun],
  components: { Icone },
  props: { modelValue: String, comptes: { type: Object, default: () => ({}) } },
  emits: ['update:modelValue'],
  data: () => ({
    q: '',
    region: '',
    REGIONS,
    vue: 'carte',
    CARTE_AFRIQUE,
    FORMES_NEUTRES,
    survol: '',
    bulle: { x: 0, y: 0 },
    encoreBas: true,
    zoom: 1,
    centre: null,
    glisse: null,
    bouge: false,
    plein: false,
  }),
  computed: {
    formes() {
      const nomDe = Object.fromEntries(REGIONS.flatMap((r) => r.pays).map((x) => [x.code.toLowerCase(), x.nom]))
      return Object.entries(FORMES)
        .filter(([k]) => nomDe[k])
        .map(([k, f]) => {
          const nom = nomDe[k],
            n = this.comptes[nom] || 0,
            [x, y, l, h] = f.cadre
          return {
            k,
            nom,
            n,
            d: f.trace,
            cx: x + l / 2,
            cy: y + h / 2,
            ile: ['cv', 'st', 'km', 'mu', 'sc'].includes(k),
            aire: l * h,
            teinte: n >= 5 ? '#C25A1A' : n >= 3 ? '#E8873A' : n >= 1 ? '#F7BE6E' : '#EFE3CC',
          }
        })
    },
    survole() {
      return this.formes.find((f) => f.k === this.survol)
    },
    cadre() {
      const P = { x: 396, y: 349, l: 247, h: 217 },
        l = P.l / this.zoom,
        h = P.h / this.zoom,
        c = this.centre || { x: P.x + P.l / 2, y: P.y + P.h / 2 },
        b = (v, a, z) => Math.min(Math.max(v, a), z)
      return [b(c.x - l / 2, P.x, P.x + P.l - l), b(c.y - h / 2, P.y, P.y + P.h - h), l, h].join(' ')
    },
    ailleurs() {
      return REGIONS.filter((r) => !r.nom.startsWith('Afrique'))
    },
    liste() {
      const q = simplifier(this.q)
      return REGIONS.filter((r) => !this.region || r.nom === this.region)
        .flatMap((r) => r.pays)
        .filter((x) => !q || simplifier(x.nom + ' ' + nomPays(x.nom)).includes(q))
    },
  },
  methods: {
    agrandir(k) {
      this.centre ||= { x: 519.5, y: 457.5 }
      this.zoom = Math.min(6, Math.max(1, this.zoom * k))
      if (this.zoom === 1) this.centre = null
    },
    appui(e) {
      if (this.zoom === 1) return
      const [x, y, l, h] = this.cadre.split(' ').map(Number)
      this.glisse = { x: e.clientX, y: e.clientY, c: { x: x + l / 2, y: y + h / 2 }, k: l / e.currentTarget.clientWidth }
      this.bouge = false
    },
    tirer(e) {
      if (!this.glisse) return
      const dx = e.clientX - this.glisse.x,
        dy = e.clientY - this.glisse.y
      if (Math.hypot(dx, dy) > 5) this.bouge = true
      this.centre = { x: this.glisse.c.x - dx * this.glisse.k, y: this.glisse.c.y - dy * this.glisse.k }
    },
    lacher() {
      setTimeout(() => {
        this.glisse = null
      }, 0)
    },
    toucherPays(nom) {
      if (!this.bouge) this.choisir(nom)
      this.bouge = false
    },
    mesurerBas() {
      const e = this.$refs.ailleurs
      if (e) this.encoreBas = e.scrollTop + e.clientHeight < e.scrollHeight - 12
    },
    descendreBas() {
      this.$refs.ailleurs?.scrollBy({ top: 220, behavior: 'smooth' })
    },
    suivre(e) {
      const r = e.currentTarget.getBoundingClientRect()
      this.bulle = { x: e.clientX - r.left, y: e.clientY - r.top }
    },

    choisir(x) {
      this.$emit('update:modelValue', this.modelValue === x ? '' : x)
    },
    court(n) {
      return n.replace('Afrodescendants : ', 'Afro · ').replace('Diasporas et archives en Europe', 'Europe')
    },
  },
}
</script>

<template>
  <div class="choix-pays">
    <div class="cp-tete">
      <b>Pays</b>
      <span v-if="modelValue" class="cp-choisi">
        {{ nomPays(modelValue) }}
        <button type="button" :aria-label="'Retirer ' + modelValue" @click="choisir(modelValue)"><Icone nom="croix"></Icone></button>
      </span>
      <span class="cp-vues" role="group" aria-label="Affichage">
        <button type="button" :aria-pressed="vue === 'carte'" @click="vue = 'carte'">Carte</button>
        <button type="button" :aria-pressed="vue === 'liste'" @click="vue = 'liste'">Liste</button>
      </span>
      <label v-if="vue === 'liste'" class="cp-cherche">
        <Icone nom="chercher"></Icone>
        <input v-model="q" type="search" placeholder="Chercher un pays" aria-label="Chercher un pays" />
      </label>
    </div>
    <div v-if="vue === 'carte'" class="cp-carte">
      <div class="cp-plan" :class="{ plein }" @keydown.esc="plein = false" @pointermove="suivre" @pointerleave="survol = ''">
        <svg
          :viewBox="cadre"
          preserveAspectRatio="xMidYMid meet"
          role="group"
          aria-label="Carte des pays d’Afrique"
          :class="{ zoome: zoom > 1, saisie: glisse }"
          @pointerdown="appui"
          @pointermove="tirer"
          @pointerup="lacher"
          @pointerleave="lacher">
          <g class="cp-socle" aria-hidden="true"><path v-for="f in formes" :key="f.k" :d="f.d"></path></g>
          <path v-for="(t, i) in FORMES_NEUTRES" :key="'n' + i" :d="t" class="cp-neutre"></path>
          <path
            v-for="f in formes"
            :key="f.k"
            :d="f.d"
            class="cp-forme"
            :class="{ choisi: modelValue === f.nom, survole: survol === f.k }"
            :fill="modelValue === f.nom ? '#187A18' : f.teinte"
            tabindex="0"
            role="button"
            :aria-label="nomPays(f.nom) + (f.n ? ', ' + f.n + ' souvenirs' : '')"
            @click="toucherPays(f.nom)"
            @keydown.enter="choisir(f.nom)"
            @pointerenter="survol = f.k"
            @focus="survol = f.k"></path>
          <circle
            v-for="f in formes.filter((f) => f.ile)"
            :key="'i' + f.k"
            :cx="f.cx"
            :cy="f.cy"
            :r="3.6 / Math.sqrt(zoom)"
            class="cp-ile"
            :class="{ choisi: modelValue === f.nom }"
            :style="{ fill: modelValue === f.nom ? '#187A18' : f.teinte }"
            @click="choisir(f.nom)"
            @pointerenter="survol = f.k"></circle>
          <g v-for="f in formes.filter((f) => f.n && f.aire > 40)" :key="'b' + f.k" class="cp-nb" aria-hidden="true">
            <circle :cx="f.cx" :cy="f.cy" :r="3.4 / Math.sqrt(zoom)"></circle>
            <text :x="f.cx" :y="f.cy + 1.25 / Math.sqrt(zoom)" :style="{ fontSize: 3.6 / Math.sqrt(zoom) + 'px' }">{{ f.n }}</text>
          </g>
        </svg>
        <div v-if="survole" class="cp-bulle" :style="{ left: bulle.x + 'px', top: bulle.y + 'px' }">
          <img :src="'/codimoi/drapeaux/' + survole.k + '.webp'" alt="" width="20" height="14" />
          <b>{{ nomPays(survole.nom) }}</b>
          <span>{{ survole.n ? survole.n + (survole.n > 1 ? ' souvenirs' : ' souvenir') : 'Aucun souvenir encore' }}</span>
        </div>
        <div class="cp-zoom" role="group" aria-label="Zoom">
          <button type="button" aria-label="Agrandir la carte" @click="agrandir(1.6)">+</button>
          <button type="button" aria-label="Réduire la carte" :disabled="zoom === 1" @click="agrandir(1 / 1.6)">−</button>
          <button
            type="button"
            class="cp-plein"
            :aria-label="plein ? 'Revenir à la page' : 'Carte en grand'"
            :title="plein ? 'Revenir' : 'Carte en grand'"
            @click="plein = !plein; zoom = 1; centre = null">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path v-if="!plein" d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"></path>
              <path v-else d="M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5"></path>
            </svg>
          </button>
        </div>
        <p v-if="plein" class="cp-plein-titre">Touchez un pays · Échap ou ⤡ pour revenir</p>
        <p class="cp-legende" aria-hidden="true">
          <i style="background: #efe3cc"></i>
          0
          <i style="background: #f7be6e"></i>
          1–2
          <i style="background: #e8873a"></i>
          3–4
          <i style="background: #c25a1a"></i>
          5 et +
          <i style="background: #187a18"></i>
          Choisi
        </p>
      </div>
      <div class="cp-cote">
        <div ref="ailleurs" class="cp-ailleurs" @scroll.passive="mesurerBas">
          <div v-for="r in ailleurs" :key="r.nom">
            <p>{{ court(r.nom) }}</p>
            <div>
              <button v-for="x in r.pays" :key="x.code" type="button" :aria-pressed="modelValue === x.nom" @click="choisir(x.nom)">
                <img :src="'/codimoi/drapeaux/' + x.code.toLowerCase() + '.webp'" alt="" width="20" height="14" />
                {{ nomPays(x.nom) }}
                <small v-if="comptes[x.nom]">{{ comptes[x.nom] }}</small>
              </button>
            </div>
          </div>
        </div>
        <button v-if="encoreBas" type="button" class="plus-pays" @click="descendreBas">
          <span aria-hidden="true">↓</span>
          Plus de pays
        </button>
      </div>
    </div>
    <template v-else>
      <div class="cp-regions" role="group" aria-label="Choisir une région">
        <button type="button" :aria-pressed="!region" @click="region = ''">Tous</button>
        <button v-for="r in REGIONS" :key="r.nom" type="button" :aria-pressed="region === r.nom" @click="region = region === r.nom ? '' : r.nom">
          {{ court(r.nom) }}
        </button>
      </div>
      <div class="cp-grille">
        <button v-for="x in liste" :key="x.code" type="button" :aria-pressed="modelValue === x.nom" @click="choisir(x.nom)">
          <img :src="'/codimoi/drapeaux/' + x.code.toLowerCase() + '.webp'" alt="" loading="lazy" width="30" height="20" />
          <span>{{ nomPays(x.nom) }}</span>
          <small v-if="comptes[x.nom]">{{ comptes[x.nom] }}</small>
        </button>
        <p v-if="!liste.length" class="cp-vide">Aucun pays à ce nom.</p>
      </div>
    </template>
  </div>
</template>
