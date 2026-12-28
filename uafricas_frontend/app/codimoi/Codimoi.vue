<script>
// Codimoi, la mémoire de l'Afrique et de ses diasporas : l'état de la page et ses gestes.
// D'après la maquette v110 (`Bouillons/codimoi-a-envoyer.zip`). Chaque écran et chaque
// composant reçoit ce composant par `inject: ['app']` ; le serveur ne se lit que par service.js.
import { defineAsyncComponent } from 'vue'
import { DESSINS_RONDE } from './donnees/dessins.js'
import { THEMES } from './donnees/interface.js'
import { REGLAGES, commun, paysDe, reaction, rubriqueDe, simplifier } from './outils.js'
import * as service from './service.js'
import Animal from './composants/Animal.vue'
import Icone from './composants/Icone.vue'
import Illus from './composants/Illus.vue'
import Portrait from './composants/Portrait.vue'
import Ronde from './composants/Ronde.vue'
import Accueil from './ecrans/Accueil.vue'
import Bibliotheque from './ecrans/Bibliotheque.vue'
import Jouer from './ecrans/Jouer.vue'
import MaPage from './ecrans/Moi.vue'
import { ROLES } from './donnees/interface.js'
import Aide from './fenetres/Aide.vue'
import Choix from './fenetres/Choix.vue'
import Demande from './fenetres/Demande.vue'
import Partager from './fenetres/Partager.vue'
import Publier from './fenetres/Publier.vue'
import Theatre from './fenetres/Theatre.vue'
import Veillee from './fenetres/Veillee.vue'

const MEMOIRE = 'codimoi'
const lireLocal = () => { try { return JSON.parse(localStorage.getItem(MEMOIRE)) || {} } catch { return {} } }
const MENU = [
  { id: '', nom: 'Codimoi', illus: 'veillee' },
  { id: 'bibliotheque', nom: 'Souvenirs', illus: 'souvenirs', aide: 'La bibliothèque' },
  { id: 'temps', nom: 'Temps', illus: 'cite', aide: 'Frise et carte' },
  { id: 'coffre', nom: 'Coffre', illus: 'coffre', aide: 'Privé, en famille' },
  { id: 'jouer', nom: 'Jouer', illus: 'quiz', aide: 'Quiz et défis' },
]
const ECRANS = { '': 'Accueil', bibliotheque: 'Bibliotheque', temps: 'Voyage', coffre: 'Coffre', jouer: 'Jouer', pagne: 'MaPage' }
const FILTRES_VIDES = { rubrique: '', territoire: '', categorie: '', peuple: '' }

