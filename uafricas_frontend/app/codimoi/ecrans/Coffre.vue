<script>
// Le coffre familial vu depuis Codimoi : les vrais coffres (schéma `coffre`, migrations 59 et 103).
import { ACCES } from '../donnees/interface.js'
import { commun } from '../outils.js'
import { messageErreurCoffre, nomPersonne, useCoffre } from '~/composables/useCoffre'
import Icone from '../composants/Icone.vue'
import Illus from '../composants/Illus.vue'

const RAYONS = [{ id: '', nom: 'Tout' }, { id: 'photo', nom: 'Photos', illus: 'souvenirs' }, { id: 'histoire', nom: 'Histoire', illus: 'cite' }, { id: 'papier', nom: 'Papiers', illus: 'passeport' }]
const DUREES = [[48, '48 heures'], [168, '7 jours'], [720, '30 jours'], [null, 'Jusqu’à ce que je coupe']]
const REPOS = 5 * 60 * 1000
const FORMATS = /^(image\/(jpeg|png|webp)|application\/pdf)$/

export default {
  components: { Icone, Illus },
  mixins: [commun],
  inject: ['app'],
  setup: () => ({ api: useCoffre() }),
  data: () => ({
    RAYONS, DUREES, ACCES_COFFRE: ACCES.filter((a) => ['moi', 'famille'].includes(a.id)),
    pret: false, etat: null, ouvert: false, code: '', encore: '', motDePasse: '', oubli: false, alerte: '', occupe: false,
    recu: false, codeRecu: '', refus: '', recus: [], invite: null,
    coffres: [], id: '', role: '', docs: [], images: {}, rayon: '', personne: '', personnes: [], corbeille: [], corbeilleOuverte: false,
    invitation: null, nouveau: null, donnes: [], journal: [], nomCoffre: '', progression: '',
  }),
  computed: {
    ranges() { return this.docs.filter((d) => !d.en_attente) },
    attente() { return this.docs.filter((d) => d.en_attente) },
    vus() { return this.ranges.filter((d) => (!this.rayon || d.rayon === this.rayon) && (!this.personne || d.personne_id === this.personne)) },
    famille() {
      const m = new Map()
      for (const d of this.ranges) if (d.personne_id) m.set(d.personne_id, { id: d.personne_id, nom: d.personne_nom, n: (m.get(d.personne_id)?.n || 0) + 1 })
      return [...m.values()]
    },
    peutAjouter() { return ['proprietaire', 'contributeur'].includes(this.role) },
    total() { const r = this.etat?.resume || {}; return (r.photo || 0) + (r.histoire || 0) + (r.papier || 0) },
  },
  async created() { if (this.app.connecte) await this.demarrer(); this.pret = true },
  mounted() {
    // Cinq minutes sans geste : le coffre se referme.
    this.veiller = () => {
      clearTimeout(this.repos)
      if (this.ouvert && this.etat?.code) this.repos = setTimeout(this.refermer, REPOS)
    }
    for (const x of ['pointerdown', 'keydown']) addEventListener(x, this.veiller)
  },
  unmounted() {
    clearTimeout(this.repos)
    for (const x of ['pointerdown', 'keydown']) removeEventListener(x, this.veiller)
    this.oublierImages()
  },
  methods: {
    nomPersonne,
    rayonDe: (id) => RAYONS.find((r) => r.id === id),
    dureeDe: (x) => (x.expire_at ? 'jusqu’au ' + new Date(x.expire_at).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }) : 'jusqu’à la coupure'),
    /** Lance une action ; une porte refermée ramène au code. */
    async faire(action, ou = 'annonce') {
      this.occupe = true
      try { return (await action()) ?? {} }
      catch (e) {
        const m = messageErreurCoffre(e)
        if (m.includes('COFFRE_FERME')) this.refermer('Votre coffre s’est refermé. Entrez votre code.')
        else if (ou === 'annonce') this.app.annoncer(m)
        else this[ou] = m
      }
      finally { this.occupe = false }
    },
    async demarrer() {
      const etat = await this.faire(this.api.etatCode, 'alerte')
      if (!etat) return
      this.etat = etat
      this.recus = await this.faire(this.api.accesRecus) || []
      if (etat.code && this.api.estOuvert()) await this.entrer()
    },
    async valider() {
      this.alerte = ''
      if (!this.etat.code || this.oubli) {
        if (this.code !== this.encore) { this.alerte = 'Les deux codes sont différents.'; return }
        if (!(await this.faire(() => this.api.poserCode(this.code, this.motDePasse || undefined), 'alerte'))) return
        this.etat.code = true
      }
      else if (!(await this.faire(() => this.api.ouvrir(this.code), 'alerte'))) { this.code = ''; return }
      this.code = this.encore = this.motDePasse = ''
      this.oubli = false
      await this.entrer()
    },
    async entrer() {
      const r = await this.faire(this.api.mesCoffres)
      if (!r) return
      this.coffres = r.coffres
      this.ouvert = true
      this.veiller?.()
      this.personnes = await this.api.personnesRattachables().catch(() => [])
      if (r.coffres.length) await this.choisir(r.coffres.find((c) => c.id === this.id)?.id || r.coffres[0].id)
    },
    refermer(alerte = '') {
      this.api.fermer()
      this.ouvert = false
      this.oublierImages()
      Object.assign(this, { docs: [], journal: [], donnes: [], corbeille: [], corbeilleOuverte: false, nouveau: null, invitation: null, alerte: typeof alerte === 'string' ? alerte : '' })
      this.api.etatCode().then((e) => { this.etat = e }).catch(() => {})
    },
    async creerCoffre() {
      const r = await this.faire(() => this.api.creerCoffre(this.nomCoffre.trim(), ''))
      if (r) { this.id = r.id; await this.entrer() }
    },
    async choisir(id) {
      this.oublierImages()
      Object.assign(this, { id, role: this.coffres.find((c) => c.id === id).role, rayon: '', personne: '', nouveau: null, invitation: null, corbeilleOuverte: false })
      await this.charger()
    },
    async charger() {
      const docs = await this.faire(() => this.api.documents(this.id))
      if (!docs) return
      this.docs = docs
      this.vignettes(docs, (d) => this.api.ouvrirFichier(d))
      if (this.peutAjouter) this.donnes = await this.api.accesDonnes(this.id).catch(() => [])
      if (this.role === 'proprietaire') this.journal = (await this.api.journal(this.id).catch(() => [])).slice(0, 6)
    },
    // Chaque image est demandée avec le jeton, déchiffrée, puis libérée en quittant.
    async vignettes(docs, lire) {
      const tour = (this.tour = (this.tour || 0) + 1)
      for (const d of docs) {
        if (this.images[d.id] || !d.type_mime.startsWith('image/')) continue
        const u = await lire(d).catch(() => '')
        if (tour !== this.tour) { if (u) URL.revokeObjectURL(u); return }
        if (u) this.images[d.id] = u
      }
    },
    oublierImages() {
      this.tour = (this.tour || 0) + 1
      Object.values(this.images).forEach((u) => URL.revokeObjectURL(u))
      this.images = {}
    },
    async voir(d, lire) {
      const page = d.type_mime === 'application/pdf' ? window.open('', '_blank') : null
      const u = this.images[d.id] || (await this.faire(lire))
      if (!u) { page?.close(); return }
      if (page) { page.location = u; setTimeout(() => URL.revokeObjectURL(u), 60000) }
      else window.open(u, '_blank')
    },
    async deposer(e, envoyer) {
      const l = [...e.target.files]
      e.target.value = ''
      const bons = l.filter((f) => FORMATS.test(f.type) && f.size <= 25 * 1024 * 1024).slice(0, 20)
      let faits = 0
      for (const f of bons) {
        this.progression = `Mise à l’abri : ${faits + 1} sur ${bons.length}`
        if (!(await this.faire(() => envoyer(f)))) break
        faits += 1
      }
      this.progression = ''
      if (bons.length < l.length) this.app.annoncer('Seuls les JPEG, PNG, WebP et PDF de 25 Mo au plus sont acceptés.')
      return faits
    },
    async ajouter(e) {
      const n = await this.deposer(e, (f) => this.api.deposer(this.id, {
        fichier: f, titre: f.name.replace(/\.\w+$/, '').replace(/[_-]+/g, ' ').slice(0, 200) || 'Sans titre', description: '', annee: '', personne_id: this.personne,
        rayon: this.rayon || (f.type === 'application/pdf' ? 'papier' : 'photo'),
      }))
      if (n) await this.charger()
    },
    async modifier(d, corps) {
      const avant = { ...d }
      Object.assign(d, corps)
      if (!(await this.faire(() => this.api.modifierDocument(this.id, d.id, corps)))) Object.assign(d, avant)
    },
    renommer(d, titre) { if (titre.trim() && titre.trim() !== d.titre) this.modifier(d, { titre: titre.trim() }) },
    async jeter(d) {
      if (!(await this.faire(() => this.api.supprimerDocument(this.id, d.id)))) return
      this.app.annoncer('À la corbeille pour 30 jours.', () => this.reprendre(d, 'restaurer'))
      await this.charger()
      if (this.corbeilleOuverte) this.lireCorbeille()
    },
    async lireCorbeille() { this.corbeille = await this.faire(() => this.api.corbeille(this.id)) || [] },
    async reprendre(d, quoi) {
      if (!(await this.faire(() => this.api.reprendre(this.id, d.id, quoi)))) return
      await this.charger()
      if (this.corbeilleOuverte) this.lireCorbeille()
    },
    async publierCopie(d) {
      const u = this.images[d.id]
      if (!u) return
      const b = await (await fetch(u)).blob()
      this.app.composer({ forme: 'photo', texte: d.titre, fichiers: [new File([b], 'souvenir.jpg', { type: b.type })] })
    },
    preparerInvite(d) {
      this.nouveau = null
      this.invitation = { nom: '', ajouter: false, quoi: '', heures: 168, doc: d || null }
      this.$nextTick(() => this.$refs.invitation?.scrollIntoView({ behavior: 'smooth', block: 'center' }))
    },
    async creerInvite() {
      const i = this.invitation
      const r = await this.faire(() => this.api.donnerAcces(this.id, { nom: i.nom.trim(), ajouter: i.ajouter && !i.doc, document_id: i.doc?.id || null, personne_id: i.doc ? null : i.quoi || null, heures: i.heures }))
      if (!r) return
      this.nouveau = r
      this.invitation = null
      this.donnes = await this.api.accesDonnes(this.id).catch(() => this.donnes)
    },
    async copierCode() {
      const x = this.nouveau
      try {
        await navigator.clipboard.writeText(`Code d’accès à mon coffre AfricanS : ${x.code}. À entrer sur ${location.origin}/codi-moi/coffre, « J’ai reçu un code ».`)
        this.app.annoncer('Code copié. Envoyez-le à ' + x.nom + ' par message.')
      }
      catch { this.app.annoncer('Notez le code : ' + x.code) }
    },
    async couper(x) {
      if (!(await this.faire(() => this.api.couperAcces(this.id, x.id)))) return
      this.donnes = this.donnes.filter((y) => y.id !== x.id)
      if (this.nouveau?.id === x.id) this.nouveau = null
      this.app.annoncer('Accès de ' + x.nom + ' coupé. Le code ne marche plus.')
    },
    // ── Invité ────────────────────────────────────────────────────────────
    async entrerInvite() {
      this.refus = ''
      const a = await this.faire(() => this.api.entrerAvecCode(this.codeRecu), 'refus')
      if (a) { this.codeRecu = ''; await this.visiter(a.id) }
    },
    async visiter(id) {
      const r = await this.faire(() => this.api.documentsInvite(id), 'refus')
      if (!r) return
      this.invite = r
      this.vignettes(r.documents, (d) => this.api.fichierInvite(id, d.id))
    },
    sortirInvite() { this.oublierImages(); this.invite = null; this.demarrer() },
    async ajouterInvite(e) {
      const n = await this.deposer(e, (f) => this.api.deposerInvite(this.invite.acces.id, f))
      if (n) this.app.annoncer('Merci. La famille verra vos photos avant de les ranger.')
    },
  },
}
</script>

