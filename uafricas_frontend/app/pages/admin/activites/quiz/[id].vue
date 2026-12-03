<script setup lang="ts">
/**
 * Fiche d'un Grand Quiz (feature 018) : programmation (modifiable en
 * brouillon seulement), publication qui tire les questions, annulation avant
 * le début et suivi de l'avancement.
 */
import {
  CLASSES_ETAT_DIRECT,
  LIBELLES_ETAT_DIRECT,
  dateLisibleDirect,
  dureeQuizSecondes,
  formDepuisQuizSaisie,
  messageErreurDirect,
  quizSaisieVide,
  saisieDepuisQuiz,
  verifierQuizSaisie,
  type ModuleDirect,
  type QuizAdminAPI,
} from '~/composables/useAdminDirect'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = computed(() => String(route.params.id))

const api = useAdminDirect()

const quiz = ref<QuizAdminAPI | null>(null)
const modules = ref<ModuleDirect[]>([])
const saisie = ref(quizSaisieVide())
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')

const maintenant = ref(Date.now())
let minuterie: ReturnType<typeof setInterval> | null = null

const commence = computed(() => !!quiz.value && new Date(quiz.value.debut_at).getTime() <= maintenant.value)
/** Seul un brouillon pas encore commencé se modifie. */
const verrouille = computed(() => !quiz.value || quiz.value.etat !== 'brouillon' || commence.value)

const libelleModule = (code: string) => modules.value.find(m => m.code === code)?.libelle ?? code

const phase = computed(() => {
  const q = quiz.value
  if (!q) return ''
  if (q.etat === 'annule') return 'Annulé'
  if (q.etat === 'brouillon') return commence.value ? 'Brouillon jamais publié' : 'À programmer'
  if (q.close_at) return 'Terminé'
  return commence.value ? 'En cours' : 'À venir'
})

const dureeTotale = computed(() => {
  if (!quiz.value) return ''
  const s = dureeQuizSecondes(quiz.value)
  const min = Math.floor(s / 60)
  const reste = s % 60
  return reste ? `${min} min ${reste} s` : `${min} min`
})

const progression = computed(() => {
  const q = quiz.value
  if (!q || !q.nombre_questions) return 0
  return Math.min(100, Math.round((q.derniere_traitee / q.nombre_questions) * 100))
})

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 5000)
}

const remplir = (q: QuizAdminAPI | null | undefined) => {
  if (!q) return
  quiz.value = q
  saisie.value = saisieDepuisQuiz(q)
}

const executer = async (action: () => Promise<QuizAdminAPI | null | undefined>, succes: string, defaut?: string) => {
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
  const invalide = verifierQuizSaisie(saisie.value)
  if (invalide) {
    erreur.value = invalide
    return
  }
  executer(() => api.modifierQuiz(id.value, formDepuisQuizSaisie(saisie.value)), 'Quiz enregistré.', 'Le quiz n\'a pas pu être enregistré.')
}

const publier = () => {
  if (!confirm('Publier ce quiz ? Les questions seront tirées maintenant et le quiz ne se modifiera plus.')) return
  executer(() => api.publierQuiz(id.value), 'Quiz publié : les questions sont tirées.', 'Le quiz n\'a pas pu être publié.')
}

const annuler = () => {
  if (!confirm('Annuler ce quiz ? Il disparaîtra pour les membres ; ce choix est définitif.')) return
  executer(() => api.annulerQuiz(id.value), 'Quiz annulé.')
}

onMounted(async () => {
  minuterie = setInterval(() => { maintenant.value = Date.now() }, 15_000)
  try {
    const [q, mods] = await Promise.all([api.obtenirQuiz(id.value), api.listerModules().catch(() => [] as ModuleDirect[])])
    modules.value = mods
    remplir(q)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Quiz introuvable.')
  }
  finally {
    chargement.value = false
  }
})

onBeforeUnmount(() => {
  if (minuterie) clearInterval(minuterie)
})
</script>

