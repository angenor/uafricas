<script>
import Icone from './Icone.vue'
import Illus from './Illus.vue'
import Animal from './Animal.vue'
import CarteNuit from './CarteNuit.vue'
import RegleTemps from './RegleTemps.vue'
import { simplifier, commun } from '../outils.js'
import { position, anneeA, direAn, direSiecle, GRADUATIONS } from '../temps.js'
import { ROYAUMES, MOMENTS } from '../donnees/royaumes.js'
import { direRoyaume, lireRoyaumes, noterRoyaume, retirer } from '../service.js'
import Portrait from './Portrait.vue'

export default {
  mixins: [commun],
  components: { Icone, Illus, Animal, CarteNuit, RegleTemps, Portrait },
  props: { depart: String },
  inject: ['app'],
  data: () => ({
    encore: false,
    dejaTouche: false,
    ROYAUMES,
    MOMENTS,
    GRADUATIONS,
    avis: Object.fromEntries(ROYAUMES.map((r) => [r.id, { jaime: 0, moi: null, mots: [], ouvert: false }])),
    motRoyaume: '',
    an: 1324,
    choisi: 'mali',
    moment: null,
    region: '',
    quete: '',
    enMarche: false,
  }),
  computed: {
    regions() {
      return [...new Set(ROYAUMES.map((r) => r.region))].sort((a, b) => a.localeCompare(b, 'fr'))
    },
    vivants() {
      return ROYAUMES.filter((r) => r.de <= this.an && r.a >= this.an && (!this.region || r.region === this.region))
    },
    fiche() {
      return ROYAUMES.find((r) => r.id === this.choisi)
    },
    voisins() {
      const r = this.fiche
      return r ? ROYAUMES.filter((x) => x !== r && x.de <= this.an && x.a >= this.an).slice(0, 5) : []
    },
    proches() {
      const f = this.an < 0 ? 180 : 12
      return MOMENTS.filter((m) => Math.abs(m.an - this.an) <= f)
    },
    trouves() {
      const q = simplifier(this.quete)
      return q ? ROYAUMES.filter((r) => simplifier([r.nom, r.capitale, r.retenir, ...r.pays].join(' ')).includes(q)) : []
    },
    lignes() {
      return ROYAUMES.filter((r) => !this.region || r.region === this.region)
    },
  },
  created() {
    const r = ROYAUMES.find((x) => x.id === this.depart)
    if (r) this.choisir(r)
    lireRoyaumes()
      .then(({ avis, mots }) => {
        for (const [id, a] of Object.entries(avis)) if (this.avis[id]) Object.assign(this.avis[id], a)
        for (const m of mots) this.avis[m.royaume]?.mots.push(m)
      })
      .catch(() => {})
  },
  unmounted() {
    clearInterval(this.horloge)
  },
  mounted() {
    this.mesurer()
  },
  updated() {
    this.$nextTick(this.mesurer)
  },
  methods: {
    /** Un royaume demandé par l’adresse pendant que l’écran est ouvert. */
    recevoir(id) {
      const r = ROYAUMES.find((x) => x.id === id)
      if (r) this.choisir(r)
    },
    mesurer() {
      const c = Array.isArray(this.$refs.carnet) ? this.$refs.carnet[0] : this.$refs.carnet
      const e = !!c && c.scrollTop + c.clientHeight < c.scrollHeight - 40
      if (e !== this.encore) this.encore = e
    },
    descendre() {
      const c = Array.isArray(this.$refs.carnet) ? this.$refs.carnet[0] : this.$refs.carnet
      if (c) c.scrollBy({ top: c.clientHeight * 0.7, behavior: 'smooth' })
    },
    position,
    direAn,
    direSiecle,

    anneeA,
    /** L'initiale du royaume, sans « Empire du », « Royaume de »… */
    sigle(r) {
      return r.nom
        .replace(/^(Empire|Royaume|Cités?|Califat|Confédération|Sultanat|Pays)\s+(du\s+|de la\s+|des\s+|de l’|d’|de\s+)?/i, '')
        .charAt(0)
        .toUpperCase()
    },
    couleurRegion() {
      return '#A74916'
    },
    // « Je n'aime pas » n'est jamais compté en public : il ouvre la correction.
    async noter(r, x) {
      const a = this.avis[r.id]
      const choix = a.moi === x ? null : x
      if ((await this.app.essayer(() => noterRoyaume(r.id, choix))) === undefined) return
      a.jaime += (choix === 'jaime') - (a.moi === 'jaime')
      a.moi = choix
      if (choix === 'pasaime') a.ouvert = true
      this.app.annoncer(!choix ? 'Avis retiré.' : x === 'jaime' ? 'Vous aimez cette fiche.' : 'Avis privé enregistré.')
    },
    adresse: (r) => `${location.origin}/codi-moi/temps?royaume=${r.id}`,
    partager(r) {
      const t = r.nom + ' : ' + r.retenir
      if (navigator.share) navigator.share({ title: r.nom, text: t, url: this.adresse(r) }).catch(() => {})
      else {
        navigator.clipboard?.writeText(t + ' ' + this.adresse(r))
        this.app.annoncer('Lien copié : collez-le où vous voulez.')
      }
    },
    async dire(r) {
      const m = this.motRoyaume.trim()
      if (!m) return
      const mot = await this.app.essayer(() => direRoyaume(r.id, m))
      if (!mot) return
      this.avis[r.id].mots.push(mot)
      this.motRoyaume = ''
      this.app.annoncer('Merci : votre parole est publiée sous la fiche.')
    },
    oublierMot(r, m) {
      this.avis[r.id].mots = this.avis[r.id].mots.filter((x) => x !== m)
    },
    async oter(r, m) {
      if ((await this.app.essayer(() => retirer('royaumes/mots', m.id))) !== undefined) this.avis[r.id].mots = this.avis[r.id].mots.filter((x) => x !== m)
    },
    defiler(n) {
      this.$refs.piste?.scrollBy({ left: n * 440, behavior: 'smooth' })
    },
    voir(r) {
      if (!(r.de <= this.an && r.a >= this.an)) this.an = Math.round((r.de + r.a) / 2)
      this.choisir(r)
      this.$nextTick(() => document.querySelector('.nuit-temps')?.scrollIntoView({ behavior: 'smooth', block: 'start' }))
    },
    choisir(r) {
      this.arreter()
      this.moment = null
      this.choisi = r.id
      this.quete = ''
      if (this.an < r.de || this.an > r.a) this.an = Math.round(r.de + (r.a - r.de) * 0.4)
    },
    aller(m) {
      this.arreter()
      this.moment = m
      this.choisi = ''
      this.an = Math.max(-3100, m.an)
    },
    glisser() {
      this.moment = null
      if (this.fiche && (this.an < this.fiche.de || this.an > this.fiche.a)) this.choisi = ''
    },
    marcher() {
      if (this.enMarche) {
        this.arreter()
        return
      }
      this.enMarche = true
      let x = this.an > 1990 ? 0 : position(this.an)
      this.horloge = setInterval(() => {
        x += 0.12
        if (x >= 100) {
          this.arreter()
          x = 100
        }
        this.an = anneeA(x)
        this.glisser()
      }, 50)
    },
    arreter() {
      clearInterval(this.horloge)
      this.enMarche = false
    },
  },
}
</script>

