<script setup lang="ts">
/**
 * Contes du terroir (feature 027, US3) : la liste des contes, leur état, ce
 * qui attend une relecture, les signalements, et le répertoire des personnages.
 *
 * Un conte « à relire » est approuvé ou publié, mais sa dernière approbation
 * ne porte plus sur le texte actuel : il n'est plus servi aux lecteurs.
 */
import type { ConteAdminListeAPI, PersonnageAdminAPI } from '~/composables/useAdminContes'
import { CLASSES_ETAT_CONTE, LIBELLES_ETAT_CONTE, messageErreurConte } from '~/composables/useAdminContes'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const api = useAdminContes()
const contes = ref<ConteAdminListeAPI[]>([])
const personnages = ref<PersonnageAdminAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    const [c, p] = await Promise.all([api.lister(), api.listerPersonnages()])
    contes.value = c
    personnages.value = p
  }
  catch (e) {
    erreur.value = messageErreurConte(e, 'Impossible de charger les contes.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const creationOuverte = ref(false)
const titre = ref('')
const enCours = ref(false)
const creer = async () => {
  if (!titre.value.trim()) return
  enCours.value = true
  try {
    const r = await api.creer(titre.value.trim())
    await navigateTo(`/admin/activites/contes/${r.id}`)
  }
  catch (e) {
    erreur.value = messageErreurConte(e, 'Le conte n\'a pas pu être créé.')
  }
  finally {
    enCours.value = false
  }
}
const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
</script>

<template>
  <div class="flex flex-col gap-6">
    <AdminPageHeader titre="Contes du terroir" sous-titre="Chaque conte porte sa source et n'est servi qu'après une relecture culturelle">
      <template #actions>
        <NuxtLink to="/admin/activites/contes/relecture" class="btn btn-ghost btn-sm">
          <font-awesome-icon icon="feather" class="mr-1" /> Relecture
        </NuxtLink>
        <button type="button" class="btn btn-primary btn-sm" @click="creationOuverte = true">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouveau conte
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!contes.length" class="py-10 text-center text-base-content/60">Aucun conte pour l'instant.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Conte</th>
            <th>Peuple</th>
            <th class="text-right">Scènes</th>
            <th>État</th>
            <th>Servi aux lecteurs</th>
            <th class="text-right">Signalements</th>
            <th>Modifié</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="c in contes" :key="c.id" class="hover">
            <td><NuxtLink :to="`/admin/activites/contes/${c.id}`" class="link font-medium">{{ c.titre }}</NuxtLink></td>
            <td class="text-sm">{{ c.peuple ?? '—' }}</td>
            <td class="text-right tabular-nums">{{ c.nombre_scenes }}</td>
            <td>
              <span class="badge badge-sm" :class="CLASSES_ETAT_CONTE[c.etat]">{{ LIBELLES_ETAT_CONTE[c.etat] }}</span>
              <span v-if="c.a_relire" class="badge badge-warning badge-sm ml-1">À relire</span>
              <span v-if="c.motif_retrait === 'source'" class="badge badge-error badge-outline badge-sm ml-1">Retiré par la source</span>
            </td>
            <td>
              <span v-if="c.servable" class="text-success"><font-awesome-icon icon="check" /> Oui</span>
              <span v-else class="text-base-content/50">Non</span>
            </td>
            <td class="text-right tabular-nums" :class="c.signalements_ouverts ? 'font-bold text-error' : ''">{{ c.signalements_ouverts }}</td>
            <td class="text-xs">{{ date(c.updated_at) }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div class="card bg-base-100 shadow-sm">
      <div class="card-body">
        <AdminContesRepertoirePersonnages :personnages="personnages" @maj="charger" />
      </div>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex flex-col gap-4" @submit.prevent="creer">
        <h3 class="text-lg font-bold">Nouveau conte</h3>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Titre</span>
          <input v-model="titre" class="input input-bordered w-full input-sm" required>
        </label>
        <p class="text-xs opacity-70">Le conte naît en brouillon. Sa provenance, ses scènes et sa relecture se complètent ensuite.</p>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
