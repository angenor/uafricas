<script>
import { ACCES, EPOQUES, IDEES_PHOTO, LANGUES, MOTIFS, PROVENANCES } from '../donnees/interface.js'
import { REGIONS } from '../donnees/regions.js'
import { REGLAGES, commun, lienSur } from '../outils.js'
import { publier } from '../service.js'
import ChoixCategorie from '../composants/ChoixCategorie.vue'
import Fenetre from '../composants/Fenetre.vue'
import Icone from '../composants/Icone.vue'
import Illus from '../composants/Illus.vue'
import Portrait from '../composants/Portrait.vue'

const DUREE_VOIX = 90
const vide = () => ({
  // La clé reste la même si l'on réessaie : un envoi coupé n'est pas publié deux fois.
  cle: crypto.randomUUID(), forme: '', texte: '', photos: [], motif: '', rubrique: '', sujet: '', lieu: '', epoque: EPOQUES[0], langue: REGLAGES.langue, acces: 'public',
  mystere: false, droit: false, voix: null, veillee: false, lien: '', lienMien: false, provenance: 'moi', detenteur: '', rendre: false, rive: '',
})

export default {
  components: { ChoixCategorie, Fenetre, Icone, Illus, Portrait },
  mixins: [commun],
  props: { depart: { type: Object, default: () => ({}) } },
  inject: ['app'],
  data: () => ({ ACCES, EPOQUES, IDEES_PHOTO, LANGUES, MOTIFS, PROVENANCES, REGIONS, b: vide(), idee: '', erreur: '', envoi: false, enregistre: 0, peutEnregistrer: !!(navigator.mediaDevices?.getUserMedia && window.MediaRecorder) }),
  computed: {
    lien() { return this.b.lien.trim() ? lienSur(this.b.lien) : null },
    dailleurs() { return !['moi', 'famille'].includes(this.b.provenance) },
    question() { return this.b.forme === 'voix' ? 'De quoi parle votre message ? (facultatif)' : this.rubriqueDe(this.b.rubrique)?.question || (this.b.photos.length ? 'Un mot sur cette photo ? (facultatif)' : 'Racontez, avec vos mots…') },
    fond() { const m = !this.b.photos.length && MOTIFS[this.b.motif]; return m ? { background: m.image + ' ' + m.fond } : null },
  },
  created() {
    const { fichiers, ...d } = this.depart || {}
    Object.assign(this.b, d)
    if (fichiers) this.ajouter(fichiers)
  },
  mounted() {
    if (this.b.forme === 'photo' || this.b.forme === 'mystere') this.$nextTick(() => this.$refs.fichiers?.focus())
  },
  unmounted() {
    this.arreter()
    this.b.photos.forEach((p) => URL.revokeObjectURL(p.url))
    if (this.b.voix) URL.revokeObjectURL(this.b.voix.url)
  },
  methods: {
    ajouter(l) {
      const bons = [...l].filter((f) => /^image\//.test(f.type) && f.type !== 'image/svg+xml')
      const place = 10 - this.b.photos.length
      this.b.photos.push(...bons.slice(0, place).map((fichier) => ({ fichier, url: URL.createObjectURL(fichier) })))
      this.erreur = bons.length > place ? 'Dix photos au plus.' : bons.length < l.length ? 'Ce fichier n’est pas une photo.' : ''
    },
    enlever(i) { URL.revokeObjectURL(this.b.photos[i].url); this.b.photos.splice(i, 1) },
    poserVoix(fichier, nom) {
      if (this.b.voix) URL.revokeObjectURL(this.b.voix.url)
      this.b.voix = fichier ? { fichier, nom, url: URL.createObjectURL(fichier) } : null
    },
    async parler() {
      if (this.enregistre) return this.arreter()
      this.erreur = ''
      let flux
      try { flux = await navigator.mediaDevices.getUserMedia({ audio: true }) }
      catch { this.erreur = 'Le micro est fermé. Autorisez-le, ou choisissez un fichier.'; return }
      const morceaux = []
      const m = new MediaRecorder(flux)
      this.machine = m
      m.ondataavailable = (e) => { if (e.data.size) morceaux.push(e.data) }
      m.onstop = () => {
        flux.getTracks().forEach((t) => t.stop())
        clearInterval(this.montre)
        this.enregistre = 0
        if (morceaux.length) this.poserVoix(new Blob(morceaux, { type: m.mimeType }), 'Votre voix')
      }
      m.start()
      this.enregistre = 1
      this.montre = setInterval(() => { this.enregistre += 1; if (this.enregistre > DUREE_VOIX) this.arreter() }, 1000)
    },
    arreter() { if (this.machine?.state === 'recording') this.machine.stop() },
    choisirIdee(d) {
      this.idee = this.idee === d.nom ? '' : d.nom
      this.b.rubrique = this.idee ? d.rubrique : ''
      this.b.sujet = (this.idee && d.sujet) || ''
    },
    controler() {
      const b = this.b
      if (this.enregistre) return 'Arrêtez d’abord l’enregistrement.'
      if (!b.texte.trim() && !b.photos.length && !b.voix && !this.lien) return 'Écrivez un mot, ajoutez une photo, votre voix ou un lien.'
      if (b.photos.length && !b.droit) return 'Cochez la case d’accord pour publier vos photos.'
      if (this.lien?.erreur) return 'Ce lien n’est pas accepté : vérifiez-le ou retirez-le.'
      if (this.lien && !b.lienMien) return 'Cochez « C’est mon contenu, ou j’ai l’accord » pour le lien.'
      if (b.provenance === 'archive' && !b.detenteur.trim()) return 'Indiquez l’institution qui garde ce document (archives, musée…).'
      return ''
    },
    async envoyer() {
      this.erreur = this.controler()
      if (this.erreur || this.envoi) return
      this.envoi = true
      try { this.app.publie(await publier(this.b)) }
      catch (e) { this.erreur = e.message }
      this.envoi = false
    },
  },
}
</script>

<template>
  <Fenetre :titre="b.veillee ? 'Allumer ma veillée' : 'Publier un souvenir'" classe="publication">
    <form class="feuille-publier" @submit.prevent="envoyer">
      <div class="corps">
        <div class="qui"><Portrait qui="moi" /><div><b>Vous</b><div class="acces-puces" role="group" aria-label="Qui peut voir"><button v-for="a in ACCES" :key="a.id" type="button" :title="a.aide" :aria-pressed="b.acces === a.id" @click="b.acces = a.id"><Icone :nom="a.icone" />{{ a.nom }}</button></div></div></div>
        <p v-if="b.veillee" class="note-prov">Votre veillée reste en haut de Codimoi pendant 24 heures. Le souvenir, lui, reste.</p>
        <div class="feuille" :class="{ teinte: fond }" :style="fond"><textarea v-model="b.texte" rows="3" maxlength="600" :placeholder="question" aria-label="Votre souvenir"></textarea></div>
        <div v-if="b.forme === 'voix'" class="voix-grande">
          <template v-if="peutEnregistrer"><button type="button" class="voix-bulle" :class="{ ecoute: enregistre }" :aria-label="enregistre ? 'Arrêter' : 'Enregistrer ma voix'" @click="parler"><Illus nom="micro" /></button><b role="status">{{ enregistre ? 'J’écoute… ' + enregistre + ' s' : b.voix ? 'Voix ajoutée' : 'Enregistrer ma voix' }}</b></template>
          <small>Un souvenir, un conte, un proverbe… dans votre langue, 90 secondes au plus.</small>
        </div>
        <label class="depot" :class="{ petit: b.photos.length }" @dragover.prevent @drop.prevent="ajouter($event.dataTransfer.files)">
          <input ref="fichiers" type="file" accept="image/*" multiple class="masque" @change="ajouter($event.target.files); $event.target.value = ''" />
          <span v-if="!b.photos.length" class="depot-vide"><span class="depot-bulle"><Illus nom="souvenirs" /></span><b>Ajoutez vos photos</b><small>Jusqu’à 10 · la position GPS est retirée</small></span><span v-else><Icone nom="plus" />Ajouter</span>
        </label>
        <div v-if="b.photos.length" class="apercus"><span v-for="(f, i) in b.photos" :key="f.url"><img :src="f.url" alt="" /><button type="button" aria-label="Retirer cette photo" @click="enlever(i)"><Icone nom="croix" /></button></span></div>
        <label v-if="b.photos.length" class="case"><input v-model="b.droit" type="checkbox" /><span>J’ai le droit de publier ces photos, et les personnes visibles sont d’accord.</span></label>
        <details class="depuis-reseau" :open="!!b.lien">
          <summary><span class="pastilles-reseaux" aria-hidden="true"><i class="r-whatsapp">W</i><i class="r-tiktok">T</i><i class="r-instagram">I</i></span>Depuis WhatsApp, TikTok ou Instagram</summary>
          <p class="aide-reseau">Une photo reçue sur WhatsApp ? Ajoutez-la ci-dessus. Une vidéo TikTok ou Instagram ? Collez son lien :</p>
          <input v-model="b.lien" type="url" inputmode="url" maxlength="300" placeholder="https://www.tiktok.com/@…" aria-label="Lien WhatsApp, TikTok ou Instagram" />
          <p v-if="lien?.erreur" class="lien-non" role="alert">{{ lien.erreur }}</p>
          <template v-else-if="lien"><p class="lien-ok">Lien {{ lien.reseau.nom }} accepté<template v-if="lien.retires"> · {{ accorder(lien.retires, 'pisteur') }} en moins</template></p><label class="case"><input v-model="b.lienMien" type="checkbox" /><span><b>C’est mon contenu, ou j’ai l’accord de la personne</b>Le lien s’ouvre chez {{ lien.reseau.nom }} : AfricanS ne copie pas la vidéo.</span></label></template>
        </details>
        <div class="idees-rangee" role="group" aria-label="Idées de photos"><span class="idees-tete">Une idée ?</span><button v-for="d in IDEES_PHOTO" :key="d.nom" type="button" :aria-pressed="idee === d.nom && b.rubrique === d.rubrique" @click="choisirIdee(d)"><Illus :nom="d.illus" />{{ d.nom }}</button></div>
        <fieldset class="provenance-choix">
          <legend>D’où vient ce souvenir ?</legend>
          <div class="puces-prov"><button v-for="o in PROVENANCES" :key="o.id" type="button" :aria-pressed="b.provenance === o.id" @click="b.provenance = o.id"><span class="bulle-prov"><Portrait v-if="o.id === 'moi'" qui="moi" /><Illus v-else :nom="o.illus" /></span><b>{{ o.nom }}</b></button></div>
          <p class="aide-prov-choisie">{{ PROVENANCES.find((o) => o.id === b.provenance)?.aide }}</p>
          <template v-if="dailleurs">
            <label class="champ-prov">{{ b.provenance === 'archive' ? 'Institution et référence' : 'Comment ce souvenir est arrivé dans votre famille' }}<input v-model="b.detenteur" type="text" maxlength="160" :placeholder="b.provenance === 'archive' ? 'Ex. : archives nationales, musée, mairie… et la cote' : 'Ex. : mon grand-père était administrateur à…'" /></label>
            <label class="case"><input v-model="b.rendre" type="checkbox" /><span><b>Je souhaite rendre ce souvenir</b>Aux familles ou au pays concernés, si on les retrouve.</span></label>
            <p class="note-prov">Votre souvenir portera la mention « Regard d’époque » : la communauté pourra ajouter le point de vue des personnes concernées.</p>
          </template>
        </fieldset>
        <ChoixCategorie v-model="b.rubrique" v-model:sujet="b.sujet" titre="Catégorie (facultatif)" class="cat-publier" discret />
        <details class="precisions" :open="!!b.lieu">
          <summary><Icone nom="plus" />Ajouter des précisions <small>facultatif : lieu, époque, langue, voix</small></summary>
          <div class="champs">
            <label>Lieu<input v-model="b.lieu" type="text" maxlength="80" placeholder="Ville, pays" list="codimoi-pays" /></label>
            <datalist id="codimoi-pays"><template v-for="r in REGIONS" :key="r.nom"><option v-for="x in r.pays" :key="x.code" :value="x.nom"></option></template></datalist>
            <label>Relie aussi un autre pays<select v-model="b.rive"><option value="">Non, un seul pays</option><optgroup v-for="r in REGIONS" :key="r.nom" :label="r.nom"><option v-for="x in r.pays" :key="x.code" :value="x.nom">{{ x.nom }}</option></optgroup></select></label>
            <label>Époque<select v-model="b.epoque"><option v-for="e in EPOQUES" :key="e">{{ e }}</option></select></label>
            <label>Langue du souvenir<select v-model="b.langue"><option v-for="l in LANGUES" :key="l[0]" :value="l[0]">{{ l[1] }}</option><option value="autre">Une autre langue</option></select></label>
          </div>
          <label v-if="b.photos.length" class="case"><input v-model="b.mystere" type="checkbox" /><span><b>Qui reconnaît ?</b>Demander l’aide de la communauté</span></label>
          <button v-if="peutEnregistrer && b.forme !== 'voix'" type="button" class="voix" @click="parler"><Illus nom="micro" /><span><b>{{ enregistre ? 'J’écoute… ' + enregistre + ' s. Touchez pour arrêter' : 'Raconter avec sa voix' }}</b>Dans sa langue, 90 secondes au plus</span></button>
          <label class="lien petit"><input type="file" accept="audio/*" class="masque" @change="poserVoix($event.target.files[0], $event.target.files[0]?.name); $event.target.value = ''" />Choisir un fichier audio</label>
          <div v-if="!b.photos.length" class="etoffes" role="group" aria-label="Fond du texte"><button type="button" :aria-pressed="!b.motif" aria-label="Sans motif" @click="b.motif = ''"></button><button v-for="(m, k) in MOTIFS" :key="k" type="button" :aria-pressed="b.motif === k" :aria-label="m.nom" :title="m.nom" :style="{ background: m.image }" @click="b.motif = k"></button></div>
        </details>
        <div v-if="b.voix" class="voix-prete"><audio :src="b.voix.url" controls></audio><button type="button" class="lien petit" @click="poserVoix(null)">Retirer la voix</button></div>
      </div>
      <footer><p class="charte-mot"><Icone nom="cadenas" />Respect obligatoire : ni insultes, ni contenus sexuels.</p><p role="alert">{{ erreur }}</p><button class="bouton grand plein" :disabled="envoi">{{ envoi ? 'Envoi…' : b.veillee ? 'Allumer' : 'Publier' }}</button></footer>
    </form>
  </Fenetre>
</template>
