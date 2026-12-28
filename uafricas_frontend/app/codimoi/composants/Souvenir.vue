<script>
import { ACCES, ALLIES, MOTIFS, TAQUINERIES } from '../donnees/interface.js'
import { commun, jouerNote, pontDe } from '../outils.js'
import { ajouterRepere, retirer, voter } from '../service.js'
import Curieux from './Curieux.vue'
import Echos from './Echos.vue'
import Epoques from './Epoques.vue'
import Gestes from './Gestes.vue'
import Icone from './Icone.vue'
import Illus from './Illus.vue'
import Langue from './Langue.vue'
import Niveau from './Niveau.vue'
import Photo from './Photo.vue'
import Portrait from './Portrait.vue'
import Provenance from './Provenance.vue'
import Rives from './Rives.vue'

/** Un souvenir : l'image d'abord. Un appui long sur l'image ouvre la Ronde à cet endroit. */
export default {
  components: { Curieux, Echos, Epoques, Gestes, Icone, Illus, Langue, Niveau, Photo, Portrait, Provenance, Rives },
  mixins: [commun],
  props: { p: Object, raison: String, large: Boolean },
  inject: ['app'],
  data: () => ({ menu: false, partage: false, point: null, nomPoint: '', lames: [], enJeu: false, clan: 0, cote: 0, tirage: 0, ACCES, ALLIES, MOTIFS }),
  computed: {
    pont() { return pontDe(this.p) },
    rub() { return this.rubriqueDe(this.p.rubrique) },
    acces() { return ACCES.find((a) => a.id === this.p.acces) || ACCES.at(-1) },
    motif() { return MOTIFS[this.p.motif] || MOTIFS.bogolan },
    credit() {
      const l = [...new Set(this.p.photos.map((x) => x.credit).filter(Boolean))]
      return l.length ? (l.length > 1 ? 'Photos : ' : 'Photo : ') + l.join(' ; ') : ''
    },
    etat() {
      return {
        relecture: 'En relecture : l’équipe lit vos premiers souvenirs avant qu’ils paraissent. Vous seul le voyez.',
        suspendu: 'Masqué le temps d’une vérification par l’équipe.',
        refuse: 'Non publié. ' + (this.p.motifRefus || ''),
      }[this.p.etat]
    },
    allie() { return ALLIES[this.clan][1 - this.cote] },
    taquinerie() { return TAQUINERIES[this.tirage % TAQUINERIES.length].replace('{a}', this.allie) },
    votes() {
      const t = this.p.choix.reduce((s, c) => s + c[1], 0) || 1
      return this.p.choix.map((c) => Math.round((100 * c[1]) / t))
    },
  },
  mounted() {
    this.dehors = (e) => { if (!this.$refs.menu?.contains(e.target)) this.menu = this.partage = false }
    document.addEventListener('pointerdown', this.dehors)
  },
  unmounted() { document.removeEventListener('pointerdown', this.dehors) },
  methods: {
    // L'appui long : 420 ms sans bouger.
    appui(e) {
      if (e.target.closest('input, select, .lames, .mystere')) return
      const { clientX: x, clientY: y } = e
      this.depart = [x, y]
      clearTimeout(this.minuterie)
      this.minuterie = setTimeout(() => { this.long = true; this.app.ouvrirRonde(this.p, x, y) }, 420)
    },
    bouge(e) { if (this.depart && Math.hypot(e.clientX - this.depart[0], e.clientY - this.depart[1]) > 9) clearTimeout(this.minuterie) },
    lache() { clearTimeout(this.minuterie); setTimeout(() => { this.long = false }, 60) },
    retenir(e) { if (this.long) { e.stopPropagation(); e.preventDefault() } },
    poser(e) {
      if (!this.app.connecte) return this.app.connexion()
      const b = e.currentTarget.getBoundingClientRect()
      this.point = { x: Math.round((100 * (e.clientX - b.left)) / b.width), y: Math.round((100 * (e.clientY - b.top)) / b.height) }
      this.$nextTick(() => this.$refs.nomPoint?.focus())
    },
    async nommer() {
      const texte = this.nomPoint.trim()
      if (!texte) return
      const r = await this.app.essayer(() => ajouterRepere(this.p.id, { ...this.point, texte }))
      if (!r) return
      this.p.points.push({ ...this.point, id: r.id, t: texte, qui: 'moi' })
      this.point = null
      this.nomPoint = ''
      this.app.annoncer('Merci. Votre repère est visible sur la photo.')
    },
    oterRepere(x) { this.p.points = this.p.points.filter((y) => y.id !== x.id) },
    async toucherRepere(x) {
      if (x.qui !== 'moi') return this.app.demanderSignalement('repere', x.id, () => this.oterRepere(x))
      if ((await this.app.essayer(() => retirer('reperes', x.id))) !== undefined) { this.oterRepere(x); this.app.annoncer('Repère retiré.') }
    },
    taper(n) { jouerNote(n); this.lames.push(n); setTimeout(() => this.lames.shift(), 220) },
    melodie() {
      if (this.enJeu) return
      this.enJeu = true
      const s = [0, 2, 3, 5, 3, 2, 4, 2, 0, 2, 3, 6, 5, 3, 2, 0]
      s.forEach((n, i) => setTimeout(() => this.taper(n), i * 210))
      setTimeout(() => { this.enJeu = false }, s.length * 210 + 300)
    },
    async choisir(i) {
      if (this.p.vote !== null) return
      const r = await this.app.essayer(() => voter(this.p.id, i))
      if (r) await this.app.relire(this.p.id)
    },
    changerClan(e) { [this.clan, this.cote] = e.target.value.split('-').map(Number); this.tirage += 1 },
    faire(f) { this.menu = false; f() },
  },
}
</script>

