<script setup lang="ts">
/**
 * Alliances de la « Bataille des alliances » (feature 017) : deux peuples liés
 * par la parenté à plaisanterie. Une alliance porte des joutes ; elle ne se
 * supprime plus tant qu'une joute publiée s'appuie sur elle.
 */
import {
  messageErreurAlliance,
  type AllianceAPI,
  type AllianceForm,
} from '~/composables/useAdminAlliances'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { listerAlliances, creerAlliance, modifierAlliance, supprimerAlliance } = useAdminAlliances()

const alliances = ref<AllianceAPI[]>([])
const chargement = ref(true)
const erreur = ref('')
const message = ref('')

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 4000)
}

const charger = async () => {
  erreur.value = ''
  try {
    alliances.value = await listerAlliances()
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e, 'Impossible de charger les alliances.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

// ── Création / modification ─────────────────────────────
const modaleOuverte = ref(false)
const edition = ref<AllianceAPI | null>(null)
const enCours = ref(false)
const erreurForm = ref('')
const formVide = (): AllianceForm => ({ peuple_a: '', peuple_b: '', description: '', pays: '' })
const form = ref<AllianceForm>(formVide())

const ouvrir = (a: AllianceAPI | null = null) => {
  edition.value = a
  form.value = a
    ? { peuple_a: a.peuple_a, peuple_b: a.peuple_b, description: a.description, pays: a.pays ?? '' }
    : formVide()
  erreurForm.value = ''
  modaleOuverte.value = true
}

const enregistrer = async () => {
  enCours.value = true
  erreurForm.value = ''
  const corps: AllianceForm = { ...form.value, pays: form.value.pays?.trim() || null }
  try {
    if (edition.value) {
      await modifierAlliance(edition.value.id, corps)
      notifier('Alliance enregistrée.')
    }
    else {
      await creerAlliance(corps)
      notifier('Alliance créée.')
    }
    modaleOuverte.value = false
    await charger()
  }
  catch (e) {
    erreurForm.value = messageErreurAlliance(e, 'L\'alliance n\'a pas pu être enregistrée.')
  }
  finally {
    enCours.value = false
  }
}

const supprimer = async (a: AllianceAPI) => {
  if (!confirm(`Supprimer l'alliance « ${a.peuple_a} / ${a.peuple_b} » ?`)) return
  erreur.value = ''
  try {
    await supprimerAlliance(a.id)
    notifier('Alliance supprimée.')
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e, 'L\'alliance n\'a pas pu être supprimée.')
  }
}

const dateLisible = (iso: string) =>
  new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
</script>

<template>
  <div>
    <AdminPageHeader titre="Alliances" sous-titre="Les peuples liés par la parenté à plaisanterie qui s'affrontent en joutes">
      <template #actions>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrir()">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle alliance
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!alliances.length" class="py-10 text-center text-base-content/60">Aucune alliance.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Peuple A</th>
            <th>Peuple B</th>
            <th>Description</th>
            <th>Pays</th>
            <th>Créée le</th>
            <th class="text-right">Actions</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="a in alliances" :key="a.id" class="hover">
            <td class="font-medium">{{ a.peuple_a }}</td>
            <td class="font-medium">{{ a.peuple_b }}</td>
            <td class="max-w-md text-sm"><span class="line-clamp-2">{{ a.description }}</span></td>
            <td class="text-sm">{{ a.pays ?? '—' }}</td>
            <td class="text-xs">{{ dateLisible(a.created_at) }}</td>
            <td class="text-right">
              <div class="flex justify-end gap-1">
                <button type="button" class="btn btn-ghost btn-xs" @click="ouvrir(a)">Modifier</button>
                <button type="button" class="btn btn-ghost btn-xs text-error" @click="supprimer(a)">Supprimer</button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="modaleOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex flex-col gap-4" @submit.prevent="enregistrer">
        <h3 class="text-lg font-bold">{{ edition ? 'Modifier l\'alliance' : 'Nouvelle alliance' }}</h3>
        <div v-if="erreurForm" class="alert alert-error text-sm" role="alert">{{ erreurForm }}</div>
        <div class="grid gap-4 sm:grid-cols-2">
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Peuple A *</span>
            <input v-model="form.peuple_a" type="text" maxlength="80" required class="input input-bordered input-sm w-full" placeholder="Sérères">
          </label>
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Peuple B *</span>
            <input v-model="form.peuple_b" type="text" maxlength="80" required class="input input-bordered input-sm w-full" placeholder="Peuls">
          </label>
        </div>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Description *</span>
          <textarea v-model="form.description" rows="4" required class="textarea textarea-bordered textarea-sm w-full" placeholder="L'origine de l'alliance, ses usages…" />
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Pays</span>
          <input v-model="form.pays" type="text" maxlength="200" class="input input-bordered input-sm w-full" placeholder="Sénégal, Gambie">
        </label>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="modaleOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Enregistrer</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="modaleOuverte = false" />
    </div>
  </div>
</template>