<template>
  <div>
    <AdminPageHeader :titre="quiz?.titre ?? 'Grand Quiz'" sous-titre="Grand Quiz">
      <template #actions>
        <NuxtLink v-if="quiz && quiz.etat === 'publie'" :to="`/activites/quiz/${quiz.id}`" target="_blank" class="btn btn-ghost btn-sm">
          <font-awesome-icon icon="arrow-up-right-from-square" class="mr-1" /> Page publique
        </NuxtLink>
        <NuxtLink to="/admin/activites/quiz" class="btn btn-ghost btn-sm">Retour à la liste</NuxtLink>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-64 w-full" />

    <template v-else-if="quiz">
      <!-- Cycle de vie -->
      <div class="card mb-6 bg-base-100 shadow-sm">
        <div class="card-body flex-row flex-wrap items-center gap-3">
          <span class="badge" :class="CLASSES_ETAT_DIRECT[quiz.etat]">{{ LIBELLES_ETAT_DIRECT[quiz.etat] }}</span>
          <span class="badge badge-outline">{{ phase }}</span>
          <span class="text-sm text-base-content/70">{{ dateLisibleDirect(quiz.debut_at) }} · durée estimée {{ dureeTotale }}</span>
          <div class="ml-auto flex flex-wrap gap-2">
            <button v-if="quiz.etat === 'brouillon' && !commence" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="publier">Publier</button>
            <button v-if="quiz.etat !== 'annule' && !commence" type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="annuler">Annuler le quiz</button>
          </div>
        </div>
      </div>

      <div class="grid gap-6 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <!-- Fiche -->
        <form class="card bg-base-100 shadow-sm" @submit.prevent="enregistrer">
          <fieldset class="card-body gap-4" :disabled="verrouille || enCours">
            <h2 class="card-title text-base">Programmation</h2>
            <p v-if="verrouille" class="text-xs text-base-content/60">
              {{ quiz.etat === 'annule'
                ? 'Un quiz annulé ne se modifie plus.'
                : quiz.etat === 'publie'
                  ? 'Le quiz est publié et ses questions sont tirées : il ne se modifie plus.'
                  : 'Le début est passé : ce brouillon ne se modifie plus.' }}
            </p>
            <AdminJeuFormulaireQuizDirect v-model="saisie" :modules="modules" />
            <div v-if="!verrouille" class="flex justify-end">
              <button type="submit" class="btn btn-primary btn-sm">Enregistrer</button>
            </div>
          </fieldset>
        </form>

        <!-- Suivi -->
        <section class="card bg-base-100 shadow-sm">
          <div class="card-body gap-4">
            <h2 class="card-title text-base">Suivi</h2>
            <div class="stats stats-vertical bg-base-200 sm:stats-horizontal">
              <div class="stat">
                <div class="stat-title">Inscrits</div>
                <div class="stat-value text-2xl">{{ quiz.inscrits }}</div>
              </div>
              <div class="stat">
                <div class="stat-title">Questions traitées</div>
                <div class="stat-value text-2xl tabular-nums">{{ quiz.derniere_traitee }} / {{ quiz.nombre_questions }}</div>
              </div>
            </div>
            <progress class="progress progress-primary w-full" :value="progression" max="100" />
            <ul class="flex flex-col gap-1 text-sm">
              <li>
                Questions tirées :
                <strong>{{ quiz.tire ? 'oui' : 'non' }}</strong>
                <span v-if="!quiz.tire" class="text-base-content/60"> (au moment de la publication)</span>
              </li>
              <li>Rythme : {{ quiz.duree_question_s }} s par question, {{ quiz.pause_s }} s de pause</li>
              <li>Modules : {{ quiz.modules.map(libelleModule).join(', ') || '—' }}</li>
              <li v-if="quiz.close_at">Clos le {{ dateLisibleDirect(quiz.close_at) }}</li>
            </ul>
          </div>
        </section>
      </div>
    </template>
  </div>
</template>
