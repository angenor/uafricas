<script setup lang="ts">
/**
 * AfroZMarket : file de vérification des acteurs inscrits par les membres.
 * Rien n'est publié avant cette vérification ; un refus exige un motif, que
 * l'auteur lit dans « Mes fiches ».
 */
import { typeActeur, LIBELLES_ETAT, messageErreurZlecaf, type ActeurAPI, type EtatActeur } from '~/composables/useZlecaf'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Acteurs AfroZMarket, Admin' })

const { listerActeurs, publier, refuser, suspendre } = useAdminZlecaf()

const etat = ref<EtatActeur | ''>('en_attente')
const page = ref(1)
const acteurs = ref<ActeurAPI[]>([])
const total = ref(0)
const chargement = ref(false)
const erreur = ref<string | null>(null)
const succes = ref<string | null>(null)

const decision = ref<{ acteur: ActeurAPI, action: 'refuser' | 'suspendre' } | null>(null)
const motif = ref('')
const enCours = ref(false)

const charger = async () => {
  chargement.value = true
  erreur.value = null
  try {
    const res = await listerActeurs(etat.value, page.value)
    acteurs.value = res?.acteurs ?? []
    total.value = res?.total ?? 0
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)
watch(etat, () => {
  page.value = 1
  charger()
})
watch(page, charger)

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / 20)))

const badge = (e?: EtatActeur) => ({
  en_attente: 'badge-warning',
  publie: 'badge-success',
  refuse: 'badge-error',
  suspendu: 'badge-neutral',
}[e ?? 'en_attente'])

const valider = async (a: ActeurAPI) => {
  enCours.value = true
  try {
    await publier(a.id)
    succes.value = `« ${a.nom} » est publié dans l'annuaire.`
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enCours.value = false
  }
}

const confirmerDecision = async () => {
  if (!decision.value) return
  if (decision.value.action === 'refuser' && !motif.value.trim()) {
    erreur.value = 'Indiquez le motif du refus : l’auteur le lira.'
    return
  }
  enCours.value = true
  try {
    const { acteur, action } = decision.value
    if (action === 'refuser') await refuser(acteur.id, motif.value.trim())
    else await suspendre(acteur.id, motif.value.trim())
    succes.value = `« ${acteur.nom} » : ${action === 'refuser' ? 'refusé' : 'suspendu'}.`
    decision.value = null
    motif.value = ''
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enCours.value = false
  }
}

const dateCourte = (iso?: string) => iso ? new Date(iso).toLocaleDateString('fr-FR') : ''
</script>

<template>
  <div>
    <AdminPageHeader titre="Acteurs AfroZMarket" sous-titre="Vérifier les organisations inscrites dans l'annuaire de la ZLECAf" />

    <div v-if="succes" class="alert alert-success mb-4">
      <font-awesome-icon icon="circle-check" /><span>{{ succes }}</span>
    </div>
    <div v-if="erreur" class="alert alert-error mb-4">
      <font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span>
    </div>

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <div role="tablist" class="tabs tabs-boxed">
        <button
          v-for="o in [{ v: 'en_attente', l: 'À vérifier' }, { v: 'publie', l: 'Publiés' }, { v: 'refuse', l: 'Refusés' }, { v: 'suspendu', l: 'Suspendus' }, { v: '', l: 'Tous' }]"
          :key="o.v"
          role="tab"
          class="tab"
          :class="{ 'tab-active': etat === o.v }"
          @click="etat = o.v as EtatActeur | ''"
        >
          {{ o.l }}
        </button>
      </div>
      <span class="text-sm text-base-content/60">{{ total }} fiche{{ total > 1 ? 's' : '' }}</span>
    </div>

    <div v-if="chargement" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg" />
    </div>

    <div v-else-if="!acteurs.length" class="card bg-base-100 shadow-sm">
      <div class="card-body text-center text-base-content/60">Aucune fiche.</div>
    </div>

    <div v-else class="grid gap-4 lg:grid-cols-2">
      <div v-for="a in acteurs" :key="a.id" class="card bg-base-100 shadow-sm">
        <div class="card-body gap-3 p-5">
          <div class="flex items-start justify-between gap-3">
            <div>
              <p class="text-xs font-semibold uppercase text-base-content/60">{{ typeActeur(a.type_acteur)?.libelle }}</p>
              <h3 class="text-lg font-bold">{{ a.nom }}</h3>
              <p class="text-sm text-base-content/70">
                {{ a.portee === 'continental' ? 'Toute l’Afrique' : [a.ville, a.pays?.nom].filter(Boolean).join(', ') }}
                · inscrite le {{ dateCourte(a.created_at) }}
              </p>
            </div>
            <span class="badge" :class="badge(a.etat)">{{ a.etat ? LIBELLES_ETAT[a.etat] : '' }}</span>
          </div>

          <p class="whitespace-pre-line text-sm">{{ a.description }}</p>

          <div v-if="a.filieres.length" class="flex flex-wrap gap-1">
            <span v-for="f in a.filieres" :key="f.id" class="badge badge-ghost badge-sm">{{ f.nom }}</span>
          </div>

          <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 text-sm">
            <template v-if="a.adresse"><dt class="text-base-content/60">Adresse</dt><dd>{{ a.adresse }}</dd></template>
            <template v-if="a.telephone"><dt class="text-base-content/60">Téléphone</dt><dd>{{ a.telephone }}</dd></template>
            <template v-if="a.email"><dt class="text-base-content/60">E-mail</dt><dd>{{ a.email }}</dd></template>
            <template v-if="a.site_web">
              <dt class="text-base-content/60">Site</dt>
              <dd><a :href="a.site_web" target="_blank" rel="noopener noreferrer nofollow" class="link link-primary">{{ a.site_web }}</a></dd>
            </template>
          </dl>

          <p v-if="a.motif_refus" class="rounded bg-base-200 p-2 text-sm"><strong>Motif :</strong> {{ a.motif_refus }}</p>

          <div class="card-actions justify-end">
            <button
              v-if="a.etat !== 'publie'"
              class="btn btn-success btn-sm"
              :disabled="enCours"
              @click="valider(a)"
            >
              <font-awesome-icon icon="circle-check" /> Publier
            </button>
            <button
              v-if="a.etat === 'en_attente'"
              class="btn btn-outline btn-error btn-sm"
              :disabled="enCours"
              @click="decision = { acteur: a, action: 'refuser' }; motif = ''"
            >
              Refuser
            </button>
            <button
              v-if="a.etat === 'publie'"
              class="btn btn-outline btn-sm"
              :disabled="enCours"
              @click="decision = { acteur: a, action: 'suspendre' }; motif = ''"
            >
              Suspendre
            </button>
          </div>
        </div>
      </div>
    </div>

    <div v-if="totalPages > 1" class="join mt-6 flex justify-center">
      <button class="btn join-item btn-sm" :disabled="page === 1" @click="page--">«</button>
      <span class="btn join-item btn-sm btn-disabled">{{ page }} / {{ totalPages }}</span>
      <button class="btn join-item btn-sm" :disabled="page === totalPages" @click="page++">»</button>
    </div>

    <dialog class="modal" :class="{ 'modal-open': decision }">
      <div class="modal-box">
        <h3 class="text-lg font-bold">
          {{ decision?.action === 'refuser' ? 'Refuser' : 'Suspendre' }} « {{ decision?.acteur.nom }} »
        </h3>
        <label class="form-control mt-4">
          <span class="label-text mb-1">
            Motif {{ decision?.action === 'refuser' ? '(obligatoire, lu par l’auteur)' : '(facultatif)' }}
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
