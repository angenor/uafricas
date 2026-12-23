<script setup lang="ts">
import { useUserStore } from '~/stores/user'
import { SITUATIONS_HUMANTECH } from '~/composables/useAdminHumantech'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const router = useRouter()
const id = route.params.id as string

const {
  demandeDetail,
  chargement,
  erreur,
  obtenirDemande,
  validerDemande,
  rejeterDemande,
} = useAdminBibliosHumaines()
const { verifier, retirerVerification } = useAdminHumantech()
const userStore = useUserStore()
const peutModifier = computed(() => userStore.peut('bibliotheque_humaine', 'modifier'))
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const photoFiche = computed(() => {
  const p = demandeDetail.value?.humantech?.photo
  return p?.startsWith('/uploads/') ? apiBase + p : p
})

// Vérification d'identité (Humantech) : appel vidéo, pièce montrée et jamais
// enregistrée ; pour un aîné inscrit par un proche, son accord de vive voix.
const showVerifModal = ref(false)
const accordAine = ref(false)
const pieceVue = ref(false)
const erreurVerif = ref<string | null>(null)

function ouvrirVerification() {
  accordAine.value = false
  pieceVue.value = false
  erreurVerif.value = null
  showVerifModal.value = true
}

async function confirmerVerification() {
  if (!demandeDetail.value) return
  actionLoading.value = true
  erreurVerif.value = null
  try {
    demandeDetail.value.humantech = await verifier(id, accordAine.value)
    showVerifModal.value = false
    afficherSucces('Profil vérifié : les rencontres en personne sont ouvertes.')
  }
  catch (e: any) {
    erreurVerif.value = e?.data?.error || 'La vérification n\'a pas pu être enregistrée.'
  }
  finally {
    actionLoading.value = false
  }
}

async function retirerVerif() {
  if (!demandeDetail.value || !confirm('Retirer la vérification de ce profil ? Les rencontres en personne se ferment.')) return
  actionLoading.value = true
  try {
    demandeDetail.value.humantech = await retirerVerification(id)
    afficherSucces('Vérification retirée.')
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'La vérification n\'a pas pu être retirée.'
  }
  finally {
    actionLoading.value = false
  }
}

useHead({ title: computed(() => demandeDetail.value ? `${demandeDetail.value.prenom} ${demandeDetail.value.nom}, Admin` : 'Chargement…') })

const showRejetModal = ref(false)
const commentaireRejet = ref('')
const actionLoading = ref(false)
const successMsg = ref<string | null>(null)

type StatutDemande = 'en_attente' | 'valide' | 'rejete'

function statutBadge(statut: StatutDemande) {
  const map: Record<StatutDemande, string> = {
    en_attente: 'badge-warning',
    valide: 'badge-success',
    rejete: 'badge-error',
  }
  return map[statut]
}

function statutLabel(statut: StatutDemande) {
  const map: Record<StatutDemande, string> = {
    en_attente: 'En attente',
    valide: 'Validée',
    rejete: 'Rejetée',
  }
  return map[statut]
}

function formatDate(iso: string | null) {
  if (!iso) return '-'
  return new Date(iso).toLocaleDateString('fr-FR', { day: '2-digit', month: 'long', year: 'numeric' })
}

async function approuver() {
  actionLoading.value = true
  try {
    await validerDemande(id)
    afficherSucces('Demande approuvée : le profil est maintenant visible publiquement.')
  }
  catch { /* erreur déjà dans le composable */ }
  finally {
    actionLoading.value = false
  }
}

async function confirmerRejet() {
  actionLoading.value = true
  try {
    await rejeterDemande(id, commentaireRejet.value.trim() || undefined)
    afficherSucces('Demande rejetée.')
    showRejetModal.value = false
  }
  catch { /* erreur déjà dans le composable */ }
  finally {
    actionLoading.value = false
  }
}

function afficherSucces(msg: string) {
  successMsg.value = msg
  setTimeout(() => { successMsg.value = null }, 4000)
}

onMounted(() => obtenirDemande(id))
</script>

