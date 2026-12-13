<script setup lang="ts">
/**
 * Batailles photo « Qui l'emporte ? » (feature 016). Une bataille naît en
 * brouillon : on y range ses photos, puis on la publie dans le fil.
 */
import {
  CLASSES_ETAT_BATAILLE,
  LIBELLES_ETAT_BATAILLE,
  messageErreurBataille,
  type BatailleForm,
  type BatailleAdminListeeAPI,
  type EtatBataille,
} from '~/composables/useAdminBatailles'
import { PROJETS_AFRICANS, libelleProjet } from '~/utils/projetsAfricans'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { lister, creer } = useAdminBatailles()

const etat = ref<EtatBataille | ''>('')
const recherche = ref('')
const page = ref(1)
const totalPages = ref(1)
const total = ref(0)
const batailles = ref<BatailleAdminListeeAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    const res = await lister({ etat: etat.value, q: recherche.value.trim(), page: page.value })
    batailles.value = res?.data ?? []
    totalPages.value = Math.max(1, res?.total_pages ?? 1)
    total.value = res?.total ?? 0
  }
  catch (e) {
    erreur.value = messageErreurBataille(e, 'Impossible de charger les batailles.')
  }
  finally {
    chargement.value = false
  }
}

let minuterie: ReturnType<typeof setTimeout> | null = null
watch(recherche, () => {
  if (minuterie) clearTimeout(minuterie)
  minuterie = setTimeout(() => { page.value = 1; charger() }, 300)
})
watch(etat, () => { page.value = 1; charger() })
watch(page, charger)
onMounted(charger)

// ── Création ────────────────────────────────────────────
const creationOuverte = ref(false)
const enCours = ref(false)
const erreurCreation = ref('')
const formVide = (): BatailleForm => ({ titre: '', question: 'Qui l\'emporte ?', duree_manche_heures: 24, projet_servi: null })
const form = ref<BatailleForm>(formVide())

const ouvrirCreation = () => {
  form.value = formVide()
  erreurCreation.value = ''
  creationOuverte.value = true
}

const creerBataille = async () => {
  enCours.value = true
  erreurCreation.value = ''
  try {
    const b = await creer({
      ...form.value,
      duree_manche_heures: form.value.duree_manche_heures || null,
      projet_servi: form.value.projet_servi || null,
    })
    if (b) await navigateTo(`/admin/activites/batailles/${b.bataille.id}`)
  }
  catch (e) {
    erreurCreation.value = messageErreurBataille(e, 'La bataille n\'a pas pu être créée.')
  }
  finally {
    enCours.value = false
  }
}

const dateLisible = (iso: string) =>
  new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
</script>

<template>
  <div>
    <AdminPageHeader titre="Batailles photo" sous-titre="« Qui l'emporte ? » : une photo tenante, un challenger, la communauté tranche">
      <template #actions>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle bataille
        </button>
      </template>
    </AdminPageHeader>

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <select v-model="etat" class="select select-bordered select-sm" aria-label="État">
        <option value="">Tous les états</option>
        <option v-for="(libelle, code) in LIBELLES_ETAT_BATAILLE" :key="code" :value="code">{{ libelle }}</option>
      </select>
      <input v-model="recherche" type="search" class="input input-bordered input-sm w-64" placeholder="Rechercher un titre…" aria-label="Recherche">
      <span class="ml-auto text-sm text-base-content/60">{{ total }} bataille{{ total > 1 ? 's' : '' }}</span>
    </div>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!batailles.length" class="py-10 text-center text-base-content/60">Aucune bataille.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Bataille</th>
            <th>État</th>
            <th class="text-right">Photos</th>
            <th>Manche en cours</th>
            <th>Créée le</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="b in batailles" :key="b.id" class="hover">
            <td>
              <NuxtLink :to="`/admin/activites/batailles/${b.id}`" class="link font-medium">{{ b.titre }}</NuxtLink>
              <div v-if="b.projet_servi" class="text-xs text-base-content/60">Projet {{ b.projet_servi }} · {{ libelleProjet(b.projet_servi) }}</div>
            </td>
            <td><span class="badge badge-sm" :class="CLASSES_ETAT_BATAILLE[b.etat]">{{ LIBELLES_ETAT_BATAILLE[b.etat] }}</span></td>
            <td class="text-right">{{ b.photos }}</td>
            <td class="text-sm">
              <template v-if="b.manche_numero">
                Manche {{ b.manche_numero }} · {{ b.voix_manche ?? 0 }} voix
              </template>
              <span v-else class="text-base-content/50">—</span>
            </td>
            <td class="text-xs">{{ dateLisible(b.created_at) }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="totalPages > 1" class="mt-4 flex justify-center">
      <div class="join">
        <button type="button" class="btn join-item btn-sm" :disabled="page <= 1" @click="page--">«</button>
        <button type="button" class="btn join-item btn-sm pointer-events-none">Page {{ page }} / {{ totalPages }}</button>
        <button type="button" class="btn join-item btn-sm" :disabled="page >= totalPages" @click="page++">»</button>
      </div>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex flex-col gap-4" @submit.prevent="creerBataille">
        <h3 class="text-lg font-bold">Nouvelle bataille</h3>
        <div v-if="erreurCreation" class="alert alert-error text-sm" role="alert">{{ erreurCreation }}</div>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Titre *</span>
          <input v-model="form.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full" placeholder="Le plus beau plat du continent">
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Question posée *</span>
          <input v-model="form.question" type="text" maxlength="160" required class="input input-bordered input-sm w-full">
        </label>
        <div class="grid gap-4 sm:grid-cols-2">
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Durée d'une manche (heures)</span>
            <input v-model.number="form.duree_manche_heures" type="number" min="6" max="72" class="input input-bordered input-sm w-full">
            <span class="mt-1 text-xs text-base-content/60">De 6 à 72 heures.</span>
          </label>
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Projet servi</span>
            <select v-model="form.projet_servi" class="select select-bordered select-sm w-full">
              <option :value="null">Aucun</option>
              <option v-for="p in PROJETS_AFRICANS" :key="p.numero" :value="p.numero">{{ p.numero }}. {{ p.libelle }}</option>
            </select>
          </label>
        </div>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