<template>
  <div class="coffre2">
    <div class="largeur">
      <section v-if="!app.connecte" class="porte2">
        <div class="porte-ic"><Illus nom="coffre" /><span><Icone nom="cadenas" /></span></div>
        <h1 tabindex="-1">Votre coffre familial</h1>
        <p class="porte-sous">Gardez le livre de famille, les actes et les photos anciennes sans les publier. Vous choisissez qui les voit.</p>
        <button type="button" class="pilule ocre" @click="app.seConnecter()">Se connecter</button>
      </section>
      <p v-else-if="!pret" class="porte2" role="status">Un instant…</p>

      <section v-else-if="invite" class="vue-invite">
        <header>
          <span class="ic-invite"><Icone nom="cle" /></span>
          <div>
            <p class="sur-invite">Accès invité · {{ invite.acces.droit === 'ajouter' ? 'voir et ajouter' : 'voir seulement' }} · {{ dureeDe(invite.acces) }}</p>
            <h1 tabindex="-1">Le coffre vous est ouvert, {{ invite.acces.nom }}</h1>
            <p>Vous voyez seulement ce que la famille a choisi de vous montrer. Votre code ne marche qu’avec votre compte.</p>
          </div>
          <button type="button" class="pilule sombre" @click="sortirInvite"><Icone nom="retour" />Sortir</button>
        </header>
        <div class="tirages">
          <article v-for="d in invite.documents" :key="d.id">
            <button type="button" class="cliche" :aria-label="'Ouvrir ' + d.titre" @click="voir(d, () => api.fichierInvite(invite.acces.id, d.id))"><img v-if="images[d.id]" :src="images[d.id]" alt="" /><Illus v-else :nom="rayonDe(d.rayon)?.illus || 'passeport'" /></button>
            <b class="titre-invite">{{ d.titre }}</b><p>{{ [d.personne_nom, d.annee].filter(Boolean).join(', ') }}</p>
          </article>
          <p v-if="!invite.documents.length" class="vide">Rien n’est partagé avec vous pour l’instant.</p>
        </div>
        <label v-if="invite.acces.droit === 'ajouter'" class="pilule ocre ajout-invite"><input type="file" accept="image/jpeg,image/png,image/webp,application/pdf" multiple class="masque" @change="ajouterInvite" /><Icone nom="plus" />{{ progression || 'Ajouter une photo pour la famille' }}</label>
      </section>

      <section v-else-if="etat && !etat.actif" class="porte2"><div class="porte-ic"><Illus nom="coffre" /></div><h1 tabindex="-1">Votre coffre familial</h1><p class="porte-sous">Le coffre n’est pas encore ouvert sur AfricanS. Revenez bientôt.</p></section>

      <section v-else-if="!ouvert" class="porte2">
        <div class="porte-ic"><Illus nom="coffre" /><span><Icone nom="cadenas" /></span></div>
        <h1 tabindex="-1">Votre coffre familial</h1>
        <p class="porte-sous">{{ etat?.code ? (oubli ? 'Choisissez un nouveau code. Le mot de passe de votre compte est demandé.' : 'Fermé à clé. Entrez votre code pour l’ouvrir.') : 'Protégez-le d’abord avec un code à 6 chiffres.' }}</p>
        <ul v-if="etat && total" class="inventaire" aria-label="Ce que contient le coffre"><li v-for="r in RAYONS.slice(1)" :key="r.id"><Illus :nom="r.illus" /><b>{{ etat.resume[r.id] }}</b><span>{{ r.nom }}</span></li></ul>
        <form v-if="etat" class="code-form" @submit.prevent="valider">
          <label v-if="oubli"><span>Mot de passe du compte</span><input v-model="motDePasse" type="password" autocomplete="current-password" /></label>
          <label><span>{{ etat.code && !oubli ? 'Votre code' : 'Choisissez un code' }}</span><input v-model="code" type="password" inputmode="numeric" maxlength="6" autocomplete="off" placeholder="• • • • • •" @input="code = code.replace(/\D/g, '')" /></label>
          <label v-if="!etat.code || oubli"><span>Répétez-le</span><input v-model="encore" type="password" inputmode="numeric" maxlength="6" autocomplete="off" placeholder="• • • • • •" @input="encore = encore.replace(/\D/g, '')" /></label>
          <button class="pilule ocre" :disabled="occupe || code.length < 6"><Icone nom="cadenas" />{{ occupe ? 'Un instant…' : etat.code && !oubli ? 'Ouvrir' : 'Enregistrer mon code' }}</button>
        </form>
        <p v-if="alerte" class="alerte" role="alert">{{ alerte }}</p>
        <button v-if="etat?.code" type="button" class="lien petit" @click="oubli = !oubli; alerte = ''; code = ''">{{ oubli ? 'J’ai retrouvé mon code' : 'Code oublié ?' }}</button>
        <div class="porte-invite">
          <button v-for="a in recus" :key="a.id" type="button" class="lien-invite" @click="visiter(a.id)"><Icone nom="cle" />Rouvrir : {{ a.coffre || 'un coffre partagé' }}</button>
          <button v-if="!recu" type="button" class="lien-invite" @click="recu = true"><Icone nom="cle" />J’ai reçu un code d’accès</button>
          <form v-else class="form-invite" @submit.prevent="entrerInvite">
            <label><span>Code reçu</span><input v-model="codeRecu" type="text" maxlength="9" autocomplete="off" placeholder="XXXX-XXXX" @input="codeRecu = codeRecu.toUpperCase()" /></label>
            <button class="pilule" :disabled="occupe || codeRecu.replace(/[^A-Z0-9]/g, '').length < 8">Entrer</button>
            <button type="button" class="lien" @click="recu = false; refus = ''">Annuler</button>
          </form>
          <p v-if="refus" class="alerte" role="alert">{{ refus }}</p>
        </div>
        <p v-if="total" class="porte-note">On voit ce que le coffre contient, jamais les documents.</p>
      </section>

      <section v-else-if="!coffres.length" class="porte2">
        <div class="porte-ic"><Illus nom="coffre" /></div><h1 tabindex="-1">Un nom pour votre coffre</h1><p class="porte-sous">Vous y rangerez vos photos et vos papiers. Vos proches n’y entrent que sur invitation.</p>
        <form class="code-form" @submit.prevent="creerCoffre"><label><span>Nom du coffre</span><input v-model="nomCoffre" type="text" maxlength="120" placeholder="Famille Konaté" /></label><button class="pilule ocre" :disabled="occupe || !nomCoffre.trim()">Créer</button></form>
      </section>

      <template v-else>
        <header class="coffre-tete">
          <div><h1 tabindex="-1">Le coffre familial</h1><p><Icone nom="cadenas" />Ouvert · se referme seul après 5 minutes sans geste</p></div>
          <div class="boutons">
            <label v-if="peutAjouter" class="pilule ocre"><input type="file" accept="image/jpeg,image/png,image/webp,application/pdf" multiple class="masque" :disabled="!!progression" @change="ajouter" /><Icone nom="plus" />{{ progression || 'Ajouter' }}</label>
            <button type="button" class="pilule sombre" @click="refermer()"><Icone nom="cadenas" />Fermer à clé</button>
          </div>
        </header>
        <div class="coffre-choix">
          <label v-if="coffres.length > 1"><span class="masque">Choisir un coffre</span><select :value="id" @change="choisir($event.target.value)"><option v-for="c in coffres" :key="c.id" :value="c.id">{{ c.nom }}</option></select></label>
          <b v-else>{{ coffres[0].nom }}</b>
          <NuxtLink class="lien petit" :to="'/codi-moi/coffre/' + id">Gérer ce coffre et ses membres</NuxtLink>
        </div>
        <section v-if="attente.length && peutAjouter" class="acces-partages">
          <h2>Proposé par vos invités</h2>
          <ul class="liste-acces"><li v-for="d in attente" :key="d.id"><span class="cliche petit"><img v-if="images[d.id]" :src="images[d.id]" alt="" /></span><span><b>{{ d.titre }}</b><small>{{ d.depose_par_nom }}</small></span><button type="button" class="pilule" @click="reprendre(d, 'accepter')">Ranger</button><button type="button" class="couper" @click="jeter(d)">Refuser</button></li></ul>
        </section>
        <div class="famille-puces" role="group" aria-label="Voir les souvenirs d’une personne">
          <button type="button" :aria-pressed="!personne" @click="personne = ''">Toute la famille</button>
          <button v-for="x in famille" :key="x.id" type="button" :aria-pressed="personne === x.id" @click="personne = personne === x.id ? '' : x.id">{{ x.nom }}<small>{{ x.n }}</small></button>
          <NuxtLink class="lien-arbre" to="/arbre-genealogique"><Illus nom="arbre" />Mon arbre Rootstree</NuxtLink>
        </div>
        <div class="rayons2" role="group" aria-label="Choisir un rayon"><button v-for="r in RAYONS" :key="r.id" type="button" :aria-pressed="rayon === r.id" @click="rayon = r.id">{{ r.nom }}<small>{{ r.id ? ranges.filter((d) => d.rayon === r.id).length : ranges.length }}</small></button></div>
        <div class="tirages">
          <article v-for="d in vus" :key="d.id">
            <button type="button" class="cliche" :aria-label="'Ouvrir ' + d.titre" @click="voir(d, () => api.ouvrirFichier(d))"><img v-if="images[d.id]" :src="images[d.id]" alt="" /><Illus v-else :nom="rayonDe(d.rayon)?.illus || 'passeport'" /></button>
            <template v-if="role === 'proprietaire' || d.depose_par === app.utilisateur.id">
              <input :value="d.titre" type="text" maxlength="200" :aria-label="'Titre de ' + d.titre" @change="renommer(d, $event.target.value)" />
              <label><Icone nom="gens" /><select :value="d.personne_id || ''" :aria-label="'De qui parle ' + d.titre" @change="modifier(d, $event.target.value ? { personne_id: $event.target.value } : { detacher_personne: true, personne_id: null })"><option value="">Personne de l’arbre</option><option v-if="d.personne_id && !personnes.some((p) => p.id === d.personne_id)" :value="d.personne_id">{{ d.personne_nom }}</option><option v-for="p in personnes" :key="p.id" :value="p.id">{{ nomPersonne(p) }}</option></select></label>
              <label v-if="d.depose_par === app.utilisateur.id"><Icone :nom="d.acces === 'moi' ? 'cadenas' : 'coeur'" /><select :value="d.acces" :aria-label="'Qui voit ' + d.titre" @change="modifier(d, { acces: $event.target.value })"><option v-for="a in ACCES_COFFRE" :key="a.id" :value="a.id">{{ a.nom }}</option></select></label>
              <div><button v-if="images[d.id] && d.rayon !== 'papier'" type="button" @click="publierCopie(d)">Publier une copie</button><button v-if="d.acces === 'famille' && peutAjouter" type="button" @click="preparerInvite(d)">Prêter</button><button type="button" @click="jeter(d)">Corbeille</button></div>
            </template>
            <template v-else><b class="titre-invite">{{ d.titre }}</b><p>{{ [d.personne_nom, d.annee].filter(Boolean).join(', ') }}</p></template>
          </article>
          <p v-if="!vus.length" class="vide">Rien ici pour l’instant.<template v-if="peutAjouter"> Ajoutez une première photo.</template></p>
        </div>
        <section v-if="peutAjouter" class="acces-partages">
          <header><div><h2><Icone nom="cle" />Accès partagés</h2><p>Donnez un code à un proche : il voit ce que vous choisissez, pour le temps que vous choisissez.</p></div><button v-if="!invitation && role === 'proprietaire'" type="button" class="pilule ocre" @click="preparerInvite()"><Icone nom="plus" />Inviter quelqu’un</button></header>
          <form v-if="invitation" ref="invitation" class="form-acces" @submit.prevent="creerInvite">
            <p v-if="invitation.doc">Prêter « {{ invitation.doc.titre }} », et rien d’autre.</p>
            <label class="large"><span>Pour qui ?</span><input v-model="invitation.nom" type="text" maxlength="40" placeholder="Prénom et nom" required /></label>
            <template v-if="!invitation.doc">
              <fieldset><legend>Cette personne peut</legend><div class="puces-acces"><button type="button" :aria-pressed="!invitation.ajouter" @click="invitation.ajouter = false">Voir</button><button type="button" :aria-pressed="invitation.ajouter" @click="invitation.ajouter = true">Voir et ajouter</button></div></fieldset>
              <fieldset><legend>Ce qu’elle voit</legend><div class="puces-acces"><button type="button" :aria-pressed="!invitation.quoi" @click="invitation.quoi = ''">Tout ce qui est « Ma famille »</button><button v-for="x in famille" :key="x.id" type="button" :aria-pressed="invitation.quoi === x.id" @click="invitation.quoi = x.id">{{ x.nom }}</button></div></fieldset>
            </template>
            <fieldset><legend>Pendant</legend><div class="puces-acces"><button v-for="t in DUREES" :key="t[1]" type="button" :aria-pressed="invitation.heures === t[0]" @click="invitation.heures = t[0]">{{ t[1] }}</button></div></fieldset>
            <div class="actions-acces"><button class="pilule ocre" :disabled="occupe || !invitation.nom.trim()"><Icone nom="cle" />Créer le code</button><button type="button" class="lien" @click="invitation = null">Annuler</button></div>
          </form>
          <div v-if="nouveau" class="code-cree" role="status"><p>Le code pour <b>{{ nouveau.nom }}</b></p><strong>{{ nouveau.code }}</strong><small>Il ne s’affichera plus. Envoyez-le par message, jamais en public.</small><button type="button" class="pilule" @click="copierCode"><Icone nom="envoyer" />Copier le code</button></div>
          <ul v-if="donnes.length" class="liste-acces"><li v-for="x in donnes" :key="x.id"><span class="ic-invite"><Icone nom="cle" /></span><span><b>{{ x.nom }}</b><small>{{ [x.droit === 'ajouter' ? 'Voir et ajouter' : 'Voir', x.document || x.personne, dureeDe(x), x.ouvert_le ? 'utilisé par ' + (x.compte || 'un membre') : 'pas encore utilisé'].filter(Boolean).join(' · ') }}</small></span><button type="button" class="couper" @click="couper(x)">Couper l’accès</button></li></ul>
          <p v-else-if="!invitation && !nouveau" class="vide-acces">Personne n’a d’accès pour l’instant.</p>
        </section>
        <details v-if="peutAjouter" class="surete2" @toggle="corbeilleOuverte = $event.target.open; corbeilleOuverte && lireCorbeille()"><summary><Icone nom="croix" />Corbeille</summary><ul class="liste-acces"><li v-for="d in corbeille" :key="d.id"><span><b>{{ d.titre }}</b><small>Effacé le {{ new Date(d.efface_le).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }) }}</small></span><button type="button" class="pilule" @click="reprendre(d, 'restaurer')">Reprendre</button></li></ul><p v-if="!corbeille.length" class="vide-acces">Rien à la corbeille.</p></details>
        <details class="surete2">
          <summary><Icone nom="cadenas" />Ce qui protège votre coffre</summary>
          <ul>
            <li><b>Chiffré sur nos serveurs</b>Chaque document a sa propre clé. Il n’a pas d’adresse publique.</li>
            <li><b>Votre code en plus du compte</b>Cinq essais manqués ferment la porte un quart d’heure.</li>
            <li><b>Fermeture automatique</b>Après cinq minutes sans geste.</li>
            <li><b>Corbeille de 30 jours</b>Un document jeté par erreur se reprend.</li>
            <li><b>Code perdu</b>Le mot de passe de votre compte permet d’en choisir un autre.</li>
          </ul>
          <template v-if="journal.length"><h3>Qui est entré</h3><ul class="journal"><li v-for="j in journal" :key="j.id"><span><b>{{ j.utilisateur_id === app.utilisateur.id ? 'Vous' : j.utilisateur_nom || 'Un membre' }}</b> : {{ api.direJournal(j) }}</span><small>{{ quand(j.created_at) }}</small></li></ul></template>
        </details>
      </template>
    </div>
  </div>
</template>
