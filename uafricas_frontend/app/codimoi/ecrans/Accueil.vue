<script>
import { CATEGORIES } from '../donnees/interface.js'
import { LIEUX_MEMOIRE, ROUTES_UNESCO, ROYAUMES } from '../donnees/royaumes.js'
import { RUBRIQUES } from '../donnees/rubriques.js'
import { commun, totalReactions } from '../outils.js'
import Activites from '../composants/Activites.vue'
import Animal from '../composants/Animal.vue'
import Applis from '../composants/Applis.vue'
import CarteNuit from '../composants/CarteNuit.vue'
import ChoixPays from '../composants/ChoixPays.vue'
import ChoixPuces from '../composants/ChoixPuces.vue'
import Etoffe from '../composants/Etoffe.vue'
import Icone from '../composants/Icone.vue'
import Illus from '../composants/Illus.vue'
import JeuProverbe from '../composants/JeuProverbe.vue'
import Portrait from '../composants/Portrait.vue'
import Rendezvous from '../composants/Rendezvous.vue'
import Souvenir from '../composants/Souvenir.vue'
import Tour from '../composants/Tour.vue'

const TRIS = [{ id: 'tout', nom: 'Pour vous' }, { id: 'images', nom: 'Photos' }, { id: 'paroles', nom: 'Proverbes' }, { id: 'identifier', nom: 'Qui reconnaît ?' }]

/** Le fil des souvenirs, entrecoupé de cartes ; il a une fin. */
export default {
  components: { Activites, Animal, Applis, CarteNuit, ChoixPays, ChoixPuces, Etoffe, Icone, Illus, JeuProverbe, Portrait, Rendezvous, Souvenir, Tour },
  mixins: [commun],
  inject: ['app'],
  data: () => ({ TRIS, CATEGORIES, RUBRIQUES, LIEUX_MEMOIRE, ROUTES_UNESCO, ouvert: false, droite: false }),
  computed: {
    fil() { return this.app.fil },
    f() { return this.app.filtres },
    nbFiltres() { return Object.values(this.f).filter(Boolean).length },
    fini() { return this.fil.prete && this.fil.suite === null },
    appris() { return [...this.app.aimes.r.map((x) => this.tr(this.rubriqueDe(x).nom)), ...this.app.aimes.p.map((x) => this.nomPays(x))].slice(0, 3).join(', ') },
    royaume() {
      const l = ROYAUMES.filter((r) => this.app.paysSuivis.some((p) => r.pays.includes(p)))
      const x = l.length ? l : ROYAUMES
      return x[Math.floor(Date.now() / 864e5) % x.length]
    },
    options() {
      const illus = ['calebasse', 'contribuer', 'cite', 'pousse']
      return { categories: CATEGORIES.map((c, i) => ({ v: c, nom: this.tr(c), illus: illus[i] })), peuples: (this.app.stats?.peuples || []).map((x) => ({ v: x, nom: x })) }
    },
    // Les cartes ajoutées gardent leur place au fil des pages : elles s'intercalent par rang.
    scenes() {
      const P = (p) => ({ genre: 'post', id: p.id, p })
      if (this.app.filtre) return this.fil.liste.map(P)
      const { une, proverbes } = this.app.accueil || {}
      const l = this.fil.liste.filter((p) => p !== une && p.type !== 'rendezvous').map(P)
      const cartes = [[2, 'tour'], [4, 'cote'], [7, 'histoire'], [9, 'memoire'], [10, 'jeu']]
      for (const [rang, genre] of cartes) if ((l.length >= rang || this.fini) && (genre !== 'tour' || proverbes?.length > 3)) l.splice(rang, 0, { genre, id: genre })
      return une ? [{ ...P(une), une: true }, ...l] : l
    },
    populaires() { return this.app.accueil?.populaires || [] },
  },
  mounted() {
    this.droite = true
    this.guetteur = new IntersectionObserver((x) => { if (x[0].isIntersecting && !this.fil.erreur) this.app.plus() }, { rootMargin: '700px 0px' })
    this.$watch(() => [this.$refs.guet, this.fil.liste.length], () => this.$nextTick(() => {
      this.guetteur.disconnect()
      if (this.$refs.guet) this.guetteur.observe(this.$refs.guet)
    }), { immediate: true, flush: 'post' })
  },
  unmounted() { this.guetteur?.disconnect() },
  methods: {
    totalReactions,
    changer(cle, v) { this.f[cle] = v; this.app.recharger() },
    trier(t) { this.app.tri = t; this.app.recharger() },
    toutRevoir() { this.ouvert = false; this.app.filtrer({}, 'tout') },
    annee: (r) => (r.de < 0 ? -r.de + ' av. n. è.' : r.de),
    raconterLieu(l) { this.app.composer({ rubrique: 'traites', lieu: l.ville === l.pays ? l.pays : l.ville + ', ' + l.pays }) },
    haut() { window.scrollTo({ top: 0, behavior: 'smooth' }) },
  },
}
</script>

