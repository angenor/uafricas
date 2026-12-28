<script>
import { commun, initiales, paysDe } from '../outils.js'
import { lireAmis, lireSouvenirs } from '../service.js'
import CarteFonds from '../composants/CarteFonds.vue'
import Icone from '../composants/Icone.vue'
import Illus from '../composants/Illus.vue'
import Photo from '../composants/Photo.vue'
import Portrait from '../composants/Portrait.vue'

export default {
  components: { CarteFonds, Icone, Illus, Photo, Portrait },
  mixins: [commun],
  inject: ['app'],
  data: () => ({ onglet: 'aider', onglets: [['aider', 'À faire'], ['miens', 'Mes souvenirs'], ['gardes', 'Gardés'], ['amis', 'Mes ami(e)s']], liste: [], suite: null, avant: '', amis: [], enCours: false, erreur: '' }),
  computed: {
    sansPays() {
      const l = (this.app.accueil?.proverbes || []).filter((p) => !paysDe(p).length)
      return l[Math.floor(Date.now() / 864e5) % l.length]
    },
  },
  watch: { onglet: 'ouvrir' },
  methods: {
    initiales,
    ouvrir() {
      this.liste = []
      this.suite = 0
      this.avant = ''
      this.erreur = ''
      this.enCours = false
      if (this.onglet !== 'aider') this.plus()
    },
    async plus() {
      if (this.enCours) return
      this.enCours = true
      const o = this.onglet
      try {
        if (o === 'amis') this.amis = await lireAmis()
        else {
          const r = await lireSouvenirs({ tri: o, avant: this.avant, decalage: this.suite, limite: 24 })
          if (o !== this.onglet) return
          this.liste.push(...r.souvenirs)
          this.suite = r.suite
          this.avant = r.avant
        }
      }
      catch (e) { if (o === this.onglet) this.erreur = e.message }
      if (o === this.onglet) this.enCours = false
    },
  },
}
</script>

<template>
  <div v-if="!app.connecte" class="largeur moi rien"><Illus nom="calebasse" /><h1 class="serif" tabindex="-1">Votre page vous attend</h1><p>Vos souvenirs, ce que vous gardez, vos pays : tout se retrouve ici une fois connecté(e).</p><button type="button" class="pilule ocre" @click="app.seConnecter()">Se connecter</button></div>
  <div v-else class="largeur moi">
    <section class="profil">
      <div class="profil-couverture"><img src="/codimoi/kente.webp" alt="" /></div>
      <div class="profil-tete">
        <span class="profil-anneau"><Portrait qui="moi" /></span>
        <div class="profil-nom">
          <h1 tabindex="-1">{{ [app.utilisateur.prenom, app.utilisateur.nom].filter(Boolean).join(' ') }}</h1>
          <p v-if="membre('moi').ville || app.choix.pays.length"><Icone nom="lieu" />{{ [membre('moi').ville, app.choix.pays.length && 'attaché(e) à ' + app.choix.pays.map(nomPays).join(', ')].filter(Boolean).join(' · ') }}</p>
          <span class="grade"><Illus nom="baton" />{{ app.role[0] }}</span>
        </div>
        <button type="button" class="pilule profil-choix" @click="app.ouvrir('choix')"><Icone nom="regler" />{{ tr('Mes choix') }}</button>
      </div>
      <div class="profil-chiffres"><span><Icone nom="plume" /><b>{{ app.apports }}</b>{{ app.apports > 1 ? 'apports' : 'apport' }}</span><span><Illus nom="calebasse" /><b>{{ app.moi?.gardes || 0 }}</b>{{ app.moi?.gardes > 1 ? 'gardés' : 'gardé' }}</span><span><Illus nom="monde" /><b>{{ app.choix.pays.length }}</b>pays suivis</span></div>
    </section>
    <section v-if="app.palier" class="profil-palier"><span class="palier-medaille" aria-hidden="true"><Illus nom="pagne" /></span><div><p class="palier-titre">Prochain grade : <b>{{ app.palier[0] }}</b></p><span class="jauge"><i :style="{ width: app.avancee }"></i></span><p>Encore <b>{{ accorder(app.palier[1] - app.apports, 'apport') }}</b>.</p><small>Un souvenir publié, une parole, une réaction de mémoire : chacun compte.</small></div></section>
    <div class="lentilles" role="group" aria-label="Choisir une partie"><button v-for="o in onglets" :key="o[0]" type="button" :aria-pressed="onglet === o[0]" @click="onglet = o[0]">{{ o[1] }}</button></div>
    <section v-if="onglet === 'aider'" class="utiles">
      <button type="button" @click="app.filtrer({}, 'identifier')"><Photo nom="indigo" /><b>Reconnaissez-vous ce lieu ?</b><span>Des photos attendent un nom</span></button>
      <button v-if="sansPays" type="button" @click="app.agrandir(sansPays, 0)"><span class="dicton-moi">{{ contenu(sansPays, 'titre') }}</span><b>D’où vient ce proverbe ?</b><span>Son pays n’est pas indiqué</span></button>
      <button type="button" @click="app.jouer('carte')"><span class="etoffe nuit-mini"><Illus nom="carte" /></span><b>Le défi du jour</b><span>{{ app.moi?.meilleur ? 'Votre meilleur score : ' + app.moi.meilleur : 'Cinq royaumes à situer' }}</span></button>
      <button type="button" @click="app.aller('coffre')"><span class="etoffe"><Illus nom="coffre" /></span><b>Mettre une photo à l’abri</b><span>Dans le coffre familial</span></button>
    </section>
    <p v-else-if="erreur" class="rien" role="alert">{{ erreur }} <button type="button" class="pilule" @click="ouvrir">Réessayer</button></p>
    <section v-else-if="onglet === 'amis'">
      <div class="amis"><NuxtLink v-for="m in amis" :key="m.id" :to="'/profil/' + m.id"><span class="portrait"><img v-if="m.photo" :src="m.photo" alt="" loading="lazy" /><b v-else>{{ initiales(m.nom) }}</b></span><b>{{ m.nom }}</b><span>{{ m.ville }}</span></NuxtLink></div>
      <div v-if="!enCours && !amis.length" class="rien"><Illus nom="alliance" /><p class="serif">Vos ami(e)s d’AfricanS paraîtront ici.</p><NuxtLink class="pilule ocre" to="/profil">Trouver des membres</NuxtLink></div>
    </section>
    <section v-else>
      <div v-if="!enCours && !liste.length" class="rien"><Illus nom="calebasse" /><p class="serif">{{ onglet === 'miens' ? 'Votre premier souvenir vous attend.' : 'Touchez la calebasse d’un souvenir pour le garder ici.' }}</p><button v-if="onglet === 'miens'" type="button" class="pilule ocre" @click="app.composer()">{{ tr('Publier un souvenir') }}</button></div>
      <div class="rayon"><CarteFonds v-for="p in liste" :key="p.id" :p="p" /></div>
      <button v-if="suite && liste.length" type="button" class="bouton contour suite" :disabled="enCours" @click="plus">En voir plus</button>
    </section>
  </div>
</template>
