<script>
import { ACCES, ICONES_PARTAGE } from '../donnees/interface.js'
import { commun, initiales, simplifier } from '../outils.js'
import { envoyer, lireAmis, reagir, surLeFil } from '../service.js'
import Fenetre from '../composants/Fenetre.vue'
import Icone from '../composants/Icone.vue'

const VERS = [{ id: 'amis', nom: 'Un(e) ami(e)' }, { id: 'famille', nom: 'Ma famille' }, { id: 'afrique', nom: 'Fil AfricanS', dehors: true }, { id: 'lien', nom: 'Copier le lien', dehors: true }]
const RESEAUX = [{ id: 'whatsapp', nom: 'WhatsApp' }, { id: 'instagram', nom: 'Instagram' }, { id: 'tiktok', nom: 'TikTok' }]

/** Envoyer un souvenir : à des ami(e)s par la messagerie, ou au dehors s'il est public. */
export default {
  components: { Fenetre, Icone },
  mixins: [commun],
  inject: ['app'],
  data: () => ({ VERS, RESEAUX, ICONES_PARTAGE, mot: '', choixAmis: false, amis: null, q: '', choisis: [], envoi: false, erreur: '' }),
  computed: {
    p() { return this.app.vu },
    sort() { return this.p.acces === 'public' && (this.p.qui !== 'moi' || this.p.etat === 'publie') },
    prive() {
      if (this.sort) return ''
      return this.p.acces === 'public' ? 'Ce souvenir n’a pas encore paru : il ne peut pas sortir d’AfricanS.' : `Ce souvenir est réservé à « ${ACCES.find((a) => a.id === this.p.acces)?.nom} » : il ne peut pas sortir d’AfricanS.`
    },
    vus() { return (this.amis || []).filter((a) => simplifier(a.nom).includes(simplifier(this.q))) },
  },
  methods: {
    initiales,
    texte() {
      const auteur = this.p.qui !== 'moi' ? ' (' + this.membre(this.p.qui).nom + ')' : ''
      return [this.mot.trim(), `« ${this.app.taquin || this.p.titre} »${auteur}`, 'Sur Codimoi (AfricanS) : ' + this.app.lienDe(this.p)].filter(Boolean).join('\n')
    },
    async compter(canal) {
      if (!this.app.connecte) return
      try { Object.assign(this.p, await reagir(this.p.id, 'partage', true, canal)) } catch { /* le partage a eu lieu ; seul son compte manque */ }
    },
    async vers(v) {
      this.erreur = ''
      if (v.id === 'lien') {
        const l = this.app.lienDe(this.p)
        try { await navigator.clipboard.writeText(l); this.app.annoncer('Lien du souvenir copié.') }
        catch { this.app.annoncer('Le lien : ' + l) }
        await this.compter(v.id)
        return this.app.fermer()
      }
      if (!this.app.connecte) return this.app.connexion()
      if (v.id === 'amis') {
        this.choixAmis = !this.choixAmis
        if (!this.amis) try { this.amis = await lireAmis() } catch (e) { this.erreur = e.message }
        return
      }
      this.poster(v.id, v.id === 'afrique' ? () => surLeFil(this.texte()) : () => envoyer(this.p.id, 'famille', [], this.lettre()), v.id === 'afrique' ? 'Partagé sur le fil AfricanS.' : 'Envoyé à votre famille.')
    },
    lettre() { return [this.mot.trim(), this.app.taquin].filter(Boolean).join('\n').slice(0, 200) },
    auxAmis() { this.poster('amis', () => envoyer(this.p.id, 'amis', this.choisis, this.lettre()), this.choisis.length > 1 ? 'Envoyé à vos ami(e)s.' : 'Envoyé.') },
    async poster(canal, action, merci) {
      this.envoi = true
      try {
        const r = await action()
        if (r?.envoyes === 0) this.erreur = 'Personne parmi ces destinataires ne peut voir ce souvenir : changez d’abord qui peut le voir.'
        else { await this.compter(canal); this.app.fermer(); this.app.annoncer(merci) }
      }
      catch (e) { this.erreur = e.message }
      this.envoi = false
    },
    async reseau(id) {
      const texte = this.texte()
      if (id === 'whatsapp') {
        window.open('https://wa.me/?text=' + encodeURIComponent(texte), '_blank', 'noopener,noreferrer')
        return this.compter(id)
      }
      // Instagram et TikTok n'ouvrent pas de lien : le partage du téléphone, sinon la légende copiée.
      if (navigator.share) {
        try { await navigator.share({ title: this.p.titre, text: texte }); return this.compter(id) }
        catch (e) { if (e.name === 'AbortError') return }
      }
      try { await navigator.clipboard.writeText(texte) } catch { this.erreur = 'La copie est refusée par ce navigateur.'; return }
      this.app.annoncer('Légende copiée. Ouvrez ' + (id === 'tiktok' ? 'TikTok' : 'Instagram') + ' et collez-la avec votre photo.')
      this.compter(id)
    },
  },
}
</script>

