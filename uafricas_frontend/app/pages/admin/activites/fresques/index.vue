<script setup lang="ts">
/**
 * Fresques d'Afrique (feature 019) : une carte du continent en pixels, ouverte
 * à tous pendant quelques jours. Une fresque naît en brouillon ; sa silhouette
 * est rasterisée dans le navigateur depuis la carte de la plateforme.
 */
import { dateLisibleDirect, messageErreurDirect } from '~/composables/useAdminDirect'
import {
  CLASSES_ETAT_EVENEMENT,
  LIBELLES_ETAT_EVENEMENT,
  finDeFresque,
  formDepuisFresqueSaisie,
  fresqueSaisieVide,
  verifierFresqueSaisie,
  type FresqueAdminAPI,
} from '~/composables/useAdminJeuEvenements'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const api = useAdminJeuEvenements()

const fresques = ref<FresqueAdminAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    fresques.value = await api.listerFresques()
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Impossible de charger les fresques.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const phase = (f: FresqueAdminAPI) => {
  if (f.etat === 'annulee') return 'Annulée'
  const t = Date.now()
  if (t < new Date(f.debut_at).getTime()) return f.etat === 'brouillon' ? 'À programmer' : 'À venir'
  if (t < finDeFresque(f).getTime()) return f.etat === 'brouillon' ? 'Brouillon jamais publié' : 'Ouverte'
  return 'Terminée'
}

// ── Création ────────────────────────────────────────────
const creationOuverte = ref(false)
const enCours = ref(false)
const erreurCreation = ref('')
const saisie = ref(fresqueSaisieVide())

const ouvrirCreation = () => {
  erreurCreation.value = ''
  saisie.value = fresqueSaisieVide()
  creationOuverte.value = true
}

const creer = async () => {
  const invalide = verifierFresqueSaisie(saisie.value)
  if (invalide) {
    erreurCreation.value = invalide
    return
  }
  enCours.value = true
  erreurCreation.value = ''
  try {
    const f = await api.creerFresque(formDepuisFresqueSaisie(saisie.value))
    if (f) await navigateTo(`/admin/activites/fresques/${f.id}`)
  }
  catch (e) {
    erreurCreation.value = messageErreurDirect(e, 'La fresque n\'a pas pu être créée.')
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Fresques d'Afrique" sous-titre="Chaque membre pose un pixel à la fois, à l'intérieur de la silhouette du continent">
      <template #actions>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle fresque
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!fresques.length" class="py-10 text-center text-base-content/60">Aucune fresque programmée.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Fresque</th>
            <th>Ouverture</th>
            <th class="text-right">Durée</th>
            <th class="text-right">Délai</th>
            <th class="text-right">Dimensions</th>
            <th>État</th>
            <th class="text-right">Poses</th>
            <th class="text-right">Participants</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="f in fresques" :key="f.id" class="hover">
            <td>
              <NuxtLink :to="`/admin/activites/fresques/${f.id}`" class="link font-medium">{{ f.titre }}</NuxtLink>
              <div class="text-xs text-base-content/60">{{ phase(f) }}</div>
            </td>
            <td class="text-xs">{{ dateLisibleDirect(f.debut_at) }}</td>
            <td class="text-right text-sm">{{ f.duree_heures }} h</td>
            <td class="text-right text-sm">{{ f.delai_pose_s }} s</td>
            <td class="text-right text-sm tabular-nums">{{ f.largeur }} × {{ f.hauteur }}</td>
            <td><span class="badge badge-sm" :class="CLASSES_ETAT_EVENEMENT[f.etat]">{{ LIBELLES_ETAT_EVENEMENT[f.etat] }}</span></td>
            <td class="text-right text-sm tabular-nums">{{ f.poses }}</td>
            <td class="text-right text-sm tabular-nums">{{ f.participants }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex max-w-4xl flex-col gap-4" @submit.prevent="creer">
        <h3 class="text-lg font-bold">Nouvelle fresque d'Afrique</h3>
        <div v-if="erreurCreation" class="alert alert-error text-sm" role="alert">{{ erreurCreation }}</div>
        <AdminJeuFormulaireFresque v-model="saisie" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours || !saisie.masque">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