<template>
  <div>
    <!-- Fil d'ariane -->
    <div class="text-sm breadcrumbs mb-4">
      <ul>
        <li><NuxtLink to="/admin/bibliotheques-humaines">Bibliothèques Humaines</NuxtLink></li>
        <li>{{ demandeDetail?.prenom }} {{ demandeDetail?.nom }}</li>
      </ul>
    </div>

    <!-- Chargement -->
    <div v-if="chargement" class="flex justify-center py-20">
      <span class="loading loading-spinner loading-lg" />
    </div>

    <!-- Erreur -->
    <div v-else-if="erreur" class="alert alert-error">
      <font-awesome-icon icon="circle-exclamation" />
      <span>{{ erreur }}</span>
      <button class="btn btn-sm btn-ghost ml-auto" @click="router.back()">Retour</button>
    </div>

    <template v-else-if="demandeDetail">
      <!-- Succès -->
      <div v-if="successMsg" class="alert alert-success mb-4">
        <font-awesome-icon icon="circle-check" />
        <span>{{ successMsg }}</span>
      </div>

      <!-- En-tête profil -->
      <div class="card bg-base-100 shadow-sm mb-4">
        <div class="card-body">
          <div class="flex flex-col sm:flex-row items-start sm:items-center gap-4">
            <div class="avatar">
              <div class="w-20 rounded-full bg-primary text-primary-content flex items-center justify-center">
                <img
                  v-if="demandeDetail.photoUrl"
                  :src="demandeDetail.photoUrl"
                  :alt="demandeDetail.prenom"
                  class="w-full h-full object-cover rounded-full"
                />
                <span v-else class="text-2xl font-bold">
                  {{ demandeDetail.prenom[0] }}{{ demandeDetail.nom[0] }}
                </span>
              </div>
            </div>
            <div class="flex-1">
              <h1 class="text-2xl font-bold">{{ demandeDetail.prenom }} {{ demandeDetail.nom }}</h1>
              <p class="text-base-content/70 text-sm mt-0.5">{{ demandeDetail.email }}</p>
              <p class="text-base-content/80 text-sm">{{ demandeDetail.fonction }}</p>
              <div class="flex flex-wrap gap-2 mt-2">
                <span :class="['badge', statutBadge(demandeDetail.statut)]">
                  {{ statutLabel(demandeDetail.statut) }}
                </span>
                <span v-if="demandeDetail.pays" class="badge badge-ghost">
                  <font-awesome-icon icon="location-dot" class="mr-1 text-xs" />
                  {{ demandeDetail.pays }}
                </span>
              </div>
            </div>
            <!-- Actions rapides -->
            <div class="flex gap-2 flex-shrink-0">
              <button
                v-if="demandeDetail.statut !== 'rejete'"
                class="btn btn-error btn-sm"
                :disabled="actionLoading"
                @click="showRejetModal = true"
              >
                <font-awesome-icon icon="xmark" class="mr-1" />
                {{ demandeDetail.statut === 'valide' ? 'Révoquer' : 'Rejeter' }}
              </button>
              <button
                v-if="demandeDetail.statut !== 'valide'"
                class="btn btn-success btn-sm"
                :disabled="actionLoading"
                @click="approuver"
              >
                <span v-if="actionLoading" class="loading loading-spinner loading-sm" />
                <font-awesome-icon v-else icon="check" class="mr-1" />
                Approuver
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Détails -->
      <div class="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <!-- Biographie + spécialités (2/3) -->
        <div class="lg:col-span-2 space-y-4">
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h2 class="card-title text-base">Biographie</h2>
              <p class="text-base-content/80 leading-relaxed text-sm whitespace-pre-wrap">
                {{ demandeDetail.biographie }}
              </p>
            </div>
          </div>

          <div class="card bg-base-100 shadow-sm">
            <div class="card-body">
              <h2 class="card-title text-base">Spécialités</h2>
              <div class="flex flex-wrap gap-2">
                <span
                  v-for="s in demandeDetail.specialites"
                  :key="s"
                  class="badge badge-outline"
                >{{ s }}</span>
                <span v-if="demandeDetail.specialites.length === 0" class="text-base-content/50 text-sm">
                  Aucune spécialité renseignée
                </span>
              </div>
            </div>
          </div>

          <!-- Commentaire admin si rejeté -->
          <div v-if="demandeDetail.commentaireAdmin" class="alert alert-error">
            <font-awesome-icon icon="comment" class="shrink-0" />
            <div>
              <p class="font-semibold text-sm">Motif du rejet</p>
              <p class="text-sm mt-0.5">{{ demandeDetail.commentaireAdmin }}</p>
            </div>
          </div>
        </div>

        <!-- Infos latérales (1/3) -->
        <div class="space-y-4">
          <div class="card bg-base-100 shadow-sm">
            <div class="card-body gap-3">
              <h2 class="card-title text-base">Informations</h2>
              <div>
                <p class="text-xs text-base-content/50 uppercase tracking-wide font-semibold mb-0.5">Soumis le</p>
                <p class="text-sm">{{ formatDate(demandeDetail.createdAt) }}</p>
              </div>
              <div v-if="demandeDetail.traiteLe">
                <p class="text-xs text-base-content/50 uppercase tracking-wide font-semibold mb-0.5">Traité le</p>
                <p class="text-sm">{{ formatDate(demandeDetail.traiteLe) }}</p>
              </div>
              <div v-if="demandeDetail.traiteParNom">
                <p class="text-xs text-base-content/50 uppercase tracking-wide font-semibold mb-0.5">Traité par</p>
                <p class="text-sm">{{ demandeDetail.traiteParNom }}</p>
              </div>
              <div v-if="demandeDetail.pays">
                <p class="text-xs text-base-content/50 uppercase tracking-wide font-semibold mb-0.5">Territoire</p>
                <p class="text-sm">{{ demandeDetail.pays }}</p>
              </div>
            </div>
          </div>

          <!-- Humantech : ce que la page a demandé (migration 96) -->
          <div v-if="demandeDetail.humantech?.profil || demandeDetail.humantech?.langues?.length" class="card bg-base-100 shadow-sm">
            <div class="card-body gap-3 text-sm">
              <h2 class="card-title text-base">Fiche Humantech</h2>
              <div v-if="demandeDetail.humantech.inscritPour === 'proche'" class="alert alert-info py-2 text-sm">
                Inscrit par un proche, pour <strong>{{ demandeDetail.humantech.nomPersonne }}</strong>.
              </div>
              <img v-if="photoFiche" :src="photoFiche" alt="Photo de la fiche" class="h-24 w-24 rounded-full object-cover">
              <p v-if="demandeDetail.humantech.profil"><span class="text-base-content/60">Profil :</span> {{ demandeDetail.humantech.profil }}</p>
              <p v-if="demandeDetail.humantech.situation">
                <span class="text-base-content/60">Situation :</span> {{ SITUATIONS_HUMANTECH[demandeDetail.humantech.situation] }}<template v-if="demandeDetail.humantech.pays">, {{ demandeDetail.humantech.pays }}</template>
              </p>
              <p v-if="demandeDetail.humantech.langues.length"><span class="text-base-content/60">Langues :</span> {{ demandeDetail.humantech.langues.join(', ') }}</p>
              <p v-if="demandeDetail.humantech.durees.length"><span class="text-base-content/60">Durées :</span> {{ demandeDetail.humantech.durees.join(', ') }}</p>
              <p v-if="demandeDetail.humantech.formats.length"><span class="text-base-content/60">Formats :</span> {{ demandeDetail.humantech.formats.join(', ') }}</p>
              <div v-if="demandeDetail.humantech.sujets.length">
                <p class="text-base-content/60">Sujets</p>
                <div class="mt-1 flex flex-wrap gap-1">
                  <span v-for="s in demandeDetail.humantech.sujets" :key="s" class="badge badge-outline badge-sm" :class="{ 'badge-warning': demandeDetail.humantech.sujetsNouveaux.includes(s) }">{{ s }}</span>
                </div>
                <p v-if="demandeDetail.humantech.sujetsNouveaux.length" class="mt-1 text-xs text-base-content/60">
                  En jaune : sujets proposés, absents de la liste. Valider la fiche les ajoute à la liste.
                </p>
              </div>
              <p v-if="demandeDetail.humantech.consentementLe" class="text-base-content/60">Accord pour être contacté donné le {{ formatDate(demandeDetail.humantech.consentementLe) }}</p>
            </div>
          </div>

          <!-- Vérification d'identité : après la validation -->
          <div v-if="demandeDetail.humantech && demandeDetail.statut === 'valide'" class="card bg-base-100 shadow-sm">
            <div class="card-body gap-3 text-sm">
              <h2 class="card-title text-base">Vérification d'identité</h2>
              <template v-if="demandeDetail.humantech.verifiee">
                <p><span class="badge badge-success badge-sm">Vérifiée</span> le {{ formatDate(demandeDetail.humantech.verifieeLe) }} par {{ demandeDetail.humantech.verifieePar }}</p>
                <p v-if="demandeDetail.humantech.inscritPour === 'proche'">Accord de l'aîné entendu : {{ demandeDetail.humantech.accordAineEntendu ? 'oui' : 'non' }}</p>
                <button v-if="peutModifier" type="button" class="btn btn-ghost btn-sm text-error self-start" :disabled="actionLoading" @click="retirerVerif">
                  Retirer la vérification
                </button>
              </template>
              <template v-else>
                <p class="text-base-content/70">Non vérifiée : la fiche est publiée, mais les rencontres en personne restent fermées.</p>
                <button v-if="peutModifier" type="button" class="btn btn-primary btn-sm self-start" :disabled="actionLoading" @click="ouvrirVerification">
                  Marquer comme vérifiée
                </button>
              </template>
            </div>
          </div>
        </div>
      </div>
    </template>

    <!-- Modal de vérification -->
    <Teleport to="body">
      <div v-if="showVerifModal && demandeDetail?.humantech" class="modal modal-open">
        <div class="modal-box max-w-md">
          <h3 class="font-bold text-lg mb-1">Vérifier ce profil</h3>
          <ol class="list-decimal ps-5 text-sm space-y-1 mb-4">
            <li>Appel vidéo avec la bibliothèque vivante elle-même.</li>
            <li>Pièce d'identité montrée pendant l'appel. Elle n'est jamais enregistrée : ni photo, ni capture, ni numéro.</li>
            <li v-if="demandeDetail.humantech.inscritPour === 'proche'">{{ demandeDetail.humantech.nomPersonne }} donne son accord de vive voix, et pas seulement le proche.</li>
          </ol>
          <label class="flex items-start gap-2 text-sm mb-2">
            <input v-model="pieceVue" type="checkbox" class="checkbox checkbox-sm mt-0.5">
            J'ai vu la personne et sa pièce d'identité pendant l'appel, sans rien enregistrer.
          </label>
          <label v-if="demandeDetail.humantech.inscritPour === 'proche'" class="flex items-start gap-2 text-sm">
            <input v-model="accordAine" type="checkbox" class="checkbox checkbox-sm mt-0.5">
            J'ai entendu l'accord de {{ demandeDetail.humantech.nomPersonne }}.
          </label>
          <p v-if="erreurVerif" role="alert" class="alert alert-error mt-3 text-sm">{{ erreurVerif }}</p>
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="showVerifModal = false">Annuler</button>
            <button
              type="button"
              class="btn btn-primary"
              :disabled="actionLoading || !pieceVue || (demandeDetail.humantech.inscritPour === 'proche' && !accordAine)"
              @click="confirmerVerification"
            >
              Marquer comme vérifiée
            </button>
          </div>
        </div>
        <div class="modal-backdrop" @click="showVerifModal = false" />
      </div>
    </Teleport>

    <!-- Modal rejet/révocation -->
    <Teleport to="body">
      <div v-if="showRejetModal" class="modal modal-open">
        <div class="modal-box max-w-md">
          <h3 class="font-bold text-lg mb-1">
            {{ demandeDetail?.statut === 'valide' ? 'Révoquer la validation' : 'Rejeter la demande' }}
          </h3>
          <p class="text-base-content/70 text-sm mb-4">
            Vous pouvez laisser un commentaire pour expliquer le motif.
            L'utilisateur pourra le consulter depuis son profil.
          </p>
          <textarea
            v-model="commentaireRejet"
            rows="4"
            class="textarea textarea-bordered w-full text-sm"
            placeholder="Motif (facultatif : ex : biographie trop courte…)"
          />
          <div class="modal-action">
            <button class="btn btn-ghost" @click="showRejetModal = false">Annuler</button>
            <button
              class="btn btn-error"
              :disabled="actionLoading"
              @click="confirmerRejet"
            >
              <span v-if="actionLoading" class="loading loading-spinner loading-sm" />
              Confirmer
            </button>
          </div>
        </div>
        <div class="modal-backdrop" @click="showRejetModal = false" />
      </div>
    </Teleport>
  </div>
</template>
