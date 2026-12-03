<script setup lang="ts">
/**
 * Journées d'un pays (feature 019) : un jour, un pays à l'honneur, et le score
 * de jeu multiplié sur ses épreuves. Une journée naît en brouillon ; une seule
 * journée publiée par date.
 */
import type { ConcoursAdminAPI } from '~/composables/useAdminConcours'
import { messageErreurDirect, type PaysDirect } from '~/composables/useAdminDirect'
import {
  CLASSES_ETAT_EVENEMENT,
  LIBELLES_ETAT_EVENEMENT,
  LIBELLES_PHASE_JOURNEE,
  journeeFormVide,
  jourLisible,
  nettoyerJourneeForm,
  phaseJournee,
  verifierJourneeForm,
  type JourneeAdminAPI,
} from '~/composables/useAdminJeuEvenements'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const api = useAdminJeuEvenements()

const journees = ref<JourneeAdminAPI[]>([])
const pays = ref<PaysDirect[]>([])
const concours = ref<ConcoursAdminAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    journees.value = (await api.listerJournees()).sort((a, b) => b.jour.localeCompare(a.jour))
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Impossible de charger les journées.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(() => {
  charger()
  // Titres des concours éclairs ; une panne ici ne bloque pas la liste.
  api.listerConcours().then((c) => { concours.value = c }).catch(() => {})
})

const titreConcours = (id: string | null) => (id ? concours.value.find(c => c.id === id)?.titre ?? 'Concours' : null)

// ── Création ────────────────────────────────────────────
const creationOuverte = ref(false)
const enCours = ref(false)
const erreurCreation = ref('')
const form = ref(journeeFormVide())

const ouvrirCreation = async () => {
  erreurCreation.value = ''
  form.value = journeeFormVide()
  creationOuverte.value = true
  if (pays.value.length) return
  try {
    const [p, c] = await Promise.all([api.listerPays(), concours.value.length ? concours.value : api.listerConcours()])
    pays.value = p
    concours.value = c
  }
  catch (e) {
    erreurCreation.value = messageErreurDirect(e, 'Impossible de charger les pays et les concours.')
  }
}

const creer = async () => {
  const invalide = verifierJourneeForm(form.value)
  if (invalide) {
    erreurCreation.value = invalide
    return
  }
  enCours.value = true
  erreurCreation.value = ''
  try {
    const j = await api.creerJournee(nettoyerJourneeForm(form.value))
    if (j) await navigateTo(`/admin/activites/journees/${j.id}`)
  }
  catch (e) {
    erreurCreation.value = messageErreurDirect(e, 'La journée n\'a pas pu être créée.')
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Journées d'un pays" sous-titre="Un jour, un pays à l'honneur : ses épreuves rapportent un score de jeu multiplié">
      <template #actions>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle journée
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!journees.length" class="py-10 text-center text-base-content/60">Aucune journée programmée.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Journée</th>
            <th>Pays</th>
            <th>Jour</th>
            <th class="text-right">Multiplicateur</th>
            <th>Concours éclair</th>
            <th>État</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="j in journees" :key="j.id" class="hover">
            <td>
              <NuxtLink :to="`/admin/activites/journees/${j.id}`" class="link font-medium">{{ j.titre }}</NuxtLink>
              <div class="line-clamp-1 text-xs text-base-content/60">{{ j.accroche }}</div>
            </td>
            <td class="text-sm">{{ j.pays }}</td>
            <td class="text-xs">
              {{ jourLisible(j.jour) }}
              <div class="text-base-content/60">{{ LIBELLES_PHASE_JOURNEE[phaseJournee(j)] }}</div>
            </td>
            <td class="text-right text-sm tabular-nums">× {{ j.multiplicateur }}</td>
            <td class="text-sm">
              <NuxtLink v-if="j.concours_id" :to="`/admin/activites/concours/${j.concours_id}`" class="link">
                {{ titreConcours(j.concours_id) }}
              </NuxtLink>
              <span v-else class="text-base-content/50">—</span>
            </td>
            <td><span class="badge badge-sm" :class="CLASSES_ETAT_EVENEMENT[j.etat]">{{ LIBELLES_ETAT_EVENEMENT[j.etat] }}</span></td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex max-w-3xl flex-col gap-4" @submit.prevent="creer">
        <h3 class="text-lg font-bold">Nouvelle journée d'un pays</h3>
        <div v-if="erreurCreation" class="alert alert-error text-sm" role="alert">{{ erreurCreation }}</div>
        <AdminJeuFormulaireJournee v-model="form" :pays="pays" :concours="concours" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
