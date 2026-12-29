<script setup lang="ts">
/** Signaler un compte : une fois par membre ; à cinq membres différents, il est suspendu. */
const props = defineProps<{ membre: { id: string, nom: string }, annonce?: string }>()
const emit = defineEmits<{ fermer: [envoye: boolean] }>()
const { x, appel, dire, rater } = useMarche()
const { redirigerVersConnexion } = useAuth()
const MOTIFS = ['arnaque', 'faux_profil', 'imposteur', 'interdit', 'blessant', 'autre']
const motif = ref('')
const envoi = ref(false)
const envoyer = async () => {
  if (!useUserStore().isAuthenticated) return redirigerVersConnexion()
  if (!motif.value) return dire(x('signaler.motif_vide'), true)
  envoi.value = true
  try {
    await appel('POST', `/membres/${props.membre.id}/signaler`, { motif: motif.value, annonce_id: props.annonce ?? null })
    dire(x('signaler.merci'))
    emit('fermer', true)
  }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
</script>

<template>
  <MarcheAzmFenetre :model-value="true" :titre="x('signaler.titre', { nom: membre.nom })" @update:model-value="emit('fermer', false)">
    <form class="form" @submit.prevent="envoyer">
      <label v-for="m in MOTIFS" :key="m" class="coche"><input v-model="motif" type="radio" name="motif" :value="m">{{ x(`signaler.${m}`) }}</label>
      <p class="nt">{{ x('signaler.regle') }}</p>
      <button class="b p" :disabled="envoi">{{ x('commun.envoyer') }}</button>
    </form>
  </MarcheAzmFenetre>
</template>
