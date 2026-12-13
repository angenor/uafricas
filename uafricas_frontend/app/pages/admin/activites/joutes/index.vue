<script setup lang="ts">
/**
 * Joutes de la « Bataille des alliances » (feature 017) : deux peuples alliés
 * s'affrontent en trois manches de répliques. Une joute naît en brouillon.
 */
import {
  CLASSES_ETAT_JOUTE,
  LIBELLES_ETAT_JOUTE,
  NOMBRE_MANCHES_JOUTE,
  localVersIsoUtc,
  messageErreurAlliance,
  peupleDuCamp,
  type AllianceAPI,
  type JouteAdminAPI,
} from '~/composables/useAdminAlliances'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { listerJoutes, listerAlliances, creerJoute } = useAdminAlliances()

const joutes = ref<JouteAdminAPI[]>([])
const alliances = ref<AllianceAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    joutes.value = await listerJoutes()
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e, 'Impossible de charger les joutes.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

// ── Création ────────────────────────────────────────────
const creationOuverte = ref(false)
const enCours = ref(false)
const erreurCreation = ref('')
const form = ref({
  alliance_id: '',
  titre: '',
  ouverture: '',
  duree_manche_heures: 24 as number | null,
  defis: Array.from({ length: NOMBRE_MANCHES_JOUTE }, () => ''),
})

const ouvrirCreation = async () => {
  erreurCreation.value = ''
  form.value = {
    alliance_id: '',
    titre: '',
    ouverture: '',
    duree_manche_heures: 24,
    defis: Array.from({ length: NOMBRE_MANCHES_JOUTE }, () => ''),
  }
  creationOuverte.value = true
  try {
    alliances.value = await listerAlliances()
    if (alliances.value.length === 1) form.value.alliance_id = alliances.value[0]!.id
  }
  catch (e) {
    erreurCreation.value = messageErreurAlliance(e, 'Impossible de charger les alliances.')
  }
}

const creer = async () => {
  if (!form.value.ouverture) {
    erreurCreation.value = 'Indiquez la date d\'ouverture.'
    return
  }
  enCours.value = true
  erreurCreation.value = ''
  try {
    const j = await creerJoute({
      alliance_id: form.value.alliance_id,
      titre: form.value.titre,
      ouverture_at: localVersIsoUtc(form.value.ouverture),
      duree_manche_heures: form.value.duree_manche_heures || null,
      defis: form.value.defis,
    })
    if (j) await navigateTo(`/admin/activites/joutes/${j.joute.id}`)
  }
  catch (e) {
    erreurCreation.value = messageErreurAlliance(e, 'La joute n\'a pas pu être créée.')
  }
  finally {
    enCours.value = false
  }
}

const dateLisible = (iso: string) =>
  new Date(iso).toLocaleString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric', hour: '2-digit', minute: '2-digit' })
</script>

<template>
  <div>
    <AdminPageHeader titre="Joutes" sous-titre="Bataille des alliances : trois manches de répliques entre deux peuples alliés">
      <template #actions>
        <NuxtLink to="/admin/activites/alliances" class="btn btn-ghost btn-sm">Alliances</NuxtLink>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle joute
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!joutes.length" class="py-10 text-center text-base-content/60">Aucune joute.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Joute</th>
            <th>Peuples</th>
            <th>Ouverture</th>
            <th class="text-right">Durée</th>
            <th>État</th>
            <th>Vainqueur</th>
            <th class="text-right">Répliques</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="j in joutes" :key="j.id" class="hover">
            <td>
              <NuxtLink :to="`/admin/activites/joutes/${j.id}`" class="link font-medium">{{ j.titre }}</NuxtLink>
            </td>
            <td class="text-sm">{{ j.peuple_a }} / {{ j.peuple_b }}</td>
            <td class="text-xs">{{ dateLisible(j.ouverture_at) }}</td>
            <td class="text-right text-sm">{{ j.duree_manche_heures }} h</td>
            <td><span class="badge badge-sm" :class="CLASSES_ETAT_JOUTE[j.etat]">{{ LIBELLES_ETAT_JOUTE[j.etat] }}</span></td>
            <td class="text-sm">
              <template v-if="j.vainqueur">{{ peupleDuCamp(j.vainqueur, j.peuple_a, j.peuple_b) }}</template>
              <span v-else-if="j.close_at" class="text-base-content/60">Égalité</span>
              <span v-else class="text-base-content/50">—</span>
            </td>
            <td class="text-right text-sm">
              <span v-if="j.en_attente" class="badge badge-warning badge-sm mr-1" :title="`${j.en_attente} en attente`">{{ j.en_attente }} en attente</span>
              <span>{{ j.publiees }} publiée{{ j.publiees > 1 ? 's' : '' }}</span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex max-w-2xl flex-col gap-4" @submit.prevent="creer">
        <h3 class="text-lg font-bold">Nouvelle joute</h3>
        <div v-if="erreurCreation" class="alert alert-error text-sm" role="alert">{{ erreurCreation }}</div>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Alliance *</span>
          <select v-model="form.alliance_id" required class="select select-bordered select-sm w-full">
            <option value="" disabled>Choisir une alliance</option>
            <option v-for="a in alliances" :key="a.id" :value="a.id">{{ a.peuple_a }} / {{ a.peuple_b }}</option>
          </select>
          <span v-if="!alliances.length" class="mt-1 text-xs text-base-content/60">
            Aucune alliance : <NuxtLink to="/admin/activites/alliances" class="link">créez-en une</NuxtLink> d'abord.
          </span>
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Titre *</span>
          <input v-model="form.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full" placeholder="Sérères contre Peuls">
        </label>
        <div class="grid gap-4 sm:grid-cols-2">
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Ouverture *</span>
            <input v-model="form.ouverture" type="datetime-local" required class="input input-bordered input-sm w-full">
            <span class="mt-1 text-xs text-base-content/60">Heure locale ; la première manche s'ouvre à cette date.</span>
          </label>
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Durée d'une manche (heures)</span>
            <input v-model.number="form.duree_manche_heures" type="number" min="12" max="72" class="input input-bordered input-sm w-full">
            <span class="mt-1 text-xs text-base-content/60">De 12 à 72 heures.</span>
          </label>
        </div>
        <label v-for="(_, i) in form.defis" :key="i" class="flex flex-col">
          <span class="label-text mb-1 font-medium">Défi de la manche {{ i + 1 }} *</span>
          <textarea v-model="form.defis[i]" rows="2" required class="textarea textarea-bordered textarea-sm w-full" />
        </label>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours || !form.alliance_id">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
