<script setup lang="ts">
/**
 * Fiche d'une Journée d'un pays (feature 019) : programmation et cycle de vie.
 * Le serveur refuse toute modification dès que le jour a commencé (UTC), et la
 * publication s'il existe déjà une journée publiée à cette date (409).
 */
import type { ConcoursAdminAPI } from '~/composables/useAdminConcours'
import { messageErreurDirect, type PaysDirect } from '~/composables/useAdminDirect'
import {
  CLASSES_ETAT_EVENEMENT,
  LIBELLES_ETAT_EVENEMENT,
  LIBELLES_PHASE_JOURNEE,
  formDepuisJournee,
  journeeFormVide,
  jourLisible,
  nettoyerJourneeForm,
  phaseJournee,
  verifierJourneeForm,
  type JourneeAdminAPI,
} from '~/composables/useAdminJeuEvenements'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = computed(() => String(route.params.id))

const api = useAdminJeuEvenements()

const journee = ref<JourneeAdminAPI | null>(null)
const pays = ref<PaysDirect[]>([])
const concours = ref<ConcoursAdminAPI[]>([])
const form = ref(journeeFormVide())
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')

const phase = computed(() => (journee.value ? phaseJournee(journee.value) : 'a_venir'))
const verrouille = computed(() => !journee.value || journee.value.etat === 'annulee' || phase.value !== 'a_venir')
const concoursEclair = computed(() => concours.value.find(c => c.id === journee.value?.concours_id) ?? null)

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 5000)
}

const remplir = (j: JourneeAdminAPI | null | undefined) => {
  if (!j) return
  journee.value = j
  form.value = formDepuisJournee(j)
}

const executer = async (action: () => Promise<JourneeAdminAPI | null | undefined>, succes: string, defaut?: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    remplir(await action())
    notifier(succes)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, defaut)
  }
  finally {
    enCours.value = false
  }
}

const enregistrer = () => {
  const invalide = verifierJourneeForm(form.value)
  if (invalide) {
    erreur.value = invalide
    return
  }
  executer(() => api.modifierJournee(id.value, nettoyerJourneeForm(form.value)), 'Journée enregistrée.', 'La journée n\'a pas pu être enregistrée.')
}

const publier = () => {
  if (!confirm('Publier cette journée ? Elle sera annoncée la veille dans le fil, et le score sera multiplié le jour J.')) return
  executer(() => api.publierJournee(id.value), 'Journée publiée.')
}

const annuler = () => {
  if (!confirm('Annuler cette journée ? La carte disparaît du fil et le score n\'est plus multiplié ; ce choix est définitif.')) return
  executer(() => api.annulerJournee(id.value), 'Journée annulée.')
}

onMounted(async () => {
  try {
    const [j, p, c] = await Promise.all([api.obtenirJournee(id.value), api.listerPays(), api.listerConcours()])
    pays.value = p
    concours.value = c
    remplir(j)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Journée introuvable.')
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <div>
    <AdminPageHeader
      :titre="journee?.titre ?? 'Journée d\'un pays'"
      :sous-titre="journee ? `${journee.pays} · ${jourLisible(journee.jour)}` : 'Journées d\'un pays'"
    >
      <template #actions>
        <NuxtLink v-if="journee && journee.etat === 'publiee'" :to="`/activites/journees/${journee.id}`" target="_blank" class="btn btn-ghost btn-sm">
          <font-awesome-icon icon="arrow-up-right-from-square" class="mr-1" /> Page publique
        </NuxtLink>
        <NuxtLink to="/admin/activites/journees" class="btn btn-ghost btn-sm">Retour à la liste</NuxtLink>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-64 w-full" />

    <template v-else-if="journee">
      <!-- Cycle de vie -->
      <div class="card mb-6 bg-base-100 shadow-sm">
        <div class="card-body flex-row flex-wrap items-center gap-3">
          <span class="badge" :class="CLASSES_ETAT_EVENEMENT[journee.etat]">{{ LIBELLES_ETAT_EVENEMENT[journee.etat] }}</span>
          <span class="badge badge-outline">{{ LIBELLES_PHASE_JOURNEE[phase] }}</span>
          <span class="text-sm text-base-content/70">
            {{ jourLisible(journee.jour) }} · score × {{ journee.multiplicateur }}
            <template v-if="concoursEclair"> · concours éclair :
              <NuxtLink :to="`/admin/activites/concours/${concoursEclair.id}`" class="link">{{ concoursEclair.titre }}</NuxtLink>
            </template>
          </span>
          <div class="ml-auto flex flex-wrap gap-2">
            <button v-if="journee.etat === 'brouillon' && phase !== 'passee'" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="publier">Publier</button>
            <button v-if="journee.etat !== 'annulee' && phase !== 'passee'" type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="annuler">Annuler la journée</button>
          </div>
        </div>
      </div>

      <form class="card bg-base-100 shadow-sm" @submit.prevent="enregistrer">
        <fieldset class="card-body gap-4" :disabled="verrouille || enCours">
          <h2 class="card-title text-base">Programmation</h2>
          <p v-if="verrouille" class="text-xs text-base-content/60">
            {{ journee.etat === 'annulee' ? 'Une journée annulée ne se modifie plus.' : 'Le jour a commencé : la journée ne se modifie plus.' }}
          </p>
          <AdminJeuFormulaireJournee v-model="form" :pays="pays" :concours="concours" />
          <div v-if="!verrouille" class="flex justify-end">
            <button type="submit" class="btn btn-primary btn-sm">Enregistrer</button>
          </div>
        </fieldset>
      </form>
    </template>
  </div>
</template>
