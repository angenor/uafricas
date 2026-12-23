<script setup lang="ts">
/**
 * Demandes de Humantech signalées par les membres (migration 96). Au-delà de
 * dix signalements, une demande est suspendue jusqu'à la décision. « Garder »
 * la republie et classe les signalements ; « Retirer » la cache pour de bon et
 * prévient son auteur avec le motif.
 */
import type { DemandeSignalee } from '~/composables/useAdminHumantech'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Demandes signalées de Humantech, Admin' })

const { listerSignalements, garderDemande, retirerDemande } = useAdminHumantech()

const demandes = ref<DemandeSignalee[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const enCours = ref<string | null>(null)

async function charger() {
  chargement.value = true
  erreur.value = null
  try {
    demandes.value = await listerSignalements()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'Les signalements n\'ont pas pu être chargés.'
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

async function garder(d: DemandeSignalee) {
  enCours.value = d.id
  try {
    await garderDemande(d.id)
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'La demande n\'a pas pu être gardée.'
  }
  finally {
    enCours.value = null
  }
}

const aRetirer = ref<DemandeSignalee | null>(null)
const motif = ref('')
async function confirmerRetrait() {
  const d = aRetirer.value
  if (!d) return
  enCours.value = d.id
  try {
    await retirerDemande(d.id, motif.value.trim())
    aRetirer.value = null
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'La demande n\'a pas pu être retirée.'
  }
  finally {
    enCours.value = null
  }
}

const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Demandes signalées de Humantech"
      sous-titre="Les questions des abonnés que des membres ont signalées. Gardez la demande, ou retirez-la en disant pourquoi."
    />

    <p v-if="erreur" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>

    <div v-if="chargement" class="space-y-2">
      <div v-for="n in 3" :key="n" class="skeleton h-14 w-full" />
    </div>
    <p v-else-if="!demandes.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">
      Aucun signalement à traiter.
    </p>
    <div v-else class="overflow-x-auto rounded border border-base-300">
      <table class="table">
        <thead>
          <tr>
            <th>Demande</th>
            <th class="w-56">Motifs</th>
            <th class="w-40">Auteur</th>
            <th class="w-56" />
          </tr>
        </thead>
        <tbody>
          <tr v-for="d in demandes" :key="d.id">
            <td>
              <p class="font-semibold">{{ d.sujet }}</p>
              <p class="line-clamp-2 text-sm text-base-content/70">{{ d.question }}</p>
              <span v-if="d.etat === 'suspendue'" class="badge badge-warning badge-sm mt-1">Suspendue</span>
            </td>
            <td class="text-sm">
              <p v-for="(n, m) in d.motifs" :key="m">{{ m }} <span class="tabular-nums text-base-content/60">× {{ n }}</span></p>
              <p class="text-base-content/60">depuis le {{ date(d.premier) }}</p>
            </td>
            <td>{{ d.auteur }}</td>
            <td class="text-end">
              <button type="button" class="btn btn-ghost btn-xs text-error" :disabled="enCours === d.id" @click="aRetirer = d; motif = ''">
                Retirer
              </button>
              <button type="button" class="btn btn-ghost btn-xs" :disabled="enCours === d.id" @click="garder(d)">
                Garder
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <Teleport to="body">
      <div v-if="aRetirer" class="modal modal-open">
        <div class="modal-box max-w-md">
          <h3 class="mb-1 text-lg font-bold">Retirer cette demande</h3>
          <p class="mb-4 text-sm text-base-content/70">Elle disparaît de Humantech. Son auteur reçoit ce motif.</p>
          <textarea v-model="motif" rows="3" class="textarea textarea-bordered w-full text-sm" placeholder="Ex. : propos blessants, publicité…" />
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="aRetirer = null">Annuler</button>
            <button type="button" class="btn btn-error" :disabled="motif.trim().length < 5 || enCours === aRetirer.id" @click="confirmerRetrait">
              Confirmer
            </button>
          </div>
        </div>
        <div class="modal-backdrop" @click="aRetirer = null" />
      </div>
    </Teleport>
  </div>
</template>