export default {
  components: {
    Animal, Icone, Illus, Portrait, Ronde, Accueil, Bibliotheque, Jouer, MaPage, Aide, Choix, Demande, Partager, Publier, Theatre, Veillee,
    Voyage: defineAsyncComponent(() => import('./composants/Voyage.vue')),
    Coffre: defineAsyncComponent(() => import('./ecrans/Coffre.vue')),
  },
  mixins: [commun],
  provide() { return { app: this } },
  props: {
    api: String, base: String, chemin: String, requete: { type: Object, default: () => ({}) },
    langue: { type: String, default: 'fr' }, utilisateur: Object, jeton: String, rafraichir: Function,
  },
  emits: ['aller', 'connexion'],
  data() {
    const m = lireLocal()
    return {
      DESSINS_RONDE, THEMES, MENU,
      theme: m.theme || 'jour', couleurs: false, mot: String(this.requete.q || ''),
      choix: { pays: m.pays || [], rubriques: m.rubriques || [] }, gouts: m.gouts || { r: {}, p: {} },
      moi: null, accueil: null, stats: null,
      filtres: { ...FILTRES_VIDES }, tri: 'tout',
      fil: { liste: [], suite: 0, avant: '', total: 0, prete: false, enCours: false, erreur: '' },
      jeuChoisi: 'carte', fenetre: '', vu: null, image: 0, taquin: '', demande: null, brouillon: null, veillee: 0, veilleesVues: [],
      ronde: null, envols: [], message: '', defaire: null,
    }
  },
  computed: {
    connecte() { return !!this.utilisateur },
    page() { return this.chemin.split('/')[0] in ECRANS ? this.chemin.split('/')[0] : '' },
    ecran() { return ECRANS[this.page] },
    aimes() {
      const tete = (o) => Object.entries(o).filter(([, n]) => n >= 3).sort((a, b) => b[1] - a[1]).slice(0, 3).map(([k]) => k)
      return { r: tete(this.gouts.r).filter(rubriqueDe), p: tete(this.gouts.p) }
    },
    paysSuivis() { return [...new Set([...this.choix.pays, ...this.aimes.p])] },
    rubSuivies() { return [...new Set([...this.choix.rubriques, ...this.aimes.r])] },
    filtre() { return this.tri !== 'tout' || Object.values(this.filtres).some(Boolean) },
    apports() { return this.moi?.apports || 0 },
    role() { return [...ROLES].reverse().find((r) => this.apports >= r[1]) },
    palier() { return ROLES.find((r) => r[1] > this.apports) },
    avancee() { return this.palier ? (100 * (this.apports - this.role[1])) / (this.palier[1] - this.role[1]) + '%' : '100%' },
  },
  watch: {
    langue: { immediate: true, handler(l) { REGLAGES.langue = l } },
    'utilisateur.id'() { service.oublier(); this.demarrer() },
    'requete.s': 'ouvrirPartage',
    'requete.q'(q) { this.mot = String(q || '') },
    'requete.royaume'() { if (this.page === 'temps') this.$refs.ecran?.recevoir?.(this.requete.royaume) },
    chemin() { this.fermer(); this.ronde = null; this.couleurs = false; window.scrollTo(0, 0) },
  },
  created() {
    REGLAGES.api = this.api
    service.configurer({ jeton: () => this.jeton, rafraichir: this.rafraichir, moi: () => this.utilisateur?.id || '' })
    this.demarrer()
    this.ouvrirPartage()
    // Un partage depuis le téléphone (site.webmanifest) arrive avec son texte et son lien.
    const { titre, texte, lien } = this.requete
    if (titre || texte || lien) this.$nextTick(() => this.composer({ texte: [titre, texte].filter(Boolean).join('\n').slice(0, 600), lien: String(lien || /https:\/\/\S+/.exec(texte || '')?.[0] || '') }))
  },
  mounted() {
    this.dehors = (e) => { if (this.couleurs && !e.target.closest('.choix-theme')) this.couleurs = false }
    document.addEventListener('pointerdown', this.dehors)
  },
  unmounted() {
    document.removeEventListener('pointerdown', this.dehors)
    clearTimeout(this.finMessage)
    clearTimeout(this.garderBientot)
    service.oublier()
  },
  methods: {
    // ── Chargements ───────────────────────────────────────────────────────
    async demarrer() {
      if (this.connecte) {
        try {
          this.moi = await service.lireMoi()
          const p = this.moi.preferences
          if (p) {
            this.theme = p.theme
            this.choix = { pays: p.pays, rubriques: p.rubriques }
            this.gouts = p.gouts
            REGLAGES.traduire = p.traduire
          }
        }
        catch { /* la page se lit aussi sans ces chiffres */ }
      }
      else this.moi = null
      service.lireStats().then((s) => { this.stats = s }).catch(() => {})
      this.chargerAccueil()
      this.recharger()
    },
    async chargerAccueil() {
      try { this.accueil = await service.lireAccueil() }
      catch { this.accueil = { une: null, rendezvous: null, veillees: [], populaires: [], proverbes: [] } }
    },
    parametres() {
      const f = this.filtres
      return {
        tri: this.tri, rubrique: f.rubrique, pays: f.territoire, categorie: f.categorie, peuple: f.peuple,
        ...(this.filtre ? {} : { suitPays: this.paysSuivis, suitRubriques: this.rubSuivies }),
      }
    },
    recharger() {
      this.tour = (this.tour || 0) + 1
      this.fil = { liste: [], suite: 0, avant: '', total: 0, prete: false, enCours: false, erreur: '' }
      return this.plus()
    },
    async plus() {
      const f = this.fil
      if (f.enCours || f.suite === null) return
      f.enCours = true
      f.erreur = ''
      const tour = this.tour
      // Les mêmes choix pour toutes les pages d'un même fil, même si les goûts changent en route.
      if (!f.suite) this.demandeFil = this.parametres()
      try {
        const r = await service.lireSouvenirs({ ...this.demandeFil, avant: f.avant, decalage: f.suite })
        if (tour !== this.tour) return
        f.liste.push(...r.souvenirs.filter((p) => !f.liste.includes(p)))
        Object.assign(f, { suite: r.suite, avant: r.avant, total: r.total })
      }
      catch (e) { f.erreur = e.message }
      f.prete = true
      f.enCours = false
    },
    async relire(id) { return await this.essayer(() => service.lireSouvenir(id), true) },
    async ouvrirPartage() {
      const id = this.requete.s
      if (typeof id !== 'string' || !id) return
      const p = await this.relire(id)
      if (p) this.agrandir(p, 0)
    },
    async chargerParoles(p) {
      const r = await this.essayer(() => service.lireParoles(p.id), true)
      if (r) Object.assign(p, { mots: r.mots, nbMots: r.nbMots, complet: true })
    },

    // ── Compte, messages ──────────────────────────────────────────────────
    connexion() { this.demande = { genre: 'compte' }; this.ouvrir('demande') },
    seConnecter() { this.$emit('connexion') },
    /** Une action de membre : rend sa réponse, ou `undefined` si elle n'a pas eu lieu. */
    async essayer(action, sansCompte) {
      if (!sansCompte && !this.connecte) { this.connexion(); return undefined }
      try { return (await action()) ?? {} }
      catch (e) {
        if (e.statut === 401) this.connexion()
        else this.annoncer(e.message)
        return undefined
      }
    },
    annoncer(texte, defaire) {
      this.message = texte
      this.defaire = typeof defaire === 'function' ? defaire : null
      clearTimeout(this.finMessage)
      this.finMessage = setTimeout(() => { this.message = ''; this.defaire = null }, this.defaire ? 6000 : 4200)
    },
    annuler() { const f = this.defaire; this.defaire = null; this.message = ''; f?.() },

    // ── Choix, goûts, couleurs ────────────────────────────────────────────
    garderEtat() {
      try { localStorage.setItem(MEMOIRE, JSON.stringify({ theme: this.theme, ...this.choix, gouts: this.gouts })) } catch { /* mémoire locale fermée */ }
      if (!this.connecte) return
      clearTimeout(this.garderBientot)
      this.garderBientot = setTimeout(() => {
        service.garderPreferences({ traduire: REGLAGES.traduire, theme: this.theme, ...this.choix, gouts: this.gouts }).catch(() => {})
      }, 1200)
    },
    apprendre(p, n) {
      if (!p || p.qui === 'moi') return
      const k = p.rubrique || 'moments'
      this.gouts.r[k] = (this.gouts.r[k] || 0) + n
      for (const x of paysDe(p)) this.gouts.p[x] = (this.gouts.p[x] || 0) + n
      this.garderEtat()
    },
    oublierGouts() {
      this.gouts = { r: {}, p: {} }
      this.garderEtat()
      this.recharger()
      this.annoncer('C’est oublié. « Pour vous » repart de zéro.')
    },
    choisirTheme(t) { this.theme = t; this.couleurs = false; this.garderEtat() },
    suivre(genre, x) {
      const l = this.choix[genre]
      this.choix[genre] = l.includes(x) ? l.filter((y) => y !== x) : [...l, x]
      this.garderEtat()
    },
    raisonDe(p) {
      if (this.filtre || p.qui === 'moi' || !(this.paysSuivis.length + this.rubSuivies.length)) return ''
      const pays = paysDe(p).find((y) => this.paysSuivis.includes(y))
      const x = pays ? this.nomPays(pays) : this.rubSuivies.includes(p.rubrique) && p.type !== 'parole' ? this.tr(rubriqueDe(p.rubrique).nom) : ''
      if (!x) return this.tr('Pour découvrir')
      const choisi = paysDe(p).some((y) => this.choix.pays.includes(y)) || this.choix.rubriques.includes(p.rubrique)
      return this.tr(choisi ? 'Parce que vous suivez : {x}' : 'Parce que vous aimez : {x}', { x })
    },

    // ── Aller ─────────────────────────────────────────────────────────────
    vers: (id) => '/codi-moi' + (id ? '/' + id : ''),
    aller(page) { this.$emit('aller', this.vers(page)) },
    filtrer(f, tri = this.tri) {
      this.filtres = { ...FILTRES_VIDES, ...f }
      this.tri = tri
      this.fermer()
      if (this.page) this.aller('')
      else this.$nextTick(() => document.querySelector('.codimoi .tri')?.scrollIntoView({ block: 'start', behavior: 'smooth' }))
      this.recharger()
    },
    voirRubrique(id) { this.filtrer({ rubrique: id }, 'tout') },
    voirPays(p) { this.filtrer({ territoire: p }, 'tout') },
    chercher() {
      const q = this.mot.trim()
      this.$emit('aller', this.vers('bibliotheque') + (q ? '?q=' + encodeURIComponent(q) : ''))
    },
    jouer(jeu) { this.jeuChoisi = jeu; this.aller('jouer') },
    ouvrirRoyaume(id) { this.$emit('aller', this.vers('temps') + '?royaume=' + id) },
    noterMeilleur(n) { if (this.moi) this.moi.meilleur = n },

    // ── Fenêtres ──────────────────────────────────────────────────────────
    ouvrir(f) { this.ronde = null; this.fenetre = f },
    fermer() {
      this.fenetre = ''
      // L'adresse d'un souvenir partagé ne doit pas le rouvrir au retour.
      if (this.requete.s) this.$emit('aller', this.vers(this.page))
    },
    agrandir(p, i) { this.apprendre(p, 1); this.vu = p; this.image = i || 0; this.ouvrir('theatre') },
    passer(p, taquin) { this.vu = p; this.taquin = taquin || ''; this.ouvrir('partager') },
    ouvrirVeillee(i) { this.veillee = i; this.ouvrir('veillee') },
    composer(depart = {}) {
      if (!this.connecte) return this.connexion()
      this.brouillon = depart
      this.ouvrir('publier')
    },
    raconterRoyaume(r) { this.composer({ rubrique: 'precolonial', lieu: r.pays[0], texte: r.nom + ' : ' }) },
    async publie(p) {
      this.fermer()
      if (this.moi) this.moi.apports += 5
      if (p.veillee) this.chargerAccueil()
      this.filtres = { ...FILTRES_VIDES }
      this.tri = 'tout'
      if (this.page) this.aller('')
      await this.recharger()
      this.fil.liste = [p, ...this.fil.liste.filter((x) => x !== p)]
      this.annoncer(p.etat === 'relecture' ? 'Envoyé. L’équipe le lit avant qu’il paraisse.' : 'Publié. Votre souvenir est en tête du fil.')
    },
    demanderSignalement(cible, id, cacher) { this.demander({ genre: 'signaler', cible, id, cacher }) },
    demanderCorrection(p) { this.demander({ genre: 'corriger', p }) },
    demanderSuppression(p) { this.demander({ genre: 'supprimer', p }) },
    demander(d) {
      if (!this.connecte) return this.connexion()
      this.demande = d
      this.ouvrir('demande')
    },

    // ── Gestes sur un souvenir ────────────────────────────────────────────
    ouvrirRonde(p, x, y) { this.ronde = { p, x, y } },
    async reagir(p, id, e) {
      this.ronde = null
      if (id === 'partage' && !p.miennes.includes(id)) return this.passer(p)
      const deja = p.miennes.includes(id)
      const bouton = (e?.currentTarget || e?.target)?.getBoundingClientRect?.()
      const r = await this.essayer(() => service.reagir(p.id, id, !deja))
      if (!r) return
      Object.assign(p, r, { apport: '' })
      if (deja) return
      this.envoler(id, bouton)
      if (id !== 'pasaime') this.apprendre(p, 2)
      if (reaction(id).famille === 'memoire' && this.moi) this.moi.apports += 1
      if (id === 'cheznous' || id === 'reconnais') p.apport = id
      const mot = {
        appris: 'Noté dans ce que vous avez appris.',
        pasaime: 'C’est noté, et personne d’autre ne le voit. Si c’est inexact ou blessant, ouvrez le menu du souvenir.',
        bizarre: 'Bizarre, vraiment ? Posez votre question juste en dessous.',
      }[id]
      if (mot) this.annoncer(mot)
    },
    envoler(r, b) {
      if (!b || matchMedia('(prefers-reduced-motion: reduce)').matches) return
      const l = Array.from({ length: 5 }, (_, i) => ({ id: Math.random(), r, x: b.left + b.width / 2 - 18, y: b.top, dx: (i - 2) * 34, dy: -130 - (i % 3) * 40, t: 0.9 + (i % 4) * 0.14, a: (i - 2) * 16 }))
      this.envols.push(...l)
      setTimeout(() => { this.envols = this.envols.filter((x) => !l.some((y) => y.id === x.id)) }, 1600)
    },
    async garder(p) {
      const oui = !p.garde
      if ((await this.essayer(() => service.marquer(p.id, 'garde', oui))) === undefined) return
      p.garde = oui
      if (this.moi) this.moi.gardes += oui ? 1 : -1
      if (oui) this.apprendre(p, 3)
      this.annoncer(oui ? 'Gardé dans votre calebasse.' : 'Retiré de votre calebasse.', () => this.garder(p))
    },
    async dire(p, texte, options) {
      const r = await this.essayer(() => service.dire(p.id, texte, options))
      if (!r) return false
      Object.assign(p, { mots: r.mots, nbMots: r.nbMots, complet: true, apport: '' })
      this.apprendre(p, 2)
      if (this.moi) this.moi.apports += options?.apport ? 3 : 1
      this.annoncer(options?.apport ? 'Merci. Votre apport rejoint ce souvenir.' : 'Votre parole est publiée.')
      return true
    },
    async changerAcces(p, a) {
      if (await this.essayer(() => service.modifier(p.id, { acces: a.id }))) this.annoncer('Visible par : ' + a.nom.toLowerCase() + '.')
    },
    retirerDuFil(p) {
      const sans = (l) => l.filter((x) => x !== p)
      this.fil.liste = sans(this.fil.liste)
      if (this.accueil) {
        this.accueil.populaires = sans(this.accueil.populaires)
        this.accueil.proverbes = sans(this.accueil.proverbes)
        if (this.accueil.une === p) this.accueil.une = null
        this.accueil.veillees = this.accueil.veillees.map((v) => ({ ...v, souvenirs: sans(v.souvenirs) })).filter((v) => v.souvenirs.length)
      }
      if (this.vu === p && this.fenetre === 'theatre') this.fermer()
    },

    // ── Rendez-vous ───────────────────────────────────────────────────────
    async venir(p, oui) {
      if ((await this.essayer(() => service.marquer(p.id, 'presence', oui))) === undefined) return
      p.vient = oui
      p.viennent += oui ? 1 : -1
      this.annoncer(oui ? 'Vous êtes inscrit(e).' : 'C’est retiré.')
    },
    agenda(p) {
      const jour = (d) => d.toISOString().slice(0, 10).replace(/-/g, '')
      const debut = new Date(p.donnees.le + 'T12:00:00Z')
      const net = (t) => String(t || '').replace(/([\\,;])/g, '\\$1').replace(/\r?\n/g, '\\n')
      const ics = ['BEGIN:VCALENDAR', 'VERSION:2.0', 'PRODID:-//AfricanS//Codimoi//FR', 'BEGIN:VEVENT', `UID:${p.id}@codimoi`, `DTSTAMP:${jour(new Date())}T000000Z`,
        `DTSTART;VALUE=DATE:${jour(debut)}`, `DTEND;VALUE=DATE:${jour(new Date(+debut + 864e5))}`, 'SUMMARY:' + net(p.titre), 'LOCATION:' + net(p.lieu),
        'DESCRIPTION:' + net([p.donnees.heure, p.texte].filter(Boolean).join(' · ')), 'BEGIN:VALARM', 'TRIGGER:-P1D', 'ACTION:DISPLAY', 'DESCRIPTION:' + net(p.titre), 'END:VALARM', 'END:VEVENT', 'END:VCALENDAR'].join('\r\n')
      const a = document.createElement('a')
      a.href = URL.createObjectURL(new Blob([ics], { type: 'text/calendar' }))
      a.download = 'codimoi-rendez-vous.ics'
      a.click()
      setTimeout(() => URL.revokeObjectURL(a.href), 1000)
      this.annoncer('Ouvrez le fichier téléchargé : le rendez-vous s’ajoute à votre agenda.')
    },
    lienDe: (p) => `${location.origin}/codi-moi?s=${p.id}`,
    async inviter(p) {
      const texte = `${p.titre} : ${p.jour.join(' ')}, ${p.lieu}. On y va ensemble ?`
      try {
        if (navigator.share) return await navigator.share({ title: p.titre, text: texte, url: this.lienDe(p) })
        await navigator.clipboard.writeText(texte + ' ' + this.lienDe(p))
        this.annoncer('Invitation copiée. Collez-la dans un message.')
      }
      catch (e) { if (e.name !== 'AbortError') this.annoncer(texte) }
    },
    correspond: (t, q) => simplifier(t).includes(simplifier(q)),
  },
}
</script>

