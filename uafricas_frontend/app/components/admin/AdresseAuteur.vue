<script setup lang="ts">
/**
 * L'adresse lue dans le document. Seule cette adresse reçoit le code qui rend
 * la fiche à son auteur ; elle n'est jamais montrée aux lecteurs.
 */
interface Adresse { courriel: string | null; source: string | null; ecrit_le: string | null; reconnu_le: string | null; signe: boolean }

const props = defineProps<{ livreId: string }>()
const { adminFetch } = useAdmin()
const url = `/api/admin/librafrica/titres/${props.livreId}/auteur`

const adresse = ref<Adresse | null>(null)
const courriel = ref('')
const source = ref('')
const ecrire = ref(false)
const enCours = ref(false)
const erreur = ref('')
const fait = ref('')

const jour = (d: string) => new Date(d).toLocaleDateString('fr-FR')

const charger = async () => {
  try {
    const { data } = await adminFetch<{ data: Adresse }>(url)
    adresse.value = data
    courriel.value = data.courriel ?? ''
    source.value = data.source ?? ''
  } catch (e: any) {
    erreur.value = e?.data?.error || "L'adresse n'a pas pu être lue."
  }
}

const enregistrer = async () => {
  enCours.value = true
  erreur.value = fait.value = ''
  try {
    await adminFetch(url, { method: 'PUT', body: { courriel: courriel.value.trim(), source: source.value.trim(), ecrire: ecrire.value } })
    fait.value = ecrire.value ? "Adresse enregistrée, message envoyé à l'auteur." : 'Adresse enregistrée.'
    ecrire.value = false
  } catch (e: any) {
    erreur.value = e?.data?.error || "L'adresse n'a pas pu être enregistrée."
  } finally {
    enCours.value = false
  }
  const dit = erreur.value
  await charger()
  erreur.value = dit
}

onMounted(charger)
</script>

<template>
  <section class="card bg-base-100 shadow-sm">
    <form class="card-body gap-3" @submit.prevent="enregistrer">
      <h2 class="font-semibold">Adresse de l'auteur</h2>
      <p class="text-sm text-base-content/70">
        L'adresse écrite dans le document. L'auteur y reçoit un code pour reprendre sa fiche, puis la mettre en ligne lui-même, ou la retirer. Les lecteurs ne la voient jamais.
      </p>
      <p v-if="adresse?.signe" class="text-sm">L'auteur a signé son accord : cette adresse ne sert plus.</p>
      <template v-else-if="adresse">
        <div class="grid gap-3 md:grid-cols-2">
          <label class="form-control">
            <span class="label-text mb-1">Courriel</span>
            <input v-model="courriel" type="email" class="input input-bordered" maxlength="254" >
          </label>
          <label class="form-control">
            <span class="label-text mb-1">Où l'avez-vous lue ?</span>
            <input v-model="source" type="text" class="input input-bordered" :required="!!courriel" maxlength="300" placeholder="Page de garde du mémoire" >
          </label>
        </div>
        <p v-if="adresse.reconnu_le" class="text-sm">L'auteur a repris sa fiche le {{ jour(adresse.reconnu_le) }}. Elle paraîtra quand il aura signé.</p>
        <p v-if="adresse.ecrit_le && courriel.trim() === adresse.courriel" class="text-sm">Message envoyé le {{ jour(adresse.ecrit_le) }}.</p>
        <label v-else class="flex items-center gap-3 text-sm">
          <input v-model="ecrire" type="checkbox" class="checkbox checkbox-sm" >
          Écrire à l'auteur pour lui proposer de reprendre sa fiche (un seul message)
        </label>
        <div><button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Enregistrer l'adresse</button></div>
      </template>
      <p v-if="erreur" role="alert" class="text-sm text-error">{{ erreur }}</p>
      <p v-if="fait" role="status" class="text-sm text-success">{{ fait }}</p>
    </form>
  </section>
</template>
