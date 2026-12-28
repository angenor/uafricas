<script>
import { FONDS, NIVEAUX } from '../donnees/interface.js'
import { RUBRIQUES } from '../donnees/rubriques.js'
import { commun, simplifier } from '../outils.js'
import { lireSouvenirs, lireStats } from '../service.js'
import CarteFonds from '../composants/CarteFonds.vue'
import ChoixCategorie from '../composants/ChoixCategorie.vue'
import ChoixPays from '../composants/ChoixPays.vue'
import ChoixPuces from '../composants/ChoixPuces.vue'
import Icone from '../composants/Icone.vue'
import Illus from '../composants/Illus.vue'

const VIDE = { fonds: '', rubrique: '', sujet: '', pays: '', preuve: '' }
const PREUVES = { identifier: 'quiz', publiee: 'contribuer', documentee: 'ardoise', source: 'coffre' }

export default {
  components: { CarteFonds, ChoixCategorie, ChoixPays, ChoixPuces, Icone, Illus },
  mixins: [commun],
  inject: ['app'],
  data: () => ({
    FONDS, RUBRIQUES, f: { ...VIDE }, liste: [], total: 0, suite: 0, avant: '', enCours: false, prete: false, erreur: '', comptes: {}, ouverte: '',
    preuves: Object.entries(NIVEAUX).map(([v, n]) => ({ v, nom: n.nom, illus: PREUVES[v] || 'couronne' })),
    nbSujets: RUBRIQUES.reduce((s, r) => s + r.sujets.length, 0),
  }),
  computed: {
    q() { return String(this.app.requete.q || '') },
    actif() { return this.q || Object.values(this.f).some(Boolean) },
    tuiles() {
      const l = RUBRIQUES.filter((r) => simplifier(r.nom + ' ' + r.sujets.join(' ')).includes(simplifier(this.q)))
      return l.length ? l : RUBRIQUES
    },
    rub() { return this.rubriqueDe(this.ouverte) },
  },
  watch: {
    q: 'chercher',
    f: { deep: true, handler: 'chercher' },
    'f.rubrique': 'compter',
    'f.sujet': 'compter',
  },
  created() { this.chercher(); this.compter() },
  methods: {
    chercher() {
      this.tour = (this.tour || 0) + 1
      Object.assign(this, { liste: [], suite: 0, avant: '', prete: false, enCours: false })
      this.plus()
    },
    async plus() {
      if (this.enCours || this.suite === null) return
      this.enCours = true
      this.erreur = ''
      const tour = this.tour
      try {
        const r = await lireSouvenirs({ ...this.f, q: this.q, avant: this.avant, decalage: this.suite, limite: 24 })
        if (tour !== this.tour) return
        this.liste.push(...r.souvenirs)
        Object.assign(this, { total: r.total, suite: r.suite, avant: r.avant })
      }
      catch (e) { this.erreur = e.message }
      this.enCours = false
      this.prete = true
    },
    compter() { lireStats({ rubrique: this.f.rubrique, sujet: this.f.sujet }).then((s) => { this.comptes = s.pays }).catch(() => {}) },
    effacer() { this.f = { ...VIDE }; if (this.q) this.app.aller('bibliotheque') },
    voir() { this.$refs.rayon.scrollIntoView({ behavior: 'smooth', block: 'start' }) },
  },
}
</script>

<template>
  <div class="largeur bibliotheque">
    <header class="biblio-tete">
      <div><p v-if="app.stats" class="biblio-compte"><b>{{ app.stats.publications }}</b> souvenirs partagés</p><h1 tabindex="-1">Tous les souvenirs</h1><p>Photos, documents, sons, contes et proverbes, par sujet, par lieu et par époque.</p></div>
      <NuxtLink class="biblio-frise" :to="app.vers('temps')"><Illus nom="cite" /><span><b>La frise et la carte</b><small>Voyager dans le temps</small></span><Icone nom="suite" /></NuxtLink>
    </header>
    <div class="fonds" role="group" aria-label="Type de contenu"><button v-for="x in FONDS" :key="x.id" type="button" :aria-pressed="f.fonds === x.id" @click="f.fonds = f.fonds === x.id ? '' : x.id"><Illus :nom="x.illus" /><b>{{ x.nom }}</b><span>{{ app.stats?.fonds?.[x.id] ?? '' }}</span></button></div>
    <div class="choix">
      <div class="filtres-biblio">
        <ChoixCategorie v-model="f.rubrique" v-model:sujet="f.sujet" :comptes="app.stats?.rubriques || {}" tous="Toutes les catégories" titre="D’abord, une catégorie ?" class="cat-biblio-haut" />
        <ChoixPays v-model="f.pays" :comptes="comptes" />
        <div class="filtres-duo"><ChoixPuces v-model="f.preuve" titre="Preuve" tous="Toutes" :options="preuves" /></div>
      </div>
      <p v-if="actif && prete" role="status"><b>{{ accorder(total, 'résultat') }}</b><template v-if="q"> pour « {{ q }} »</template><button type="button" class="lien petit" @click="effacer">Effacer</button></p>
    </div>
    <button v-if="total" type="button" class="vers-resultats" @click="voir"><span aria-hidden="true">↓</span>{{ total > 1 ? 'Voir les ' + total + ' souvenirs' : 'Voir le souvenir' }}</button>
    <div ref="rayon" class="rayon"><CarteFonds v-for="p in liste" :key="p.id" :p="p" /></div>
    <p v-if="erreur" class="bloc rien" role="alert">{{ erreur }} <button type="button" class="pilule" @click="plus">Réessayer</button></p>
    <button v-else-if="suite" type="button" class="bouton contour suite" :disabled="enCours" @click="plus">{{ enCours ? 'Un instant…' : 'En voir plus' }}</button>
    <div v-if="prete && !erreur && !liste.length" class="bloc rien"><Illus nom="carte" /><p class="serif">Rien de ce côté pour l’instant.</p><button type="button" class="bouton plein" @click="app.composer()">Ajouter un souvenir</button></div>

    <header><h2 class="grand-titre">De quoi voulez-vous garder la mémoire ?</h2><p>{{ RUBRIQUES.length }} rubriques, {{ nbSujets }} sujets. Touchez un sujet : la publication s’ouvre déjà classée.</p></header>
    <div class="tuiles">
      <button v-for="r in tuiles" :key="r.id" type="button" :style="{ '--p': r.couleur }" :aria-expanded="ouverte === r.id" @click="ouverte = ouverte === r.id ? '' : r.id"><Illus :nom="r.illus" /><b>{{ tr(r.nom) }}</b><span>{{ accorder(r.sujets.length, 'sujet') }}</span></button>
      <section v-if="rub" class="sujets" :style="{ '--p': rub.couleur, order: -1 }"><Illus :nom="rub.illus" /><div><h3>{{ tr(rub.nom) }}</h3><p>{{ rub.question }}</p><div><button v-for="s in rub.sujets" :key="s" type="button" @click="app.composer({ rubrique: rub.id, sujet: s })">{{ s }}</button></div></div><button type="button" class="rond-haut" aria-label="Fermer" @click="ouverte = ''"><Icone nom="croix" /></button></section>
    </div>
  </div>
</template>