<template>
  <div class="accueil fil">
    <section v-if="!app.filtre" class="carte-fil histoires">
      <h1 class="titre-fil"><span>Codimoi</span><small>{{ tr('Les souvenirs des Africains et des afrodescendants, partout dans le monde') }}</small></h1>
      <div class="veillees" role="group" aria-label="Les veillées du jour">
        <button type="button" class="veillee allumer" @click="app.composer({ veillee: true })"><span><Illus nom="veillee" /></span>{{ tr('Allumer la mienne') }}</button>
        <button v-for="(v, i) in app.accueil?.veillees || []" :key="v.id" type="button" class="veillee" :class="{ vue: app.veilleesVues.includes(v.id) }" @click="app.ouvrirVeillee(i)"><span><Etoffe :p="v.souvenirs[0]" sans-mots /></span>{{ membre(v.qui).nom }}</button>
      </div>
    </section>

    <section v-if="!app.filtre" class="carte-fil semer">
      <div class="semer-haut"><Portrait qui="moi" /><button type="button" @click="app.composer()">{{ tr('Que voulez-vous partager aujourd’hui ?') }}</button></div>
      <div class="semer-formes">
        <button type="button" @click="app.composer({ forme: 'photo' })"><Illus nom="souvenirs" />{{ tr('Photo') }}</button>
        <button type="button" @click="app.composer({ forme: 'voix' })"><Illus nom="micro" />{{ tr('Message vocal') }}</button>
        <button type="button" @click="app.composer({ forme: 'parole', rubrique: 'proverbes', motif: 'bogolan' })"><Illus nom="calebasse" />{{ tr('Proverbe') }}</button>
        <button type="button" @click="app.composer({ forme: 'mystere', mystere: true })"><Illus nom="carte" />{{ tr('Qui reconnaît ?') }}</button>
      </div>
    </section>

    <section class="tri">
      <p v-if="!app.filtre && appris" class="appris"><span>« Pour vous » suit ce que vous aimez : <b>{{ appris }}</b></span><button type="button" class="lien petit" @click="app.oublierGouts">Oublier</button></p>
      <div class="onglets">
        <div class="lentilles" role="group" aria-label="Choisir ce que l’on voit"><button v-for="t in TRIS" :key="t.id" type="button" :aria-pressed="app.tri === t.id" @click="trier(t.id)">{{ tr(t.nom) }}</button></div>
        <button type="button" class="filtrer" :class="{ actif: nbFiltres }" :aria-expanded="ouvert" @click="ouvert = !ouvert"><Icone nom="regler" /><span>{{ tr('Filtrer') }}</span><i v-if="nbFiltres">{{ nbFiltres }}</i></button>
      </div>
      <div v-if="ouvert" class="panneau-filtres">
        <ChoixPays :model-value="f.territoire" :comptes="app.stats?.pays || {}" @update:model-value="changer('territoire', $event)" />
        <ChoixPuces :model-value="f.categorie" titre="Catégorie" tous="Toutes" :options="options.categories" @update:model-value="changer('categorie', $event)" />
        <ChoixPuces v-if="options.peuples.length" :model-value="f.peuple" titre="Peuple ou langue" tous="Tous" cherche :options="options.peuples" @update:model-value="changer('peuple', $event)" />
        <div class="cp-tete"><b>{{ tr('Rubrique') }}</b></div>
        <div class="puces"><button v-for="r in RUBRIQUES" :key="r.id" type="button" :aria-pressed="f.rubrique === r.id" @click="changer('rubrique', f.rubrique === r.id ? '' : r.id)"><Illus :nom="r.illus" />{{ tr(r.nom) }}</button></div>
        <div class="pied-filtres"><button type="button" class="lien petit" @click="toutRevoir">{{ tr('Tout effacer') }}</button><button type="button" class="pilule ocre" @click="ouvert = false">{{ tr('Voir les souvenirs') }}<template v-if="fil.prete"> ({{ fil.total }})</template></button></div>
      </div>
      <p v-if="app.filtre && !ouvert && fil.prete" class="resultat" role="status">{{ fil.total }} {{ tr(fil.total > 1 ? 'souvenirs' : 'souvenir') }}<button type="button" class="lien petit" @click="toutRevoir">{{ tr('Tout revoir') }}</button></p>
    </section>

    <template v-for="s in scenes" :key="s.id">
      <div v-if="s.genre === 'post'" class="carte-fil post" :class="{ une: s.une }">
        <p v-if="s.une" class="ruban"><b>{{ tr('À la une') }}</b><small v-if="s.p.avant">{{ tr('Tirez l’image pour remonter le temps.') }}</small></p>
        <Souvenir :p="s.p" :raison="s.une ? '' : app.raisonDe(s.p)" />
      </div>
      <div v-else-if="s.genre === 'tour'" class="carte-fil nu"><Tour :liste="app.accueil.proverbes" :preferes="app.choix.pays" /></div>
      <section v-else-if="s.genre === 'histoire'" class="carte-fil nu">
        <div class="appel-temps">
          <div>
            <p class="annee-appel">{{ annee(royaume) }}</p><h2>{{ royaume.nom }}</h2><p class="grand">{{ royaume.retenir }}</p>
            <div class="boutons"><button type="button" class="pilule ocre" @click="app.ouvrirRoyaume(royaume.id)">Voyager dans le temps</button><button type="button" class="pilule sombre" @click="app.jouer('carte')">Jouer : Où et quand ?</button></div>
          </div>
          <CarteNuit :an="royaume.de" :vivants="[royaume]" :choisi="royaume.id" @choisir="app.ouvrirRoyaume($event.id)" />
        </div>
      </section>
      <section v-else-if="s.genre === 'memoire'" class="carte-fil memoire-carte">
        <header><span class="ml-sceau"><Illus nom="chaine" /></span><div><p class="ml-sur">{{ LIEUX_MEMOIRE.length }} lieux · Afrique et Amériques</p><h2>Lieux de mémoire de l’esclavage</h2><p>Se souvenir, transmettre, relier les deux rives.</p></div></header>
        <div class="memoire-lieux">
          <article v-for="l in LIEUX_MEMOIRE" :key="l.id">
            <p class="ml-pays"><img :src="drapeau(l.pays)" alt="" width="22" height="15" />{{ nomPays(l.pays) }}</p><h3>{{ l.nom }}</h3><p>{{ l.texte }}</p>
            <a v-if="l.whc" :href="'https://whc.unesco.org/fr/list/' + l.whc" target="_blank" rel="noopener" class="ml-source">Patrimoine mondial n° {{ l.whc }}</a>
            <button type="button" class="pilule" @click="raconterLieu(l)"><Icone nom="plume" />Partager un souvenir</button>
          </article>
        </div>
        <footer>
          <a :href="ROUTES_UNESCO[1]" target="_blank" rel="noopener"><span class="officiel">Source officielle</span>{{ ROUTES_UNESCO[0] }}</a>
          <NuxtLink to="/afripulse" class="ml-pont"><Illus nom="pousse" /><span><b>Descendants de la diaspora : revenir, travailler, investir</b><small>Les opportunités en Afrique sur Afripulse</small></span><Icone nom="suite" /></NuxtLink>
        </footer>
      </section>
      <section v-else-if="s.genre === 'jeu'" class="carte-fil jeu-accueil"><div><h2>{{ tr('Complétez le proverbe') }}</h2><JeuProverbe /><NuxtLink v-if="app.stats?.questions" class="lien" to="/activites">{{ app.stats.questions }} questions vous attendent dans les activités</NuxtLink></div></section>
      <div v-else class="seul-mobile"><div v-if="app.accueil?.rendezvous" class="carte-fil"><Rendezvous :p="app.accueil.rendezvous" /></div><div class="carte-fil"><Activites /></div></div>
    </template>

    <p v-if="fil.erreur" class="carte-fil rien" role="alert">{{ fil.erreur }} <button type="button" class="pilule" @click="app.plus()">Réessayer</button></p>
    <div v-else-if="!fini" ref="guet"><div v-for="n in fil.prete ? 1 : 2" :key="n" class="carte-fil squelette" aria-hidden="true"><i class="r"></i><i class="l1"></i><i class="l2"></i><i class="img"></i></div><p class="masque" role="status">Chargement des souvenirs</p></div>
    <section v-else-if="!app.filtre" class="carte-fil fin-fil">
      <p class="vu-tout"><Illus nom="calebasse" /><b>{{ tr('Vous avez tout vu') }}</b>{{ tr('Revenez demain : de nouveaux souvenirs arrivent chaque jour.') }}</p>
      <div class="applis-fin"><p>Continuer sur AfricanS</p><Applis /></div>
      <div class="coffre-appel"><Illus nom="coffre" /><div><h2>{{ tr('Le coffre familial') }}</h2><p>{{ tr('Numérisez le livre de famille, les actes et les photos anciennes sans les publier, et partagez-les avec vos seuls proches.') }}</p><NuxtLink class="pilule ocre" :to="app.vers('coffre')">{{ tr('Ouvrir mon coffre') }}</NuxtLink></div></div>
      <button type="button" class="lien" @click="haut">{{ tr('Remonter en haut') }}</button>
    </section>
    <div v-else-if="!fil.liste.length" class="rien carte-fil"><Illus nom="calebasse" /><p class="serif">{{ tr('Cette calebasse est encore vide.') }}</p><button type="button" class="pilule ocre" @click="app.composer({ rubrique: f.rubrique, lieu: f.territoire })">{{ tr('Publier le premier souvenir') }}</button></div>

    <!-- Colonne de droite (grand écran) ; sur téléphone, ces cartes sont dans le fil. -->
    <Teleport v-if="droite" to="#codimoi-droite">
      <Rendezvous v-if="app.accueil?.rendezvous" :p="app.accueil.rendezvous" />
      <section class="bloc-rail"><h2>Sur AfricanS</h2><Applis /></section>
      <Activites />
      <section v-if="populaires.length" class="bloc-rail">
        <h2>{{ tr('Les plus aimés') }}</h2>
        <button v-for="(p, i) in populaires" :key="p.id" type="button" class="populaire" @click="app.agrandir(p, 0)">
          <span class="rang">{{ i + 1 }}</span><span class="vignette"><Etoffe :p="p" sans-mots /></span>
          <span class="pop-txt"><b>{{ contenu(p, 'titre') }}</b><small>{{ lieuDit(p.lieu) }}</small><em><Animal nom="jaime" />{{ totalReactions(p) }}</em></span>
        </button>
      </section>
    </Teleport>
  </div>
</template>
