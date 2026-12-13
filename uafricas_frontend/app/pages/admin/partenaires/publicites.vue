<script setup lang="ts">
/**
 * Relecture des annonces proposées par les partenaires. Une annonce approuvée
 * paraît dans le fil entre ses dates, auprès des membres des pays visés ;
 * refuser exige un motif, suspendre la retire du fil sur-le-champ.
 */
import {
  LIBELLES_ETAT_PUBLICITE, messageErreurPartenariat, type EtatPublicite, type PubliciteAPI,
} from '~/composables/usePartenariat'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Annonces du fil, Admin' })

const { listerPublicites, approuverPublicite, refuserPublicite, suspendrePublicite } = useAdminPartenaires()

const etat = ref<EtatPublicite | ''>('en_attente')
const publicites = ref<PubliciteAPI[]>([])
const chargement = ref(false)
const erreur = ref<string | null>(null)
const succes = ref<string | null>(null)
const decision = ref<{ pub: PubliciteAPI, action: 'refuser' | 'suspendre' } | null>(null)
const motif = ref('')
const enCours = ref(false)

const charger = async () => {
  chargement.value = true
  erreur.value = null
  try {
    publicites.value = (await listerPublicites(etat.value)) ?? []
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)
watch(etat, charger)

const badge = (e: EtatPublicite) => ({
  en_attente: 'badge-warning', approuvee: 'badge-success', refusee: 'badge-error', suspendue: 'badge-neutral', retiree: 'badge-ghost',
}[e])

const approuver = async (p: PubliciteAPI) => {
  enCours.value = true
  try {
    await approuverPublicite(p.id)
    succes.value = `« ${p.titre} » est approuvée : elle paraît dans le fil du ${dateCourte(p.date_debut)} au ${dateCourte(p.date_fin)}.`
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurPartenariat(e)
  }
  finally {
    enCours.value = false
  }
}

const confirmerDecision = async () => {
  if (!decision.value) return
  if (decision.value.action === 'refuser' && !motif.value.trim()) {
    erreur.value = 'Indiquez le motif du refus : le partenaire le lira.'
    return
  }
  enCours.value = true
  try {
    const { pub, action } = decision.value
    if (action === 'refuser') await refuserPublicite(pub.id, motif.value.trim())
    else await suspendrePublicite(pub.id, motif.value.trim())
    succes.value = `« ${pub.titre} » : ${action === 'refuser' ? 'refusée' : 'suspendue'}.`
    decision.value = null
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
    <AdminPageHeader titre="Annonces du fil" sous-titre="Relire et programmer les annonces des partenaires" />

    <div v-if="succes" class="alert alert-success mb-4">
      <font-awesome-icon icon="circle-check" /><span>{{ succes }}</span>
    </div>
    <div v-if="erreur" class="alert alert-error mb-4">
      <font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span>
    </div>

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <div role="tablist" class="tabs tabs-boxed">
        <button
          v-for="o in [{ v: 'en_attente', l: 'À relire' }, { v: 'approuvee', l: 'Approuvées' }, { v: 'suspendue', l: 'Suspendues' }, { v: 'refusee', l: 'Refusées' }, { v: '', l: 'Toutes' }]"
          :key="o.v"
          role="tab"
          class="tab"
          :class="{ 'tab-active': etat === o.v }"
          @click="etat = o.v as EtatPublicite | ''"
        >
          {{ o.l }}
        </button>
      </div>
      <span class="text-sm text-base-content/60">{{ publicites.length }} annonce{{ publicites.length > 1 ? 's' : '' }}</span>
      <NuxtLink to="/admin/partenaires/demandes" class="btn btn-ghost btn-sm ml-auto">Demandes de partenariat →</NuxtLink>
    </div>

    <div v-if="chargement" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg" />
    </div>

    <div v-else-if="!publicites.length" class="card bg-base-100 shadow-sm">
      <div class="card-body text-center text-base-content/60">Aucune annonce.</div>
    </div>

    <div v-else class="flex flex-col gap-4">
      <div v-for="p in publicites" :key="p.id" class="card bg-base-100 shadow-sm">
        <div class="card-body grid gap-5 p-5 lg:grid-cols-[minmax(0,1fr)_340px]">
          <div class="flex flex-col gap-3">
            <div class="flex items-start justify-between gap-3">
              <div>
                <p class="text-xs font-semibold uppercase text-base-content/60">{{ p.organisation }}</p>
                <h3 class="text-lg font-bold">{{ p.titre }}</h3>
              </div>
              <span class="badge" :class="badge(p.etat)">{{ LIBELLES_ETAT_PUBLICITE[p.etat] }}</span>
            </div>
            <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-sm">
              <dt class="text-base-content/60">Diffusion</dt><dd>du {{ dateCourte(p.date_debut) }} au {{ dateCourte(p.date_fin) }}</dd>
              <dt class="text-base-content/60">Ciblage</dt><dd>{{ p.toute_afrique ? 'Toute l’Afrique' : p.pays.join(', ') }}</dd>
              <dt class="text-base-content/60">Lien</dt>
              <dd><a :href="p.lien_url" target="_blank" rel="noopener noreferrer nofollow" class="link link-primary break-all">{{ p.lien_url }}</a></dd>
              <dt class="text-base-content/60">Chiffres</dt><dd>{{ p.nb_affichages }} affichages · {{ p.nb_clics }} clics</dd>
            </dl>
            <p v-if="p.motif_refus" class="rounded bg-base-200 p-2 text-sm"><strong>Motif :</strong> {{ p.motif_refus }}</p>
            <div class="card-actions mt-auto">
              <button
                v-if="p.etat === 'en_attente' || p.etat === 'suspendue'"
                class="btn btn-success btn-sm"
                :disabled="enCours"
                @click="approuver(p)"
              >
                <font-awesome-icon icon="circle-check" /> Approuver
              </button>
              <button
                v-if="p.etat === 'en_attente'"
                class="btn btn-outline btn-error btn-sm"
                :disabled="enCours"
                @click="decision = { pub: p, action: 'refuser' }; motif = ''"
              >
                Refuser
              </button>
              <button
                v-if="p.etat === 'approuvee'"
                class="btn btn-outline btn-sm"
                :disabled="enCours"
                @click="decision = { pub: p, action: 'suspendre' }; motif = ''"
              >
                Suspendre
              </button>
            </div>
          </div>
          <PartenairesCartePublicite :publicite="p" apercu />
        </div>
      </div>
    </div>

    <dialog class="modal" :class="{ 'modal-open': decision }">
      <div class="modal-box">
        <h3 class="text-lg font-bold">
          {{ decision?.action === 'refuser' ? 'Refuser' : 'Suspendre' }} « {{ decision?.pub.titre }} »
        </h3>
        <label class="form-control mt-4">
          <span class="label-text mb-1">
            Motif {{ decision?.action === 'refuser' ? '(obligatoire, lu par le partenaire)' : '(facultatif, lu par le partenaire)' }}
          </span>
          <textarea v-model="motif" class="textarea textarea-bordered" rows="3" />
        </label>
        <div class="modal-action">
          <button class="btn btn-ghost" @click="decision = null">Annuler</button>
          <button class="btn btn-error" :disabled="enCours" @click="confirmerDecision">Confirmer</button>
        </div>
      </div>
      <div class="modal-backdrop" @click="decision = null" />
    </dialog>
  </div>
</template>
