<script>
import Icone from './Icone.vue'
import CarteNuit from './CarteNuit.vue'
import RegleTemps from './RegleTemps.vue'
import { commun } from '../outils.js'
import { distanceKm, direAn } from '../temps.js'
import { ROYAUMES } from '../donnees/royaumes.js'
import { jouerDefi, lireDefi } from '../service.js'

export default {
  mixins: [commun],
  components: { Icone, CarteNuit, RegleTemps },
  inject: ['app'],
  data: () => ({ manches: [], n: 0, an: 1000, marque: null, bouge: false, resultat: null, total: 0, journal: [], libre: false, aide: false, reponses: [], fait: null, note: '' }),
  computed: {
    r() {
      return this.manches[this.n]
    },
    fini() {
      return this.n >= this.manches.length
    },
    mention() {
      const t = this.total
      return t >= 850 ? 'Maître de la parole' : t >= 650 ? 'Voyageur aguerri' : t >= 400 ? 'Bon marcheur' : 'Premier départ'
    },
  },
  async created() {
    // Les cinq royaumes du jour, les mêmes pour tous, sont tirés par le serveur.
    try {
      const d = await lireDefi()
      this.duJour = d.royaumes
      this.fait = d.fait
    } catch {
      this.note = 'Le défi du jour n’est pas arrivé : voici une partie libre.'
    }
    this.tirer(!this.duJour)
  },
  methods: {
    direAn,

    tirer(libre) {
      this.manches = libre
        ? [...ROYAUMES].sort(() => Math.random() - 0.5).slice(0, 5)
        : this.duJour.map((id) => ROYAUMES.find((r) => r.id === id)).filter(Boolean)
      this.libre = libre
      this.n = 0
      this.total = 0
      this.journal = []
      this.reponses = []
      this.preparer()
    },
    preparer() {
      this.an = 1000
      this.marque = null
      this.bouge = false
      this.resultat = null
      this.aide = false
    },
    valider() {
      const km = distanceKm(...this.marque, this.r.lon, this.r.lat),
        ans = this.an < this.r.de ? this.r.de - this.an : this.an > this.r.a ? this.an - this.r.a : 0
      const bord = Math.max(this.r.rx, this.r.ry) * 60,
        lieu = Math.round(Math.max(0, 100 - Math.max(0, km - bord) / 25)),
        temps = Math.round(Math.max(0, 100 - ans / 6))
      this.resultat = { km: Math.round(km / 10) * 10, ans, lieu, temps }
      this.total += lieu + temps
      this.journal.push(lieu + temps)
      this.reponses.push({ lon: this.marque[0], lat: this.marque[1], an: this.an })
    },
    suite() {
      this.n += 1
      if (this.fini) this.noter()
      else this.preparer()
    },
    // Le serveur refait le calcul ; seule la première partie du jour compte.
    async noter() {
      if (this.libre || !this.app.connecte) return
      try {
        const r = await jouerDefi(this.reponses)
        this.total = r.score
        this.app.noterMeilleur(r.meilleur)
        if (!r.compte) this.note = 'Votre première partie du jour est déjà notée : celle-ci était pour le plaisir.'
      } catch (e) {
        this.note = e.message
      }
    },
    async defier() {
      const t = `Codimoi, Où et quand ? ${this.total} sur 1000. ${this.journal.join(' + ')}. À toi ! ${location.origin}/codi-moi/jouer`
      try {
        await navigator.clipboard.writeText(t)
        this.app.annoncer('Défi copié. Collez-le dans un message.')
      } catch (e) {
        this.app.annoncer(t)
      }
    },
  },
}
</script>

<template>
  <section v-if="manches.length" class="ou-quand">
    <template v-if="!fini">
      <header>
        <p class="suivi" :aria-label="'Manche ' + (n + 1) + ' sur 5'"><i v-for="i in 5" :key="i" :class="{ fait: i - 1 < n, ici: i - 1 === n }"></i></p>
        <p class="oq-score">
          <span>{{ libre ? 'Partie libre' : 'Défi du jour' }} · manche {{ n + 1 }}/5</span>
          <b>{{ total }} pts</b>
        </p>
        <p v-if="!libre && fait && n === 0 && !resultat" class="oq-aide-texte">Déjà joué aujourd’hui : {{ fait.score ?? fait }} points.</p>
        <p v-if="!resultat" class="oq-indice">Quel est ce royaume ?</p>
        <h1 tabindex="-1">{{ resultat ? r.nom : r.indice }}</h1>
        <template v-if="!resultat">
          <ol class="oq-etapes">
            <li :class="{ fait: marque }">
              <span>{{ marque ? '✓' : 1 }}</span>
              Touchez la carte
            </li>
            <li :class="{ fait: bouge }">
              <span>{{ bouge ? '✓' : 2 }}</span>
              Réglez l’année, en bas
            </li>
            <li :class="{ fait: marque && bouge }">
              <span>3</span>
              Validez
            </li>
          </ol>
          <button v-if="!aide" type="button" class="oq-aide" @click="aide = true">Un indice ?</button>
          <p v-else class="oq-aide-texte">
            Région :
            <b>{{ r.region }}</b>
          </p>
        </template>
        <div v-else class="bilan" role="status">
          <b>{{ resultat.lieu + resultat.temps }} points</b>
          <p>
            {{ resultat.lieu === 100 ? 'En plein dans la zone.' : resultat.km + ' km à côté.' }}
            {{ resultat.ans ? accorder(resultat.ans, 'an') + ' d’écart.' : 'Bonne époque.' }}
          </p>
          <p>{{ direAn(r.de) }} à {{ direAn(r.a) }}. {{ r.retenir }}</p>
        </div>
        <div class="boutons">
          <button v-if="!resultat" type="button" class="pilule ocre" :disabled="!marque || !bouge" @click="valider">
            {{ !marque ? 'Touchez d’abord la carte' : !bouge ? 'Réglez l’année' : 'Valider ma réponse' }}
          </button>
          <template v-else>
            <button type="button" class="pilule ocre" @click="suite">{{ n < 4 ? 'Manche suivante' : 'Voir mon score' }}</button>
            <button type="button" class="pilule" @click="app.ouvrirRoyaume(r.id)">Lire la fiche</button>
          </template>
        </div>
      </header>
      <CarteNuit :an="an" :vivants="[]" choisi="" :muet="!resultat" :marque="marque" :verite="resultat ? r : null" @viser="marque = $event"></CarteNuit>
      <div class="commande">
        <output>{{ direAn(an) }}</output>
        <RegleTemps v-model="an" :fige="!!resultat" @touche="bouge = true"></RegleTemps>
      </div>
    </template>
    <div v-else class="score">
      <p>{{ libre ? 'Partie libre' : 'Le défi du jour' }}</p>
      <h1 tabindex="-1">{{ total }} sur 1000</h1>
      <p class="grand">{{ mention }}</p>
      <p v-if="note" role="status">{{ note }}</p>
      <p v-else-if="!libre && !app.connecte">
        <button type="button" class="lien" @click="app.connexion()">Connectez-vous</button>
        pour garder vos scores.
      </p>
      <ol>
        <li v-for="(x, i) in journal" :key="i">
          <span>{{ manches[i].nom }}</span>
          <b>{{ x }}</b>
        </li>
      </ol>
      <div class="boutons">
        <button type="button" class="pilule ocre" @click="defier">Défier un proche</button>
        <button type="button" class="pilule" @click="tirer(true)">Une autre partie</button>
      </div>
    </div>
  </section>
</template>