<template>
  <Fenetre titre="Partager ce souvenir" classe="passage">
    <div class="corps partage">
      <p class="partage-titre">« {{ app.taquin || contenu(p, 'titre') }} »<small v-if="p.r.partage">Déjà partagé par {{ accorder(p.r.partage, 'personne') }}</small></p>
      <p class="partage-q">À qui l’envoyer ?</p>
      <!-- eslint-disable vue/no-v-html : dessins livrés avec l'application -->
      <div class="vers"><button v-for="v in VERS" :key="v.id" type="button" :disabled="envoi || (v.dehors && !sort)" :aria-expanded="v.id === 'amis' ? choixAmis : null" :class="['v-' + v.id, { fait: (p.canaux || []).includes(v.id) }]" @click="vers(v)"><span class="medaille-vers" v-html="ICONES_PARTAGE[v.id]"></span><b>{{ v.nom }}</b></button></div>
      <!-- eslint-enable vue/no-v-html -->
      <div v-if="choixAmis" class="choix-amis">
        <input v-if="amis?.length > 6" v-model="q" type="search" placeholder="Chercher un(e) ami(e)" aria-label="Chercher un(e) ami(e)" />
        <p v-if="!amis && !erreur" role="status">Un instant…</p>
        <p v-else-if="amis && !amis.length">Vous n’avez pas encore d’ami(e) sur AfricanS. <NuxtLink class="lien" to="/profil">Trouver des membres</NuxtLink></p>
        <label v-for="a in vus" :key="a.id" class="ami-choix"><input v-model="choisis" type="checkbox" :value="a.id" /><span class="portrait"><img v-if="a.photo" :src="a.photo" alt="" /><b v-else>{{ initiales(a.nom) }}</b></span>{{ a.nom }}</label>
        <button v-if="amis?.length" type="button" class="pilule ocre" :disabled="envoi || !choisis.length" @click="auxAmis">Envoyer</button>
      </div>
      <label class="partage-mot">Un petit mot <small>(facultatif)</small><input v-model="mot" type="text" maxlength="140" placeholder="Regarde ce souvenir…" /></label>
      <p v-if="erreur" class="alerte" role="alert">{{ erreur }}</p>
      <template v-if="sort">
        <p class="partage-q">Sur les réseaux</p>
        <div class="vers-reseaux"><button v-for="r in RESEAUX" :key="r.id" type="button" :class="['r-' + r.id, { fait: (p.canaux || []).includes(r.id) }]" @click="reseau(r.id)"><span class="pastille-reseau" aria-hidden="true">{{ r.nom.charAt(0) }}</span>{{ r.nom }}</button></div>
      </template>
      <p v-else class="partage-prive"><Icone nom="cadenas" />{{ prive }}</p>
    </div>
  </Fenetre>
</template>