<template>
  <div class="voyage">
    <header class="largeur bandeau-page">
      <div class="bandeau-txt">
        <p class="biblio-compte">
          <b>{{ ROYAUMES.length }}</b>
          royaumes et empires
        </p>
        <h1 tabindex="-1">Temps et lieux</h1>
        <p>Glissez dans le temps : qui vivait où, et quand ?</p>
      </div>
      <label class="quete">
        <Icone nom="chercher"></Icone>
        <input v-model="quete" type="search" placeholder="Un royaume, une ville, un pays" aria-label="Chercher un royaume" />
        <span v-if="quete" class="trouvailles">
          <button v-for="r in trouves.slice(0, 6)" :key="r.id" type="button" @click="choisir(r)">
            <b>{{ r.nom }}</b>
            {{ direAn(r.de) }} à {{ direAn(r.a) }}
          </button>
          <em v-if="!trouves.length">Rien à ce nom. Vous en connaissez l’histoire ?</em>
        </span>
      </label>
      <button type="button" class="pilule ocre" @click="app.jouer('carte')">Jouer : Où et quand ?</button>
    </header>
    <section class="nuit-temps largeur">
      <div class="ecran-carte">
        <p class="annee" aria-live="off">
          <b>{{ an < 0 ? -an : an || 1 }}</b>
          <span>{{ direSiecle(an) }}</span>
        </p>
        <CarteNuit
          :an="an"
          :vivants="vivants"
          :choisi="choisi"
          :moments="proches.filter((m) => m.lon !== undefined)"
          @choisir="(r) => { dejaTouche = true; choisir(r) }"
          @moment="(m) => { dejaTouche = true; aller(m) }"></CarteNuit>
        <p v-if="!dejaTouche && vivants.length" class="astuce-carte" aria-hidden="true">
          <span class="doigt"><i></i></span>
          Touchez un point lumineux : son histoire s’ouvre
        </p>
        <article ref="carnet" class="carnet" :key="choisi || (moment && moment.nom) || 'liste'" @scroll.passive="mesurer">
          <template v-if="moment">
            <p class="dates">
              {{ direAn(moment.an) }}
              <template v-if="moment.ailleurs">, {{ moment.ailleurs }}</template>
            </p>
            <h2>{{ moment.nom }}</h2>
            <p class="grand">{{ moment.texte }}</p>
            <a :href="moment.source[1]" target="_blank" rel="noopener">{{ moment.source[0] }}</a>
            <button type="button" class="pilule" @click="moment = null">Voir les royaumes de l’époque</button>
          </template>
          <template v-else-if="fiche">
            <header class="carnet-tete" :style="{ '--c': couleurRegion(fiche.region) }">
              <button type="button" class="retour-liste" aria-label="Revenir à la liste des royaumes" title="Retour" @click="choisi = ''">
                <Icone nom="retour"></Icone>
              </button>
              <span class="carnet-region">
                <i class="pastille"></i>
                {{ fiche.region }}
              </span>
              <span class="carnet-dates">{{ direAn(fiche.de) }} – {{ direAn(fiche.a) }}</span>
              <button type="button" class="rond-haut fermer" aria-label="Fermer la fiche" @click="choisi = ''"><Icone nom="croix"></Icone></button>
            </header>
            <div class="carnet-une" :style="{ '--c': couleurRegion(fiche.region) }">
              <Illus nom="couronne" class="filigrane"></Illus>
              <h2>{{ fiche.nom }}</h2>
              <p class="carnet-accroche">{{ fiche.retenir }}</p>
            </div>
            <div class="carnet-infos">
              <div class="info-capitale">
                <span class="ic-info"><Illus nom="couronne"></Illus></span>
                <span>
                  <small>Capitale</small>
                  <b>{{ fiche.capitale }}</b>
                </span>
              </div>
              <div class="info-pays">
                <span class="ic-info"><Illus nom="carte"></Illus></span>
                <span>
                  <small>Aujourd’hui · {{ fiche.pays.length > 1 ? fiche.pays.length + ' pays' : '1 pays' }}</small>
                  <span class="pays-puces">
                    <button v-for="p in fiche.pays" :key="p" type="button" :title="'Voir les souvenirs : ' + nomPays(p)" @click="app.voirPays(p)">
                      <img v-if="drapeau(p)" :src="drapeau(p)" alt="" width="20" height="14" />
                      {{ nomPays(p) }}
                    </button>
                  </span>
                </span>
              </div>
            </div>
            <p v-if="fiche.attention" class="attention-fiche">{{ fiche.attention }}</p>
            <div class="carnet-fait">
              <b class="fait-titre">
                <Illus nom="veillee"></Illus>
                L’histoire en bref
              </b>
              <p>{{ fiche.fait }}</p>
            </div>
            <div class="debat">
              <span class="ic-info"><Illus nom="palabre"></Illus></span>
              <p>
                <b>Ce qui est discuté</b>
                {{ fiche.debat }}
                <a :href="fiche.source[1]" target="_blank" rel="noopener" class="source-debat">
                  <span v-if="fiche.officiel" class="officiel">Source officielle</span>
                  {{ fiche.source[0] }}
                </a>
                <a v-if="fiche.aussi" :href="fiche.aussi[1]" target="_blank" rel="noopener" class="source-debat aussi">Pour aller plus loin : {{ fiche.aussi[0] }}</a>
              </p>
            </div>
            <div v-if="voisins.length" class="meme-temps">
              <b>Au même moment</b>
              <span>
                <button v-for="v in voisins" :key="v.id" type="button" :style="{ '--c': couleurRegion(v.region) }" @click="choisir(v)">
                  <i class="pastille"></i>
                  {{ v.nom }}
                </button>
              </span>
            </div>
            <div class="avis-royaume">
              <div class="avis-barre">
                <button type="button" :class="{ fait: avis[fiche.id].moi === 'jaime' }" :aria-pressed="avis[fiche.id].moi === 'jaime'" @click="noter(fiche, 'jaime')">
                  <Animal nom="jaime"></Animal>
                  <span>J’aime</span>
                  <b v-if="avis[fiche.id].jaime">{{ avis[fiche.id].jaime }}</b>
                </button>
                <button
                  type="button"
                  :class="{ fait: avis[fiche.id].moi === 'pasaime' }"
                  :aria-pressed="avis[fiche.id].moi === 'pasaime'"
                  title="Reste privé"
                  @click="noter(fiche, 'pasaime')">
                  <Animal nom="pasaime"></Animal>
                  <span>Je n’aime pas</span>
                </button>
                <button type="button" @click="partager(fiche)">
                  <Icone nom="envoyer"></Icone>
                  <span>Partager</span>
                </button>
                <button
                  type="button"
                  :aria-expanded="avis[fiche.id].ouvert"
                  @click="avis[fiche.id].ouvert = !avis[fiche.id].ouvert; $nextTick(() => $el.querySelector('.avis-mots input')?.focus())">
                  <Icone nom="message"></Icone>
                  <span>Commenter</span>
                  <b v-if="avis[fiche.id].mots.length">{{ avis[fiche.id].mots.length }}</b>
                </button>
              </div>
              <p v-if="avis[fiche.id].moi === 'pasaime'" class="avis-prive">Votre « je n’aime pas » reste privé. Dites-nous pourquoi : la fiche sera corrigée.</p>
              <div v-if="avis[fiche.id].ouvert || avis[fiche.id].mots.length" class="avis-mots">
                <div v-for="m in avis[fiche.id].mots" :key="m.id" class="mot-royaume">
                  <Portrait :qui="m.qui" />
                  <p>
                    <b>{{ membre(m.qui).nom }}</b>
                    <small>{{ quand(m.date) }}</small>
                    {{ m.t }}
                  </p>
                  <button v-if="m.qui === 'moi'" type="button" class="signal" aria-label="Retirer mon commentaire" title="Retirer" @click="oter(fiche, m)"><Icone nom="croix" /></button>
                  <button v-else type="button" class="signal" aria-label="Signaler cette parole" title="Signaler" @click="app.demanderSignalement('royaume', m.id, () => oublierMot(fiche, m))">
                    <Icone nom="drapeau" />
                  </button>
                </div>
                <form @submit.prevent="dire(fiche)">
                  <input v-model="motRoyaume" type="text" maxlength="400" placeholder="Ce que vous savez de ce royaume…" aria-label="Votre commentaire" />
                  <button class="rond-haut" aria-label="Envoyer" :disabled="!motRoyaume.trim()"><Icone nom="envoyer"></Icone></button>
                </form>
              </div>
            </div>
            <footer class="carnet-pied">
              <button v-if="encore" type="button" class="plus-bas" @click="descendre">
                <span aria-hidden="true">↓</span>
                Lire la suite
              </button>
              <button type="button" class="pilule ocre" @click="app.raconterRoyaume(fiche)">
                <Icone nom="plume"></Icone>
                Raconter ce que je sais
              </button>
              <a :href="fiche.source[1]" target="_blank" rel="noopener" class="source-carnet">
                <small>{{ fiche.officiel ? 'Source officielle' : 'Source' }}</small>
                {{ fiche.source[0] }}
              </a>
            </footer>
          </template>
          <template v-else>
            <header class="carnet-tete">
              <span class="carnet-dates">{{ direAn(an) }}</span>
              <span class="carnet-region">{{ vivants.length ? accorder(vivants.length, 'royaume') + ' en vie' : 'Aucun royaume' }}</span>
            </header>
            <h2 class="titre-liste">Sur la carte</h2>
            <p class="aide-liste">Touchez un royaume pour ouvrir sa fiche.</p>
            <ul v-if="vivants.length" class="liste-royaumes">
              <li v-for="(r, i) in vivants" :key="r.id" :style="{ '--i': i }">
                <button type="button" @click="choisir(r)">
                  <span class="num-royaume">{{ i + 1 }}</span>
                  <span class="txt-royaume">
                    <b>{{ r.nom }}</b>
                    <small>{{ r.retenir }}</small>
                  </span>
                  <Icone nom="suite" class="chevron"></Icone>
                </button>
              </li>
            </ul>
            <p v-else>Cette carte ne montre pas tout : des peuples vivaient partout, avec ou sans roi. Avancez dans le temps, ou ajoutez ce qui manque.</p>
          </template>
        </article>
      </div>
      <div class="commande">
        <button type="button" class="jouer-temps" :aria-label="enMarche ? 'Arrêter le temps' : 'Faire défiler le temps'" @click="marcher">
          <Icone :nom="enMarche ? 'pause' : 'jouer'"></Icone>
        </button>
        <RegleTemps
          v-model="an"
          :reperes="MOMENTS"
          @touche="arreter(); glisser()"></RegleTemps>
      </div>
      <button type="button" class="vers-frise" @click="$el.querySelector('.riviere')?.scrollIntoView({ behavior: 'smooth', block: 'start' })">
        <span aria-hidden="true">↓</span>
        Plus bas : la frise des {{ ROYAUMES.length }} royaumes
      </button>
    </section>
    <section class="largeur riviere">
      <header class="riv-tete">
        <div>
          <p class="surtitre">Frise des royaumes</p>
          <h2>Qui vivait en même temps que qui ?</h2>
        </div>
        <p class="an-bulle">
          <b>{{ direAn(an) }}</b>
          {{ accorder(lignes.filter((r) => r.de <= an && r.a >= an).length, 'royaume') }} en vie
        </p>
      </header>
      <div class="pays-regions" role="group" aria-label="Choisir une région">
        <button type="button" :aria-pressed="!region" @click="region = ''">
          <i class="pastille" style="background: #2a251e"></i>
          Toute l’Afrique
          <small>{{ ROYAUMES.length }}</small>
        </button>
        <button v-for="r in regions" :key="r" type="button" :aria-pressed="region === r" @click="region = region === r ? '' : r">
          <i class="pastille" :style="{ background: couleurRegion(r) }"></i>
          {{ r }}
          <small>{{ ROYAUMES.filter((x) => x.region === r).length }}</small>
        </button>
      </div>
      <div class="frise" :style="{ '--x': position(an) }">
        <div class="frise-axe">
          <span class="frise-aide">Glissez la ligne dorée, ou touchez un royaume</span>
          <div class="frise-regle">
            <b v-for="(g, i) in GRADUATIONS" :key="g" :class="{ discret: [1, 2, 4, 6, 9].includes(i) }" :style="{ left: position(g) + '%' }">{{ direAn(g) }}</b>
            <em class="curseur-an">{{ direAn(an) }}</em>
            <input
              type="range"
              min="0"
              max="100"
              step="0.05"
              :value="position(an)"
              aria-label="Choisir une année sur la frise"
              :aria-valuetext="direAn(an)"
              @input="an = anneeA(+$event.target.value); arreter(); glisser()" />
          </div>
        </div>
        <button
          v-for="(r, k) in lignes"
          :key="r.id"
          type="button"
          class="frise-ligne"
          :class="{ ici: choisi === r.id, vivant: r.de <= an && r.a >= an }"
          :style="{ '--c': couleurRegion(r.region), '--k': k }"
          @click="voir(r)">
          <span class="frise-nom">
            <i class="medaille-r" aria-hidden="true">
              {{ sigle(r) }}
            </i>
            <b>{{ r.nom }}</b>
            <small>
              <em v-if="r.de <= an && r.a >= an" class="en-vie">En vie</em>
              {{ direAn(r.de) }} – {{ direAn(r.a) }}
            </small>
          </span>
          <span class="frise-piste">
            <span class="barre" :style="{ left: position(r.de) + '%', width: Math.max(1.4, position(r.a) - position(r.de)) + '%' }">
              <span class="bulle">
                <b>{{ r.capitale }}</b>
                <span>{{ r.retenir }}</span>
                <em>Touchez pour y voyager</em>
              </span>
            </span>
          </span>
        </button>
        <span class="frise-ligne-an" aria-hidden="true"></span>
      </div>
    </section>
    <section class="largeur fil-temps">
      <header>
        <div>
          <p class="surtitre">Le fil du temps</p>
          <h2>Les moments qui ont compté</h2>
        </div>
        <div class="fleches">
          <button type="button" aria-label="Moments précédents" @click="defiler(-1)"><Icone nom="retour"></Icone></button>
          <button type="button" aria-label="Moments suivants" @click="defiler(1)"><Icone nom="suite"></Icone></button>
        </div>
      </header>
      <div ref="piste" class="piste-temps">
        <button
          v-for="(m, i) in MOMENTS"
          :key="m.nom"
          type="button"
          class="perle"
          :class="[i % 2 ? 'bas' : 'haut', m.an < 0 ? 'e-antique' : m.an < 1500 ? 'e-empires' : m.an < 1950 ? 'e-luttes' : 'e-libres']"
          :style="{ '--i': i }"
          :aria-pressed="moment === m"
          @click="aller(m); $nextTick(() => $el.querySelector('.nuit-temps')?.scrollIntoView({ behavior: 'smooth', block: 'start' }))">
          <span class="carte-moment">
            <b class="an-moment">{{ direAn(m.an) }}</b>
            <span>{{ m.nom }}</span>
          </span>
          <span class="noeud">
            <Illus :nom="['calebasse', 'forge', 'parole', 'couronne', 'pirogue', 'chaine', 'carte', 'cite', 'pousse', 'monde', 'alliance'][i % 11]"></Illus>
          </span>
        </button>
      </div>
      <p class="legende-eres">
        <span class="e-antique">Antiquité</span>
        <span class="e-empires">Empires</span>
        <span class="e-luttes">Résistances</span>
        <span class="e-libres">Indépendances</span>
      </p>
      <p class="methode">
        Dates arrondies, zones approximatives : un royaume n’avait pas de frontière tracée. Beaucoup de sociétés vivaient sans État central et manquent encore ici. Chaque
        fiche cite sa source.
      </p>
    </section>
  </div>
</template>
