<script>
import { corriger, signaler, supprimer } from '../service.js'
import Fenetre from '../composants/Fenetre.vue'

const TITRES = { compte: 'Rejoindre Codimoi', signaler: 'Signaler', corriger: 'Corriger avec une source', supprimer: 'Supprimer ce souvenir ?' }

/** Les petites fenêtres : se connecter, signaler, corriger, supprimer. */
export default {
  components: { Fenetre },
  inject: ['app'],
  data: () => ({ TITRES, motif: '', texte: '', source: '', envoi: false, erreur: '' }),
  computed: { d() { return this.app.demande } },
  methods: {
    async envoyer() {
      this.erreur = ''
      this.envoi = true
      const d = this.d
      try {
        if (d.genre === 'signaler') {
          const r = await signaler(d.cible, d.id, this.motif.trim())
          if (r.masque) d.cacher?.()
          this.app.fermer()
          this.app.annoncer(r.masque ? 'Merci. C’est masqué, l’équipe vérifie.' : 'Merci. L’équipe va regarder.')
        }
        else if (d.genre === 'corriger') {
          await corriger(d.p.id, { texte: this.texte.trim(), source: this.source.trim() })
          this.app.fermer()
          this.app.annoncer('Merci. L’équipe lit votre correction et vous répond.')
        }
        else {
          await supprimer(d.p.id)
          this.app.fermer()
          this.app.retirerDuFil(d.p)
          this.app.annoncer('Souvenir supprimé.')
        }
      }
      catch (e) { this.erreur = e.message }
      this.envoi = false
    },
  },
}
</script>

<template>
  <Fenetre :titre="TITRES[d.genre]" classe="demande">
    <div v-if="d.genre === 'compte'" class="corps"><p>Il faut un compte AfricanS pour publier, réagir ou garder un souvenir. Lire reste ouvert à tous.</p><button type="button" class="bouton grand plein" data-premier @click="app.seConnecter()">Se connecter</button><NuxtLink class="lien" to="/register">Créer un compte</NuxtLink></div>
    <form v-else class="corps" @submit.prevent="envoyer">
      <template v-if="d.genre === 'signaler'">
        <p>{{ d.cible === 'photo' ? 'Vous êtes sur cette photo et vous ne voulez pas y paraître ? Elle est masquée le temps que l’équipe vérifie.' : 'Dites à l’équipe ce qui ne va pas. Votre nom n’est pas montré à l’auteur.' }}</p>
        <label class="champ-prov">{{ d.cible === 'photo' ? 'Où êtes-vous sur la photo ? (facultatif)' : 'Pourquoi ?' }}<textarea v-model="motif" rows="3" maxlength="400" :required="d.cible !== 'photo'"></textarea></label>
      </template>
      <template v-else-if="d.genre === 'corriger'">
        <label class="champ-prov">Ce qu’il faut corriger<textarea v-model="texte" rows="4" maxlength="1000" required></textarea></label>
        <label class="champ-prov">Votre source<input v-model="source" type="text" maxlength="300" placeholder="Livre, archive, adresse d’une page…" required /></label>
      </template>
      <p v-else>« {{ d.p.titre }} » disparaîtra pour tout le monde, avec ses photos et les paroles laissées dessous. C’est définitif.</p>
      <p v-if="erreur" role="alert" class="alerte">{{ erreur }}</p>
      <div class="boutons"><button class="bouton grand plein" :disabled="envoi" :data-premier="d.genre === 'supprimer' ? null : ''">{{ envoi ? 'Un instant…' : d.genre === 'supprimer' ? 'Supprimer' : 'Envoyer' }}</button><button type="button" class="lien" @click="app.fermer()">Annuler</button></div>
    </form>
  </Fenetre>
</template>
