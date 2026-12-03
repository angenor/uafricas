<script setup lang="ts">
/**
 * Un Grand Quiz (feature 018, US2) : tout le monde reçoit la même question au
 * même moment ; une mauvaise réponse, ou pas de réponse, élimine. L'état se
 * relit chaque seconde, le chrono se recale sur l'heure du serveur. Un éliminé
 * ou un visiteur continue de regarder, en spectateur.
 */
import type { EtatQuizAPI } from '~/composables/useDirect'
import { formatChrono, messageErreurDirect, useHorlogeServeur } from '~/composables/useDirect'

definePageMeta({ layout: false })

const route = useRoute()
const userStore = useUserStore()
const { etatQuiz, inscrire, repondre } = useDirect()
const { recaler, restant } = useHorlogeServeur(200)

const id = route.params.id as string
const etat = ref<EtatQuizAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const envoi = ref(false)

/** La question en cours, gardée pour l'afficher à la révélation (le serveur ne la renvoie plus). */
const derniereQuestion = ref<{ numero: number, enonce: string, propositions: string[] } | null>(null)
/** Durée de la question, mesurée à sa première lecture, pour la jauge. */
const duree = ref(0)
/** Les choix du joueur, par numéro de question. */
const choix = ref<Record<number, number>>({})

useHead(() => ({ title: etat.value ? `${etat.value.titre} | Grand Quiz | AfricanS` : 'Grand Quiz | AfricanS' }))

const appliquer = (e: EtatQuizAPI | null) => {
  if (!e) return
  recaler(e.serveur_maintenant)
  if (e.phase === 'question' && e.question && derniereQuestion.value?.numero !== e.numero) {
    derniereQuestion.value = { numero: e.numero, ...e.question }
    duree.value = restant(e.fin_phase_at)
  }
  etat.value = e
}

let minuteur: ReturnType<typeof setTimeout> | null = null
const relire = async () => {
  try {
    appliquer(await etatQuiz(id))
    erreur.value = ''
  }
  catch (e) {
    if (!etat.value) erreur.value = messageErreurDirect(e)
  }
  finally {
    chargement.value = false
  }
  planifier()
}
/** Chaque seconde pendant le quiz ; plus espacé en attente ; rien une fois fini. */
const planifier = () => {
  if (minuteur) clearTimeout(minuteur)
  const e = etat.value
  if (e && (e.phase === 'termine' || e.phase === 'annule')) return
  const loin = e?.phase === 'attente' && restant(e.debut_at) > 30
  minuteur = setTimeout(() => { if (!document.hidden) relire(); else planifier() }, loin ? 10_000 : 1_000)
}
onMounted(relire)
onBeforeUnmount(() => { if (minuteur) clearTimeout(minuteur) })

const versConnexion = () => navigateTo({ path: '/login', query: { redirect: route.fullPath } })

const participer = async () => {
  if (!userStore.accessToken) return versConnexion()
  envoi.value = true
  erreur.value = ''
  try {
    appliquer(await inscrire(id))
  }
  catch (e) {
    erreur.value = messageErreurDirect(e)
  }
  finally {
    envoi.value = false
  }
}

const joueEncore = computed(() => !!etat.value?.moi?.inscrit && etat.value.moi.elimine_a === null)
const restantQuestion = computed(() => restant(etat.value?.fin_phase_at))

const choisir = async (proposition: number) => {
  const e = etat.value
  if (!e || e.phase !== 'question' || !joueEncore.value || choix.value[e.numero]) return
  choix.value = { ...choix.value, [e.numero]: proposition }
  try {
    await repondre(id, e.numero, proposition)
  }
  catch (err) {
    const copie = { ...choix.value }
    delete copie[e.numero]
    choix.value = copie
    erreur.value = messageErreurDirect(err)
  }
}

const question = computed(() => {
  const e = etat.value
  if (!e || (e.phase !== 'question' && e.phase !== 'revelation')) return null
  if (e.phase === 'question' && e.question) return { numero: e.numero, ...e.question }
  return derniereQuestion.value?.numero === e.numero ? derniereQuestion.value : null
})

const messageMoi = computed(() => {
  const e = etat.value
  if (!e || e.phase === 'attente' || e.phase === 'termine' || e.phase === 'annule') return null
  if (!e.moi?.inscrit) return userStore.accessToken ? 'Vous regardez en spectateur.' : null
  if (e.moi.elimine_a !== null) return `Éliminé à la question ${e.moi.elimine_a}. Vous regardez la suite en spectateur.`
  if (e.phase === 'revelation') {
    if (e.revelation?.neutralisee) return 'Question neutralisée : personne n\'est éliminé.'
    return e.moi.correcte ? 'Bonne réponse, vous continuez !' : null
  }
  if (e.phase === 'question') {
    if (e.moi.repondu || choix.value[e.numero]) return 'Réponse enregistrée. Verdict dans un instant…'
    if (restantQuestion.value === 0) return 'Temps écoulé…'
  }
  return null
})

