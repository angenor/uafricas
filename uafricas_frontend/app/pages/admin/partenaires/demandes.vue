<script setup lang="ts">
/**
 * Demandes de partenariat déposées par les membres (« Devenir partenaire »).
 * Accepter publie l'organisation sur la page des partenaires et ouvre au
 * demandeur le dépôt d'annonces ; refuser exige un motif, lu dans son espace.
 */
import { LIBELLES_STATUT, messageErreurPartenariat, type StatutPartenariat } from '~/composables/usePartenariat'
import type { DemandePartenariatAdmin } from '~/composables/useAdminPartenaires'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Demandes de partenariat, Admin' })

const { listerDemandes, accepterDemande, refuserDemande } = useAdminPartenaires()

const statut = ref<StatutPartenariat | ''>('en_attente')
const demandes = ref<DemandePartenariatAdmin[]>([])
const chargement = ref(false)
const erreur = ref<string | null>(null)
const succes = ref<string | null>(null)
const aRefuser = ref<DemandePartenariatAdmin | null>(null)
const motif = ref('')
const enCours = ref(false)

const charger = async () => {
  chargement.value = true
  erreur.value = null
  try {
    demandes.value = (await listerDemandes(statut.value)) ?? []
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)
watch(statut, charger)

const badge = (s: StatutPartenariat) => ({ en_attente: 'badge-warning', actif: 'badge-success', refuse: 'badge-error', termine: 'badge-neutral' }[s])

const accepter = async (d: DemandePartenariatAdmin) => {
  enCours.value = true
  try {
    await accepterDemande(d.id)
    succes.value = `« ${d.denomination} » est partenaire : elle paraît sur la page publique.`
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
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
    await refuserDemande(aRefuser.value.id, motif.value.trim())
    succes.value = `Demande de « ${aRefuser.value.denomination} » refusée.`
    aRefuser.value = null
    motif.value = ''
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    enCours.value = false
  }
}

const dateCourte = (iso: string) => new Date(iso).toLocaleDateString('fr-FR')
</script>

<template>
  <div>
    <AdminPageHeader titre="Demandes de partenariat" sous-titre="Organisations qui proposent un partenariat depuis le site" />

    <div v-if="succes" class="alert alert-success mb-4">
      <font-awesome-icon icon="circle-check" /><span>{{ succes }}</span>
    </div>
    <div v-if="erreur" class="alert alert-error mb-4">
      <font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span>
    </div>

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <div role="tablist" class="tabs tabs-boxed">
        <button
          v-for="o in [{ v: 'en_attente', l: 'À examiner' }, { v: 'actif', l: 'Acceptées' }, { v: 'refuse', l: 'Refusées' }, { v: '', l: 'Toutes' }]"
          :key="o.v"
          role="tab"
          class="tab"
          :class="{ 'tab-active': statut === o.v }"
          @click="statut = o.v as StatutPartenariat | ''"
        >
          {{ o.l }}
        </button>
      </div>
      <span class="text-sm text-base-content/60">{{ demandes.length }} demande{{ demandes.length > 1 ? 's' : '' }}</span>
      <NuxtLink to="/admin/partenaires/publicites" class="btn btn-ghost btn-sm ml-auto">Annonces du fil →</NuxtLink>
    </div>

    <div v-if="chargement" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg" />
    </div>

    <div v-else-if="!demandes.length" class="card bg-base-100 shadow-sm">
      <div class="card-body text-center text-base-content/60">Aucune demande.</div>
    </div>

    <div v-else class="grid gap-4 lg:grid-cols-2">
      <div v-for="d in demandes" :key="d.id" class="card bg-base-100 shadow-sm">
        <div class="card-body gap-3 p-5">
          <div class="flex items-start gap-3">
            <img v-if="d.logo_url" :src="d.logo_url" alt="" class="size-12 rounded border border-base-300 object-contain p-1" />
            <div class="min-w-0 flex-1">
              <p class="text-xs font-semibold uppercase text-base-content/60">{{ d.type_partenariat }} · {{ d.type_organisation }}</p>
              <h3 class="text-lg font-bold">{{ d.denomination }}</h3>
              <p class="text-sm text-base-content/70">
                {{ [d.ville, d.pays].filter(Boolean).join(', ') }} · reçue le {{ dateCourte(d.created_at) }}
              </p>
            </div>
            <span class="badge" :class="badge(d.statut)">{{ LIBELLES_STATUT[d.statut] }}</span>
          </div>

          <div>
            <p class="text-xs font-semibold uppercase text-base-content/60">Partenariat envisagé</p>
            <p class="whitespace-pre-line text-sm">{{ d.description }}</p>
          </div>
          <div v-if="d.description_organisation">
            <p class="text-xs font-semibold uppercase text-base-content/60">L’organisation</p>
            <p class="whitespace-pre-line text-sm">{{ d.description_organisation }}</p>
          </div>

          <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-sm">
            <template v-if="d.numero_registre"><dt class="text-base-content/60">Registre</dt><dd>{{ d.numero_registre }}</dd></template>
            <template v-if="d.adresse"><dt class="text-base-content/60">Adresse</dt><dd>{{ d.adresse }}</dd></template>
            <template v-if="d.email"><dt class="text-base-content/60">E-mail</dt><dd>{{ d.email }}</dd></template>
            <template v-if="d.telephone"><dt class="text-base-content/60">Téléphone</dt><dd>{{ d.telephone }}</dd></template>
            <template v-if="d.site_web">
              <dt class="text-base-content/60">Site</dt>
              <dd><a :href="d.site_web" target="_blank" rel="noopener noreferrer nofollow" class="link link-primary">{{ d.site_web }}</a></dd>
            </template>
            <template v-if="d.document_legal_url">
              <dt class="text-base-content/60">Document</dt>
              <dd><a :href="d.document_legal_url" target="_blank" rel="noopener noreferrer" class="link link-primary">Ouvrir le document légal</a></dd>
            </template>
            <dt class="text-base-content/60">Demandeur</dt><dd>{{ d.demandeur_nom }} · {{ d.demandeur_email }}</dd>
          </dl>

          <p v-if="d.motif_refus" class="rounded bg-base-200 p-2 text-sm"><strong>Motif :</strong> {{ d.motif_refus }}</p>

          <div v-if="d.statut === 'en_attente' || d.statut === 'refuse'" class="card-actions justify-end">
            <button class="btn btn-success btn-sm" :disabled="enCours" @click="accepter(d)">
              <font-awesome-icon icon="circle-check" /> Accepter
            </button>
            <button
              v-if="d.statut === 'en_attente'"
              class="btn btn-outline btn-error btn-sm"
              :disabled="enCours"
              @click="aRefuser = d; motif = ''"
            >
              Refuser
            </button>
          </div>
        </div>
      </div>
    </div>

    <dialog class="modal" :class="{ 'modal-open': aRefuser }">
      <div class="modal-box">
        <h3 class="text-lg font-bold">Refuser « {{ aRefuser?.denomination }} »</h3>
        <label class="form-control mt-4">
          <span class="label-text mb-1">Motif (obligatoire, lu par le demandeur)</span>
          <textarea v-model="motif" class="textarea textarea-bordered" rows="3" />
        </label>
        <div class="modal-action">
          <button class="btn btn-ghost" @click="aRefuser = null">Annuler</button>
          <button class="btn btn-error" :disabled="enCours" @click="confirmerRefus">Refuser</button>
        </div>
      </div>
      <div class="modal-backdrop" @click="aRefuser = null" />
    </dialog>
  </div>
</template>