<template>
  <article class="souvenir" :class="['s-' + p.type, { sobre: p.sobre, large }]">
    <header class="tete">
      <Portrait :qui="p.qui" />
      <p>
        <NuxtLink v-if="p.qui !== 'moi' && p.qui !== 'equipe'" :to="'/profil/' + p.qui" class="nom-auteur">{{ membre(p.qui).nom }}</NuxtLink>
        <b v-else>{{ membre(p.qui).nom }}</b>
        <i v-if="p.rendu" class="ami-afrique passeur">Rendu</i>
        <span>
          {{ [lieuDit(p.lieu) || 'Lieu à compléter', p.epoque, p.fonds ? '' : quand(p.date)].filter(Boolean).join(' · ') }}
          <button v-if="p.qui === 'moi'" type="button" class="acces-puce" :class="'a-' + acces.id" :aria-expanded="partage" title="Changer qui peut voir" @click.stop="partage = !partage; menu = false"><Icone :nom="acces.icone" />{{ acces.nom }}</button>
        </span>
      </p>
      <button v-if="rub" type="button" class="puce-rub" :title="'Voir la rubrique ' + rub.nom" @click="app.voirRubrique(p.rubrique)"><Illus :nom="rub.illus" /><span>{{ tr(rub.nom) }}</span></button>
      <div ref="menu" class="menu-post">
        <button type="button" class="rond-haut" aria-label="Options de ce souvenir" :aria-expanded="menu" @click="menu = !menu; partage = false"><Icone nom="points" /></button>
        <div v-if="partage" class="volet volet-acces">
          <p>Qui peut voir ce souvenir ?<small>Vous pouvez changer à tout moment.</small></p>
          <button v-for="a in ACCES" :key="a.id" type="button" :aria-pressed="acces.id === a.id" @click="partage = false; app.changerAcces(p, a)"><Icone :nom="a.icone" /><span>{{ a.nom }}<small>{{ a.aide }}</small></span></button>
        </div>
        <div v-if="menu" class="volet">
          <button v-if="p.qui === 'moi'" type="button" @click.stop="menu = false; partage = true"><Icone nom="cadenas" />Qui peut voir ?<small class="acces-actuel">{{ acces.nom }}</small></button>
          <button type="button" @click="faire(() => app.garder(p))"><Icone nom="garder" />{{ p.garde ? 'Retirer de ma calebasse' : 'Garder dans ma calebasse' }}</button>
          <template v-if="p.qui !== 'moi'">
            <button type="button" @click="faire(() => app.demanderCorrection(p))"><Icone nom="plume" />Corriger avec une source</button>
            <button type="button" @click="faire(() => app.demanderSignalement('souvenir', p.id, () => app.retirerDuFil(p)))"><Icone nom="drapeau" />Signaler</button>
            <button v-if="p.photos.length" type="button" @click="faire(() => app.demanderSignalement('photo', p.id, () => app.retirerDuFil(p)))"><Icone nom="cadenas" />Je suis sur cette photo</button>
          </template>
          <button v-else type="button" @click="faire(() => app.demanderSuppression(p))"><Icone nom="croix" />Supprimer</button>
        </div>
      </div>
    </header>
    <p v-if="etat" class="etat-souvenir" role="status">{{ etat }}</p>
    <Rives v-if="!p.provenance" :p="p" class="rives" />
    <a v-if="p.lienExterne" :href="p.lienExterne.url" target="_blank" rel="noopener noreferrer nofollow" class="lien-reseau" :class="'r-' + p.lienExterne.id">
      <span class="pastille-reseau" aria-hidden="true">{{ p.lienExterne.nom.charAt(0) }}</span>
      <span><b>Voir sur {{ p.lienExterne.nom }}</b><small>{{ p.lienExterne.hote }} · lien sans pisteur</small></span>
      <Icone nom="suite" />
    </a>
    <Provenance v-if="p.provenance === 'archive' || p.provenance === 'heritage'" :p="p" />

    <div class="recit-haut">
      <p v-if="raison" class="raison">{{ raison }}</p>
      <h2 v-if="p.type !== 'parole'">{{ contenu(p, 'titre') }}</h2>
      <p v-if="contenu(p, 'texte')" class="dit">{{ contenu(p, 'texte') }}</p>
      <Langue :p="p" />
    </div>

    <div class="media">
      <Curieux v-if="!large" :r="p.r" :miennes="p.miennes" @voir="app.agrandir(p, 0)" />
      <div class="cadre" @pointerdown="appui" @pointermove="bouge" @pointerup="lache" @pointercancel="lache" @click.capture="retenir" @contextmenu="long && $event.preventDefault()">
        <div v-if="p.type === 'parole'" class="parole" :style="{ '--f': motif.fond, '--m': motif.image }"><p>{{ contenu(p, 'titre') }}</p></div>
        <Epoques v-else-if="p.avant" :avant="p.avant" :apres="p.apres" :alt="p.titre" />
        <div v-else-if="p.type === 'mystere' && p.photos.length" class="mystere">
          <div @click="poser">
            <Photo :nom="p.photos[0]" :alt="p.titre" />
            <button v-for="x in p.points" :key="x.id" type="button" class="repere" :class="{ bas: x.y < 20, 'vers-gauche': x.x > 60 }" :style="{ left: x.x + '%', top: x.y + '%' }" :title="x.qui === 'moi' ? 'Retirer mon repère' : 'Signaler ce repère'" @click.stop="toucherRepere(x)"><i></i><em>{{ x.t }}</em></button>
            <span v-if="point" class="repere ici" :style="{ left: point.x + '%', top: point.y + '%' }"><i></i></span>
          </div>
          <form v-if="point" @submit.prevent="nommer">
            <input ref="nomPoint" v-model="nomPoint" type="text" maxlength="60" placeholder="Ce que je reconnais ici" aria-label="Ce que je reconnais ici" />
            <button class="bouton plein">Poser</button>
            <button type="button" class="rond-haut" aria-label="Annuler" @click="point = null"><Icone nom="croix" /></button>
          </form>
        </div>
        <div v-else-if="p.type === 'son'" class="son">
          <Photo v-if="p.photos.length" :nom="p.photos[0]" :alt="p.titre" />
          <div class="lames" role="group" aria-label="Un balafon à jouer">
            <button type="button" class="jeu-lames" :aria-label="enJeu ? 'La mélodie joue' : 'Écouter une mélodie'" @click="melodie"><Icone :nom="enJeu ? 'pause' : 'jouer'" /></button>
            <button v-for="n in 9" :key="n" type="button" :aria-label="'Lame ' + n" :class="{ frappe: lames.includes(n - 1) }" :style="{ '--n': n }" @pointerdown="taper(n - 1)" @keydown.enter="taper(n - 1)"></button>
          </div>
        </div>
        <div v-else-if="p.type === 'vote'" class="vote">
          <Photo v-if="p.photos.length" :nom="p.photos[0]" :alt="p.titre" />
          <div>
            <button v-for="(c, i) in p.choix" :key="i" type="button" :disabled="p.vote !== null" :class="{ mien: p.vote === i, bon: p.vote !== null && i === p.donnees.bon }" @click="choisir(i)">
              <i v-if="p.vote !== null" :style="{ width: votes[i] + '%' }"></i>
              <span>{{ c[0] }}</span>
              <b v-if="p.vote !== null">{{ votes[i] }} %</b>
            </button>
          </div>
          <p v-if="p.vote !== null" class="reponse" role="status">{{ p.donnees.explication }}</p>
        </div>
        <div v-else-if="p.type === 'alliance'" class="alliance">
          <div class="clans">
            <label>Je suis
              <select :value="clan + '-' + cote" @change="changerClan">
                <template v-for="(c, i) in ALLIES" :key="i"><option :value="i + '-0'">{{ c[0] }}</option><option :value="i + '-1'">{{ c[1] }}</option></template>
              </select>
            </label>
            <Illus nom="alliance" />
            <p>Mon allié<b>{{ allie }}</b></p>
          </div>
          <blockquote :key="tirage + allie">{{ taquinerie }}</blockquote>
          <div class="rangee">
            <button type="button" class="bouton clair" @click="tirage += 1">Une autre</button>
            <button type="button" class="bouton ocre" @click="app.passer(p, taquinerie)">Envoyer à mon allié</button>
          </div>
        </div>
        <div v-else-if="p.type === 'recueil'" class="recueil">
          <svg viewBox="0 0 640 250" preserveAspectRatio="xMidYMax slice" aria-hidden="true">
            <path d="M0 168q160-20 320 0t320 0v82H0Z" fill="#171A4A" /><path d="M0 196q160-20 320 0t320 0" stroke="#5A62B0" stroke-width="2" fill="none" />
            <path d="M262 168V82q58-58 116 0v86Z" fill="#7A3F22" /><path d="M290 168v-66q30-30 60 0v66Z" fill="#FFD98F" />
            <svg v-for="(f, i) in 11" :key="f" :x="18 + i * 57 + (i % 2) * 8" :y="176 + (i % 3) * 13" width="30" height="30" :style="{ '--i': i }" class="flamme"><use href="#a-recueil" /></svg>
          </svg>
          <p><b>{{ p.r.recueil || 0 }}</b> {{ (p.r.recueil || 0) > 1 ? 'lumières allumées' : 'lumière allumée' }}</p>
        </div>
        <div v-else-if="p.type === 'rendezvous' && p.jour" class="rendezvous">
          <p class="jour"><span>{{ p.jour[0] }}</span><b>{{ p.jour[1] }}</b>{{ p.jour[2] }}</p>
          <div>
            <p><b>{{ accorder(p.viennent, 'personne') }}</b> {{ p.viennent > 1 ? 'viennent' : 'vient' }} avec {{ p.viennent > 1 ? 'leurs' : 'ses' }} souvenirs</p>
            <button type="button" class="bouton" :class="p.vient ? 'vert' : 'plein'" :aria-pressed="!!p.vient" @click="app.venir(p, !p.vient)"><Icone v-if="p.vient" nom="coche" />{{ p.vient ? 'J’y serai' : 'J’y vais' }}</button>
          </div>
          <Illus nom="famille" />
        </div>
        <div v-else-if="p.photos.length" class="mosaique" :class="'m' + Math.min(4, p.photos.length)">
          <button v-for="(f, i) in p.photos.slice(0, 4)" :key="f.url" type="button" :aria-label="'Agrandir la photo ' + (i + 1)" @click="app.agrandir(p, i)">
            <Photo :nom="f" :alt="f.legende || p.titre" /><b v-if="i === 3 && p.photos.length > 4">+{{ p.photos.length - 4 }}</b>
          </button>
        </div>
      </div>
    </div>

    <div class="recit">
      <audio v-if="p.voix" :src="p.voix" controls preload="none" class="voix-lue"></audio>
      <Gestes :p="p" @ronde="app.ouvrirRonde" @dire="$refs.echos.parler()" @passer="app.passer(p)" @garder="app.garder(p)" />
      <NuxtLink v-if="pont" class="pont-app" :to="pont.lien"><Illus :nom="pont.illus" /><span><b>{{ pont.texte }}</b><small>{{ pont.nom }} · une application AfricanS</small></span><Icone nom="suite" /></NuxtLink>
      <p class="preuve">
        <Niveau :id="p.niveau" />
        <template v-if="p.source"><a v-if="p.source[1]" :href="p.source[1]" target="_blank" rel="noopener">{{ p.source[0] }}</a><span v-else>{{ p.source[0] }}</span></template>
        <span v-if="p.auteurOriginel">{{ p.auteurOriginel }}</span>
        <NuxtLink v-if="p.lienConte" :to="p.lienConte">Écouter le conte</NuxtLink>
        <small v-if="credit">{{ credit }}</small>
      </p>
      <Echos ref="echos" :p="p" :tout="large" />
    </div>
  </article>
</template>
