<template>
<section class="commentaires" aria-label="Commentaires">
  <form novalidate @submit.prevent="publier"><img :src="photo" alt="" width="44" height="44"><input v-model="texte" type="text" maxlength="240" aria-label="Votre commentaire" placeholder="Un mot utile et respectueux…" @input="erreur = ''"><button type="submit" class="bouton plein" :disabled="envoi">Publier</button></form>
  <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
  <Feuillets v-if="liste.length" :liste="liste" :hauteur="132" :largeur="330" :colonnes="2"><template #default="{ vus }"><article v-for="c in vus" :key="c.id"><header><img :src="c.photo" alt="" width="36" height="36"><span><b>{{ c.auteur }}</b><small>{{ date(c.le) }}</small></span><button v-if="c.mien || responsable" type="button" class="lien" @click="$emit('retirer', c)">Retirer</button><button v-else type="button" class="lien" @click="$emit('signaler', c)">Signaler</button></header><p>{{ c.texte }}</p></article></template></Feuillets>
  <p v-else class="vide serif">Soyez la première personne à écrire.</p>
</section>
</template>

<script>
import Icone from './Icone.vue';
import Feuillets from './Feuillets.vue';

export default {
  components: { Icone, Feuillets },
  props: { liste: { type: Array, required: true }, photo: { type: String, default: '' }, responsable: Boolean, envoi: Boolean },
  emits: ['ecrire', 'retirer', 'signaler'],
  data: () => ({ texte: '', erreur: '' }),
  methods: {
    date(le) { return new Date(le + 'T12:00').toLocaleDateString('fr-FR', { day: 'numeric', month: 'long' }); },
    publier() {
      const t = this.texte.trim();
      if (t.length < 3) { this.erreur = 'Écrivez votre commentaire.'; return; }
      this.$emit('ecrire', t);
      this.texte = this.erreur = '';
    },
  },
};
</script>
