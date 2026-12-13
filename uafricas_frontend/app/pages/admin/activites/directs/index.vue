<script setup lang="ts">
/**
 * Matchs en direct (feature 018) : deux pays s'affrontent pendant quelques
 * minutes, portés par les soutiens des membres ou par deux créateurs en vidéo.
 * Un match naît en brouillon.
 */
import {
  CLASSES_ETAT_DIRECT,
  LIBELLES_ETAT_DIRECT,
  LIBELLES_FORMAT_MATCH,
  dateLisibleDirect,
  formDepuisMatchSaisie,
  matchSaisieVide,
  messageErreurDirect,
  verifierMatchSaisie,
  type MatchAdminAPI,
  type PaysDirect,
} from '~/composables/useAdminDirect'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { listerMatchs, listerPays, creerMatch } = useAdminDirect()

const matchs = ref<MatchAdminAPI[]>([])
const pays = ref<PaysDirect[]>([])
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    matchs.value = await listerMatchs()
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Impossible de charger les matchs.')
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
const saisie = ref(matchSaisieVide())

const ouvrirCreation = async () => {
  erreurCreation.value = ''
  saisie.value = matchSaisieVide()
  creationOuverte.value = true
  if (pays.value.length) return
  try {
    pays.value = await listerPays()
  }
  catch (e) {
    erreurCreation.value = messageErreurDirect(e, 'Impossible de charger les pays.')
  }
}

const creer = async () => {
  const invalide = verifierMatchSaisie(saisie.value)
  if (invalide) {
    erreurCreation.value = invalide
    return
  }
  enCours.value = true
  erreurCreation.value = ''
  try {
    const m = await creerMatch(formDepuisMatchSaisie(saisie.value))
    if (m) await navigateTo(`/admin/activites/directs/${m.id}`)
  }
  catch (e) {
    erreurCreation.value = messageErreurDirect(e, 'Le match n\'a pas pu être créé.')
  }
  finally {
    enCours.value = false
  }
}

const vainqueur = (m: MatchAdminAPI) => (m.vainqueur === 'a' ? m.pays_a : m.vainqueur === 'b' ? m.pays_b : null)
</script>

<template>
  <div>
    <AdminPageHeader titre="Matchs en direct" sous-titre="Deux pays s'affrontent en direct, portés par les soutiens des membres ou par deux créateurs">
      <template #actions>
        <NuxtLink to="/admin/activites/quiz" class="btn btn-ghost btn-sm">Grand Quiz</NuxtLink>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouveau match
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!matchs.length" class="py-10 text-center text-base-content/60">Aucun match programmé.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Match</th>
            <th>Pays</th>
            <th>Format</th>
            <th>Début</th>
            <th class="text-right">Durée</th>
            <th>État</th>
            <th class="text-right">Score</th>
            <th>Vainqueur</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="m in matchs" :key="m.id" class="hover">
            <td>
              <NuxtLink :to="`/admin/activites/directs/${m.id}`" class="link font-medium">{{ m.titre }}</NuxtLink>
              <div class="text-xs text-base-content/60">{{ m.theme }}</div>
            </td>
            <td class="text-sm">{{ m.pays_a }} / {{ m.pays_b }}</td>
            <td class="text-sm">
              {{ LIBELLES_FORMAT_MATCH[m.format] }}
              <div v-if="m.format === 'createurs'" class="text-xs text-base-content/60">{{ m.createur_a ?? '?' }} / {{ m.createur_b ?? '?' }}</div>
            </td>
            <td class="text-xs">{{ dateLisibleDirect(m.debut_at) }}</td>
            <td class="text-right text-sm">{{ m.duree_minutes }} min</td>
            <td><span class="badge badge-sm" :class="CLASSES_ETAT_DIRECT[m.etat]">{{ LIBELLES_ETAT_DIRECT[m.etat] }}</span></td>
            <td class="text-right text-sm tabular-nums">{{ m.points_a }} – {{ m.points_b }}</td>
            <td class="text-sm">
              <template v-if="vainqueur(m)">{{ vainqueur(m) }}</template>
              <span v-else-if="m.close_at" class="text-base-content/60">Égalité</span>
              <span v-else class="text-base-content/50">—</span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex max-w-3xl flex-col gap-4" @submit.prevent="creer">
        <h3 class="text-lg font-bold">Nouveau match en direct</h3>
        <div v-if="erreurCreation" class="alert alert-error text-sm" role="alert">{{ erreurCreation }}</div>
        <AdminJeuFormulaireMatchDirect v-model="saisie" :pays="pays" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