const dateDebut = computed(() => etat.value
  ? new Date(etat.value.debut_at).toLocaleString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })
  : '')
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Grand Quiz' }, { libelle: etat?.titre ?? 'Quiz' }]" />
    </template>

    <div class="flex flex-col gap-5 pb-24">
      <div v-if="chargement" class="h-80 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="!etat" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        {{ erreur || 'Ce quiz est introuvable.' }}
      </p>
      <template v-else>
        <header class="flex flex-col gap-1 text-center">
          <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">Grand Quiz</p>
          <h1 class="text-[22px]/[1.25] font-bold text-af-encre">{{ etat.titre }}</h1>
          <p class="text-[13px]/[1.4] text-af-atone">
            {{ etat.nombre_questions }} questions · {{ etat.inscrits }} participant{{ etat.inscrits > 1 ? 's' : '' }}
          </p>
        </header>

        <!-- Avant le coup d'envoi. -->
        <section v-if="etat.phase === 'attente'" class="flex flex-col items-center gap-3 rounded-[10px] border border-af-bordure bg-af-surface p-6 text-center">
          <p class="text-[14px]/[1.4] text-af-corps">Coup d'envoi {{ dateDebut }}</p>
          <p class="text-[40px]/[1] font-bold tabular-nums text-af-encre">{{ formatChrono(restant(etat.debut_at)) }}</p>
          <p v-if="etat.moi?.inscrit" class="rounded-full bg-af-vert/10 px-3 py-1 text-[14px]/[1.4] font-semibold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-check" /> Vous participez. Restez sur cette page.
          </p>
          <AfricansBouton v-else :disabled="envoi" icone="fa-solid fa-bolt" @click="participer">
            {{ userStore.accessToken ? 'Je participe' : 'Se connecter pour participer' }}
          </AfricansBouton>
          <ul class="mt-2 max-w-md list-disc space-y-1 pl-5 text-left text-[13px]/[1.5] text-af-corps">
            <li>Tout le monde reçoit la même question au même moment.</li>
            <li>Une mauvaise réponse, ou pas de réponse à temps, élimine.</li>
            <li>Les derniers en lice gagnent, et leur pays monte au classement.</li>
          </ul>
        </section>

        <!-- Inscription encore ouverte pendant la première question. -->
        <AfricansBouton
          v-if="etat.phase === 'question' && etat.numero === 1 && !etat.moi?.inscrit"
          class="self-center"
          :disabled="envoi"
          icone="fa-solid fa-bolt"
          @click="participer"
        >
          {{ userStore.accessToken ? 'Rejoindre maintenant' : 'Se connecter pour jouer' }}
        </AfricansBouton>

        <!-- Question ou révélation. -->
        <template v-if="question">
          <JeuQuestionQuiz
            :numero="question.numero"
            :total="etat.nombre_questions"
            :enonce="question.enonce"
            :propositions="question.propositions"
            :restant="etat.phase === 'question' ? restantQuestion : null"
            :duree="duree"
            :choix="choix[question.numero] ?? null"
            :bonne="etat.phase === 'revelation' ? (etat.revelation?.bonne_reponse ?? null) : null"
            :actif="etat.phase === 'question' && joueEncore && restantQuestion > 0"
            @choisir="choisir"
          />
          <p v-if="etat.phase === 'revelation' && etat.revelation" class="text-center text-[14px]/[1.5] text-af-corps">
            <strong class="text-af-encre">{{ etat.revelation.part_correcte }} %</strong> ont trouvé ·
            <strong class="text-af-encre">{{ etat.revelation.survivants }}</strong> encore en lice
          </p>
        </template>
        <p v-if="messageMoi" class="text-center text-[14px]/[1.5] font-semibold" :class="etat.moi?.elimine_a ? 'text-af-live' : 'text-af-vert'" role="status">
          {{ messageMoi }}
        </p>
        <p v-if="erreur" class="text-center text-[13px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

        <!-- Fin. -->
        <section v-if="etat.phase === 'termine' && etat.resultat" class="flex flex-col gap-4 rounded-[10px] border border-af-bordure bg-af-surface p-5">
          <h2 class="text-center text-[18px]/[1.3] font-bold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-chocolat" />
            {{ etat.resultat.vainqueurs.length > 1 ? 'Les champions' : etat.resultat.vainqueurs.length ? 'Le champion' : 'Aucun vainqueur' }}
          </h2>
          <ul class="flex flex-wrap justify-center gap-2">
            <li v-for="v in etat.resultat.vainqueurs" :key="v.nom" class="rounded-full bg-af-chocolat/10 px-3 py-1 text-[14px]/[1.4] font-semibold text-af-chocolat">
              {{ v.nom }}<span v-if="v.pays" class="font-normal text-af-corps"> · {{ v.pays }}</span>
            </li>
          </ul>
          <div v-if="etat.resultat.pays.length">
            <h3 class="mb-2 text-[14px]/[1.4] font-bold text-af-encre">Classement des pays</h3>
            <ol class="flex flex-col divide-y divide-af-bordure">
              <li v-for="(p, i) in etat.resultat.pays" :key="p.pays" class="flex items-center gap-3 py-2 text-[14px]/[1.4]">
                <span class="w-6 text-right font-bold tabular-nums text-af-atone">{{ i + 1 }}</span>
                <span class="flex-1 font-semibold text-af-encre">{{ p.pays }}</span>
                <span class="text-af-corps">{{ p.survivants }} en lice · {{ p.bonnes }} bonnes réponses</span>
              </li>
            </ol>
          </div>
        </section>
        <p v-else-if="etat.phase === 'annule'" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
          Ce quiz a été annulé.
        </p>

        <!-- Les survivants par pays, pendant le quiz. -->
        <section v-if="(etat.phase === 'question' || etat.phase === 'revelation') && etat.survivants_par_pays.length" class="rounded-[10px] border border-af-bordure bg-af-surface p-4">
          <h2 class="mb-2 text-[14px]/[1.4] font-bold text-af-encre">Encore en lice, par pays</h2>
          <ul class="flex flex-wrap gap-2">
            <li v-for="p in etat.survivants_par_pays" :key="p.pays" class="rounded-full bg-af-fond px-3 py-1 text-[13px]/[1.4] text-af-corps">
              {{ p.pays }} <strong class="tabular-nums text-af-encre">{{ p.survivants }}</strong>
            </li>
          </ul>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
