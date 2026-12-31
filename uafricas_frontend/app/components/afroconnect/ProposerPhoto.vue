<script setup lang="ts">
/** Une photo pour une fiche du baobab : l'équipe la valide, avec son auteur et ses droits, avant de la montrer. */
const props = defineProps<{ slug: string }>()
const ouverte = defineModel<boolean>({ required: true })
const { x, appel, dire, messageErreur } = useAfroconnect()
const photo = ref<{ fichier: File, url: string } | null>(null)
const credit = ref('')
const erreur = ref('')
const enCours = ref(false)
const oter = () => { if (photo.value) URL.revokeObjectURL(photo.value.url); photo.value = null }
onBeforeUnmount(oter)
const choisir = (e: Event) => {
  const i = e.target as HTMLInputElement
  const p = i.files?.[0]
  i.value = ''
  if (!p) return
  if (!/^image\/(jpeg|png|webp)$/.test(p.type) || p.size > 8 * 1024 * 1024) { erreur.value = x('annoncer.photo_refusee'); return }
  oter(); erreur.value = ''
  photo.value = { fichier: p, url: URL.createObjectURL(p) }
}
const envoyer = async () => {
  if (enCours.value) return
  erreur.value = !photo.value ? x('baobab.photo_manque') : credit.value.trim().length < 2 ? x('baobab.photo_credit') : ''
  if (erreur.value) return
  enCours.value = true
  const corps = new FormData()
  corps.append('credit', credit.value.trim())
  corps.append('photo', photo.value!.fichier)
  try { await appel('POST', `/baobab/${props.slug}/photos`, corps); dire(x('baobab.photo_merci')); ouverte.value = false }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
</script>

<template>
  <AfroconnectFenetre v-model="ouverte" :titre="x('baobab.photo_proposer')">
    <form class="form" novalidate @submit.prevent="envoyer"><p>{{ x('baobab.photo_t') }}</p>
      <label class="choix-photo"><img v-if="photo" :src="photo.url" alt=""><span v-else><MarcheAzmIcone nom="photo" /></span><b>{{ x(photo ? 'annoncer.changer_photo' : 'annoncer.choisir_photo') }}</b><input type="file" accept="image/jpeg,image/png,image/webp" class="sr-only" @change="choisir"></label>
      <label class="ch">{{ x('baobab.photo_droits') }}<input v-model="credit" maxlength="80" :placeholder="x('baobab.photo_droits_ex')"></label>
      <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
      <button class="b p" :disabled="enCours">{{ x(enCours ? 'commun.envoi' : 'baobab.photo_envoyer') }}</button></form>
  </AfroconnectFenetre>
</template>
