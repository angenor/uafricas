<script setup lang="ts">
/**
 * AfroZMarket : demandes « C'est mon organisation » sur les fiches publiques
 * (migration 67). Les référents tranchent celles de leurs pays ; l'équipe
 * tranche les autres et peut reprendre toutes. Acceptée, la fiche passe au
 * demandeur ; un refus exige un motif, lu par le demandeur.
 */
import { typeActeur, LIBELLES_REVENDICATION, messageErreurZlecaf, type EtatRevendication, type RevendicationAPI } from '~/composables/useZlecaf'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Revendications AfroZMarket, Admin' })

const { listerRevendications, accepterRevendication, refuserRevendication } = useAdminZlecaf()

const etat = ref<EtatRevendication | ''>('en_attente')
const liste = ref<RevendicationAPI[]>([])
const chargement = ref(false)
const erreur = ref<string | null>(null)
const succes = ref<string | null>(null)
const enCours = ref(false)
const aRefuser = ref<RevendicationAPI | null>(null)
const motif = ref('')

const charger = async () => {
  chargement.value = true
  try {
    liste.value = (await listerRevendications(etat.value)) ?? []
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)
watch(etat, charger)

const accepter = async (r: RevendicationAPI) => {
  enCours.value = true
  erreur.value = null
  try {
    await accepterRevendication(r.id)
    succes.value = `« ${r.acteur_nom} » est confiée à ${r.demandeur_nom}.`
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enCours.value = false
  }
}

const confirmerRefus = async () => {
  if (!aRefuser.value) return
  if (!motif.value.trim()) {
    erreur.value = 'Indiquez le motif : le demandeur le lira.'
    return
  }
  enCours.value = true
  try {
    await refuserRevendication(aRefuser.value.id, motif.value.trim())
    succes.value = `Demande de ${aRefuser.value.demandeur_nom} refusée.`
    aRefuser.value = null
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enCours.value = false
  }
}

const badge = (e: EtatRevendication) => ({ en_attente: 'badge-warning', acceptee: 'badge-success', refusee: 'badge-error' }[e])
const dateCourte = (iso?: string | null) => iso ? new Date(iso).toLocaleDateString('fr-FR') : ''
</script>

<template>
  <div>
    <AdminPageHeader titre="Revendications" sous-titre="Organisations qui demandent à reprendre leur fiche publique" />

    <div v-if="succes" class="alert alert-success mb-4">
      <font-awesome-icon icon="circle-check" /><span>{{ succes }}</span>
    </div>
    <div v-if="erreur" class="alert alert-error mb-4">
      <font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span>
    </div>

    <div role="tablist" class="tabs tabs-boxed mb-4 w-fit">
      <button
        v-for="o in [{ v: 'en_attente', l: 'En examen' }, { v: 'acceptee', l: 'Acceptées' }, { v: 'refusee', l: 'Refusées' }, { v: '', l: 'Toutes' }]"
        :key="o.v"
        role="tab"
        class="tab"
        :class="{ 'tab-active': etat === o.v }"
        @click="etat = o.v as EtatRevendication | ''"
      >
        {{ o.l }}
      </button>
    </div>

    <div v-if="chargement" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg" />
    </div>
    <div v-else-if="!liste.length" class="card bg-base-100 shadow-sm">
      <div class="card-body text-center text-base-content/60">Aucune demande.</div>
    </div>

    <div v-else class="grid gap-4 lg:grid-cols-2">
      <div v-for="r in liste" :key="r.id" class="card bg-base-100 shadow-sm">
        <div class="card-body gap-3 p-5">
          <div class="flex items-start justify-between gap-3">
            <div>
              <p class="text-xs font-semibold uppercase text-base-content/60">
                {{ typeActeur(r.type_acteur)?.libelle }}<template v-if="r.pays_nom"> · {{ r.pays_nom }}</template>
              </p>
              <h3 class="text-lg font-bold">{{ r.acteur_nom }}</h3>
            </div>
            <span class="badge" :class="badge(r.etat)">{{ LIBELLES_REVENDICATION[r.etat] }}</span>
          </div>
          <p class="text-sm">
            <NuxtLink :to="`/profil/${r.demandeur_id}`" target="_blank" class="link link-primary">{{ r.demandeur_nom }}</NuxtLink>,
            {{ r.fonction }} · le {{ dateCourte(r.created_at) }}
          </p>
          <p class="whitespace-pre-line rounded bg-base-200 p-3 text-sm">{{ r.message }}</p>
          <p v-if="r.motif_refus" class="text-sm"><strong>Motif :</strong> {{ r.motif_refus }}</p>
          <div v-if="r.etat === 'en_attente'" class="card-actions justify-end">
            <button class="btn btn-success btn-sm" :disabled="enCours" @click="accepter(r)">
              <font-awesome-icon icon="circle-check" /> Confier la fiche
            </button>
            <button class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="aRefuser = r; motif = ''">Refuser</button>
          </div>
        </div>
      </div>
    </div>

    <dialog class="modal" :class="{ 'modal-open': aRefuser }">
      <div class="modal-box">
        <h3 class="text-lg font-bold">Refuser la demande de {{ aRefuser?.demandeur_nom }}</h3>
        <label class="form-control mt-4">
          <span class="label-text mb-1">Motif (obligatoire, lu par le demandeur)</span>
          <textarea v-model="motif" class="textarea textarea-bordered" rows="3" />
        </label>
        <div class="modal-action">
          <button class="btn btn-ghost" @click="aRefuser = null">Annuler</button>
          <button class="btn btn-error" :disabled="enCours" @click="confirmerRefus">Confirmer</button>
        </div>
      </div>
      <div class="modal-backdrop" @click="aRefuser = null" />
    </dialog>
  </div>
</template>
