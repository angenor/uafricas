<script setup lang="ts">
/**
 * Grand Quiz (feature 018) : un quiz à élimination joué par tous en même
 * temps, questions tirées à la publication parmi les épreuves jouables.
 * Un quiz naît en brouillon.
 */
import {
  CLASSES_ETAT_DIRECT,
  LIBELLES_ETAT_DIRECT,
  dateLisibleDirect,
  formDepuisQuizSaisie,
  messageErreurDirect,
  quizSaisieVide,
  verifierQuizSaisie,
  type ModuleDirect,
  type QuizAdminAPI,
} from '~/composables/useAdminDirect'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const { listerQuiz, listerModules, creerQuiz } = useAdminDirect()

const quiz = ref<QuizAdminAPI[]>([])
const modules = ref<ModuleDirect[]>([])
const chargement = ref(true)
const erreur = ref('')

const libelleModule = (code: string) => modules.value.find(m => m.code === code)?.libelle ?? code

onMounted(async () => {
  try {
    const [liste, mods] = await Promise.all([listerQuiz(), listerModules().catch(() => [] as ModuleDirect[])])
    quiz.value = liste
    modules.value = mods
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Impossible de charger les quiz.')
  }
  finally {
    chargement.value = false
  }
})

// ── Création ────────────────────────────────────────────
const creationOuverte = ref(false)
const enCours = ref(false)
const erreurCreation = ref('')
const saisie = ref(quizSaisieVide())

const ouvrirCreation = () => {
  erreurCreation.value = ''
  saisie.value = quizSaisieVide()
  creationOuverte.value = true
}

const creer = async () => {
  const invalide = verifierQuizSaisie(saisie.value)
  if (invalide) {
    erreurCreation.value = invalide
    return
  }
  enCours.value = true
  erreurCreation.value = ''
  try {
    const q = await creerQuiz(formDepuisQuizSaisie(saisie.value))
    if (q) await navigateTo(`/admin/activites/quiz/${q.id}`)
  }
  catch (e) {
    erreurCreation.value = messageErreurDirect(e, 'Le quiz n\'a pas pu être créé.')
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Grand Quiz" sous-titre="Quiz à élimination joué par tous en même temps, pays contre pays">
      <template #actions>
        <NuxtLink to="/admin/activites/directs" class="btn btn-ghost btn-sm">Matchs en direct</NuxtLink>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouveau quiz
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!quiz.length" class="py-10 text-center text-base-content/60">Aucun quiz programmé.</p>

    <div v-else class="overflow-x-auto">
      <table class="table table-sm">
        <thead>
          <tr>
            <th>Quiz</th>
            <th>Début</th>
            <th class="text-right">Questions</th>
            <th>Modules</th>
            <th>État</th>
            <th class="text-right">Inscrits</th>
            <th class="text-right">Avancement</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="q in quiz" :key="q.id" class="hover">
            <td>
              <NuxtLink :to="`/admin/activites/quiz/${q.id}`" class="link font-medium">{{ q.titre }}</NuxtLink>
            </td>
            <td class="text-xs">{{ dateLisibleDirect(q.debut_at) }}</td>
            <td class="text-right text-sm">
              {{ q.nombre_questions }}
              <div class="text-xs text-base-content/60">{{ q.duree_question_s }} s + {{ q.pause_s }} s</div>
            </td>
            <td class="text-xs">{{ q.modules.map(libelleModule).join(', ') }}</td>
            <td>
              <span class="badge badge-sm" :class="CLASSES_ETAT_DIRECT[q.etat]">{{ LIBELLES_ETAT_DIRECT[q.etat] }}</span>
              <span v-if="q.tire" class="badge badge-ghost badge-sm ml-1">Tiré</span>
            </td>
            <td class="text-right text-sm">{{ q.inscrits }}</td>
            <td class="text-right text-sm tabular-nums">
              <template v-if="q.close_at">Clos</template>
              <template v-else>{{ q.derniere_traitee }} / {{ q.nombre_questions }}</template>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="creationOuverte" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex max-w-3xl flex-col gap-4" @submit.prevent="creer">
        <h3 class="text-lg font-bold">Nouveau Grand Quiz</h3>
        <div v-if="erreurCreation" class="alert alert-error text-sm" role="alert">{{ erreurCreation }}</div>
        <AdminJeuFormulaireQuizDirect v-model="saisie" :modules="modules" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="creationOuverte = false">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="enCours">Créer le brouillon</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="creationOuverte = false" />
    </div>
  </div>
</template>
