<script setup lang="ts">
/**
 * Récits enregistrés par les bibliothèques vivantes (Humantech, migration 96).
 * Rien n'est gardé dans Librafrica avant d'avoir été écouté ici. Un refus
 * efface le fichier et prévient l'auteur avec le motif.
 */
import { dureeRecit, type RecitHumantech } from '~/composables/useAdminHumantech'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Récits de Humantech, Admin' })

const { listerRecits, validerRecit, refuserRecit } = useAdminHumantech()

const ONGLETS: { id: RecitHumantech['statut'], nom: string }[] = [
  { id: 'en_attente', nom: 'À écouter' },
  { id: 'valide', nom: 'Dans Librafrica' },
  { id: 'refuse', nom: 'Refusés' },
]
const onglet = ref<RecitHumantech['statut']>('en_attente')
const recits = ref<RecitHumantech[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const enCours = ref<string | null>(null)

async function charger() {
  chargement.value = true
  erreur.value = null
  try {
    recits.value = await listerRecits(onglet.value)
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'Les récits n\'ont pas pu être chargés.'
  }
  finally {
    chargement.value = false
  }
}
watch(onglet, charger)
onMounted(charger)

async function valider(r: RecitHumantech) {
  enCours.value = r.id
  try {
    await validerRecit(r.id)
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'Le récit n\'a pas pu être validé.'
  }
  finally {
    enCours.value = null
  }
}

const aRefuser = ref<RecitHumantech | null>(null)
const motif = ref('')
function ouvrirRefus(r: RecitHumantech) {
  aRefuser.value = r
  motif.value = ''
}
async function confirmerRefus() {
  const r = aRefuser.value
  if (!r) return
  enCours.value = r.id
  try {
    await refuserRecit(r.id, motif.value.trim())
    aRefuser.value = null
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'Le refus n\'a pas pu être enregistré.'
  }
  finally {
    enCours.value = null
  }
}

const date = (iso: string | null) => iso ? new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' }) : ''
const poids = (o: number) => `${(o / 1e6).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} Mo`
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Récits de Humantech"
      sous-titre="La voix ou la vidéo d'une bibliothèque vivante. Écoutez, puis gardez le récit dans Librafrica ou refusez-le en disant pourquoi."
    />

    <div role="tablist" class="tabs tabs-bordered mb-4">
      <button
        v-for="o in ONGLETS"
        :key="o.id"
        type="button"
        role="tab"
        class="tab"
        :class="{ 'tab-active': onglet === o.id }"
        :aria-selected="onglet === o.id"
        @click="onglet = o.id"
      >
        {{ o.nom }}
      </button>
    </div>

    <p v-if="erreur" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>

    <div v-if="chargement" class="space-y-2">
      <div v-for="n in 3" :key="n" class="skeleton h-24 w-full" />
    </div>
    <p v-else-if="!recits.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">
      {{ onglet === 'en_attente' ? 'Aucun récit à écouter.' : 'Aucun récit.' }}
    </p>
    <ul v-else class="space-y-3">
      <li v-for="r in recits" :key="r.id" class="rounded border border-base-300 bg-base-100 p-4">
        <div class="flex flex-wrap items-start justify-between gap-3">
          <div class="min-w-0">
            <p class="font-semibold">{{ r.titre }}</p>
            <p class="text-sm text-base-content/70">
              {{ r.fiche || r.auteur }}<template v-if="r.fiche && r.fiche !== r.auteur"> · inscrit par {{ r.auteur }}</template>
            </p>
            <p class="text-sm text-base-content/60 tabular-nums">
              {{ r.type === 'video' ? 'Vidéo' : 'Voix' }} · {{ dureeRecit(r.duree) }} · {{ poids(r.poids) }}
              <template v-if="r.sujet"> · {{ r.sujet }}</template>
              <template v-if="r.langue"> · {{ r.langue }}</template>
              · envoyé le {{ date(r.date) }}
            </p>
            <p v-if="r.motif" class="mt-1 text-sm">Motif : {{ r.motif }}</p>
          </div>
          <div v-if="r.statut !== 'refuse'" class="flex shrink-0 gap-2">
            <button type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours === r.id" @click="ouvrirRefus(r)">
              {{ r.statut === 'valide' ? 'Retirer' : 'Refuser' }}
            </button>
            <button v-if="r.statut === 'en_attente'" type="button" class="btn btn-primary btn-sm" :disabled="enCours === r.id" @click="valider(r)">
              Garder dans Librafrica
            </button>
          </div>
        </div>
        <template v-if="r.adresse">
          <video v-if="r.type === 'video'" :src="r.adresse" controls preload="metadata" class="mt-3 max-h-80 w-full rounded bg-black" />
          <audio v-else :src="r.adresse" controls preload="metadata" class="mt-3 w-full" />
        </template>
      </li>
    </ul>

    <Teleport to="body">
      <div v-if="aRefuser" class="modal modal-open">
        <div class="modal-box max-w-md">
          <h3 class="mb-1 text-lg font-bold">{{ aRefuser.statut === 'valide' ? 'Retirer ce récit' : 'Refuser ce récit' }}</h3>
          <p class="mb-4 text-sm text-base-content/70">
            Le fichier est effacé. L'auteur reçoit ce motif.
          </p>
          <textarea v-model="motif" rows="3" class="textarea textarea-bordered w-full text-sm" placeholder="Ex. : on n'entend pas la voix, le récit est coupé…" />
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="aRefuser = null">Annuler</button>
            <button type="button" class="btn btn-error" :disabled="motif.trim().length < 5 || enCours === aRefuser.id" @click="confirmerRefus">
              Confirmer
            </button>
          </div>
        </div>
        <div class="modal-backdrop" @click="aRefuser = null" />
      </div>
    </Teleport>
  </div>
</template>