<template>
  <div class="codimoi" :class="['p-' + (page || 'accueil'), 't-' + theme, { nuit: theme === 'nuit' }]">
    <!-- eslint-disable-next-line vue/no-v-html : dessins livrés avec l'application -->
    <svg width="0" height="0" class="masque" aria-hidden="true"><defs v-html="DESSINS_RONDE"></defs></svg>

    <div class="barre-appli">
      <div class="largeur">
        <NuxtLink class="nom-appli" :to="vers('')">Codimoi</NuxtLink>
        <form class="recherche" role="search" @submit.prevent="chercher">
          <Icone nom="chercher" />
          <input v-model="mot" type="search" maxlength="80" :placeholder="tr('Proverbe, récit, lieu, mot-clé…')" aria-label="Rechercher dans Codimoi" />
        </form>
        <div class="actions">
          <div class="choix-theme">
            <button type="button" class="rond-haut" aria-label="Changer les couleurs" title="Couleurs" :aria-expanded="couleurs" @click="couleurs = !couleurs"><Icone nom="palette" /></button>
            <div v-if="couleurs" class="theme-menu" role="group" aria-label="Couleurs">
              <p>Couleurs</p>
              <button v-for="t in THEMES" :key="t.id" type="button" :aria-pressed="theme === t.id" @click="choisirTheme(t.id)">
                <span class="pastille" :style="{ background: t.fond, borderColor: t.encre }"></span>{{ t.nom }}<Icone v-if="theme === t.id" nom="coche" />
              </button>
            </div>
          </div>
          <button type="button" class="rond-haut" :aria-label="tr('Mes choix')" :title="tr('Mes choix')" @click="ouvrir('choix')"><Icone nom="regler" /></button>
          <button type="button" class="rond-haut" aria-label="C’est quoi Codimoi ?" title="C’est quoi Codimoi ?" @click="ouvrir('aide')"><Icone nom="aide" /></button>
        </div>
      </div>
    </div>

    <div class="trame" :class="{ trois: !page }">
      <aside class="colonne gauche" aria-label="Menu Codimoi">
        <NuxtLink v-if="connecte" class="moi-carte" :to="vers('pagne')" :class="{ actif: page === 'pagne' }">
          <span class="banniere"><img src="/codimoi/kente.webp" alt="" /><span class="voir-pagne">Ma page</span></span>
          <span class="anneau"><Portrait qui="moi" /></span>
          <b class="nom-moi">{{ utilisateur.prenom || 'Vous' }}</b>
          <span class="grade"><Illus nom="baton" />{{ role[0] }}</span>
          <span class="mes-chiffres">
            <span><Icone nom="plume" /><b>{{ apports }}</b>{{ apports > 1 ? 'apports' : 'apport' }}</span>
            <span><Illus nom="calebasse" /><b>{{ moi?.gardes || 0 }}</b>{{ moi?.gardes > 1 ? 'gardés' : 'gardé' }}</span>
            <span><Illus nom="monde" /><b>{{ choix.pays.length }}</b>pays</span>
          </span>
          <span v-if="palier" class="vers-palier">
            <span class="palier-tete"><small>Prochain grade</small><b>{{ palier[0] }}</b></span>
            <span class="jauge-moi"><i :style="{ width: avancee }"></i></span>
            <small>Encore <b>{{ palier[1] - apports }}</b> {{ palier[1] - apports > 1 ? 'apports' : 'apport' }}</small>
          </span>
        </NuxtLink>
        <nav class="nav-rail" aria-label="Codimoi">
          <p class="rail-titre">Explorer</p>
          <NuxtLink v-for="m in MENU.slice(1)" :key="m.id" :to="vers(m.id)" :class="{ actif: page === m.id }" :aria-current="page === m.id ? 'page' : null">
            <span class="tuile-ic"><Illus :nom="m.illus" /></span>
            <span class="txt-nav"><b>{{ tr(m.nom) }}</b><small>{{ tr(m.aide) }}</small></span>
            <Icone nom="suite" class="chevron" />
          </NuxtLink>
        </nav>
      </aside>

      <div :key="page" class="principal">
        <NuxtLink v-if="page" class="retour-page" :to="vers('')"><Icone nom="retour" />Retour à Codimoi</NuxtLink>
        <component :is="ecran" ref="ecran" v-bind="page === 'temps' ? { depart: requete.royaume } : {}" />
      </div>

      <aside v-if="!page" class="colonne droit" aria-label="Autour de Codimoi"><div id="codimoi-droite"></div></aside>
    </div>

    <nav class="pirogue" aria-label="Navigation de Codimoi">
      <NuxtLink v-for="m in MENU.slice(0, 3)" :key="m.id" :to="vers(m.id)" :class="{ actif: page === m.id }" :aria-current="page === m.id ? 'page' : null"><Illus :nom="m.illus" /><span>{{ tr(m.nom) }}</span></NuxtLink>
      <button type="button" aria-label="Publier un souvenir" title="Publier un souvenir" @click="composer()"><Icone nom="plus" /></button>
      <NuxtLink v-for="m in MENU.slice(3)" :key="m.id" :to="vers(m.id)" :class="{ actif: page === m.id }" :aria-current="page === m.id ? 'page' : null"><Illus :nom="m.illus" /><span>{{ tr(m.nom) }}</span></NuxtLink>
      <NuxtLink :to="vers('pagne')" :class="{ actif: page === 'pagne' }"><Portrait qui="moi" /><span>{{ tr('Moi') }}</span></NuxtLink>
    </nav>

    <Ronde v-if="ronde" :x="ronde.x" :y="ronde.y" :sobre="!!ronde.p.sobre" :miennes="ronde.p.miennes" @fermer="ronde = null" @choisir="(id, e) => reagir(ronde.p, id, e)" />
    <p v-if="message" class="annonce" role="status"><span>{{ message }}</span><button v-if="defaire" type="button" class="annuler" @click="annuler">Annuler</button></p>
    <div class="envol" aria-hidden="true"><i v-for="e in envols" :key="e.id" :style="{ left: e.x + 'px', top: e.y + 'px', '--dx': e.dx + 'px', '--dy': e.dy + 'px', '--t': e.t + 's', '--a': e.a + 'deg' }"><Animal :nom="e.r" rond /></i></div>

    <Publier v-if="fenetre === 'publier'" :depart="brouillon" />
    <Theatre v-else-if="fenetre === 'theatre' && vu" :key="vu.id" />
    <Partager v-else-if="fenetre === 'partager' && vu" />
    <Veillee v-else-if="fenetre === 'veillee'" />
    <Choix v-else-if="fenetre === 'choix'" />
    <Aide v-else-if="fenetre === 'aide'" />
    <Demande v-else-if="fenetre === 'demande'" />
  </div>
</template>

<style src="./codimoi.css"></style>
<style src="./site.css"></style>
