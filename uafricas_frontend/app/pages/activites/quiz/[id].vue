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

const enJeu = computed(() => etat.value?.phase === 'question' || etat.value?.phase === 'revelation')
const statsEnTete = computed(() => {
  const e = etat.value
  if (!e) return []
  const enLice = e.survivants_par_pays.reduce((n, p) => n + p.survivants, 0)
  return [
    { valeur: e.inscrits, libelle: e.inscrits > 1 ? 'joueurs inscrits' : 'joueur inscrit' },
    { valeur: e.nombre_questions, libelle: 'questions' },
    ...(enJeu.value ? [{ valeur: enLice, libelle: 'encore en lice' }] : []),
  ]
})
const surTitre = computed(() => ({
  attente: 'Grand Quiz · bientôt',
  question: 'Grand Quiz · en direct',
  revelation: 'Grand Quiz · en direct',
  termine: 'Grand Quiz · terminé',
  annule: 'Grand Quiz · annulé',
} as Record<string, string>)[etat.value?.phase ?? ''] ?? 'Grand Quiz')
const MEDAILLES: Record<number, string> = { 0: 'bg-af-or text-[#3a2200]', 1: 'bg-[#c9ced6] text-af-encre', 2: 'bg-[#d08a54] text-white' }

const dateDebut = computed(() => etat.value
  ? new Date(etat.value.debut_at).toLocaleString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })
  : '')
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Grand Quiz' }, { libelle: etat?.titre ?? 'Quiz' }]" />
    </template>

    <template #rail>
      <section class="flex flex-col gap-3 rounded-[16px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-regles-quiz">
        <h2 id="titre-regles-quiz" class="flex items-center gap-2 text-[15px] font-extrabold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-bolt" class="text-af-orange" /> Les règles
        </h2>
        <ul class="flex flex-col gap-2.5 text-[13px]/[1.4] text-af-corps">
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-users" /></span> La même question pour tous, au même moment</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-live/15 text-af-live"><font-awesome-icon icon="fa-solid fa-xmark" /></span> Faux ou trop tard : éliminé</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-or/30 text-[#7a5200]"><font-awesome-icon icon="fa-solid fa-trophy" /></span> Les derniers en lice gagnent</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-vert/15 text-af-vert"><font-awesome-icon icon="fa-solid fa-earth-africa" /></span> Leur pays monte au classement</li>
        </ul>
      </section>
      <JeuRailAffrontements actuel="/activites/quiz" />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <div v-if="chargement" class="h-80 animate-pulse rounded-[22px] bg-af-bordure" />
      <JeuEtatVide v-else-if="!etat" titre="Ce quiz s'est envolé." :texte="erreur || 'Il est introuvable.'">
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
      </JeuEtatVide>
      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="surTitre"
          :titre="etat.titre"
          :accroche="etat.phase === 'attente' ? `Coup d'envoi ${dateDebut}.` : undefined"
          :images="['/medias-jeu/culture/kora.jpg']"
          :regles="etat.phase === 'attente' ? ['Même question pour tous', 'Faux = éliminé', 'Le dernier gagne'] : []"
          :stats="statsEnTete"
        >
          <template v-if="etat.phase === 'attente' || (etat.phase === 'question' && etat.numero === 1 && !etat.moi?.inscrit)" #action>
            <span v-if="etat.moi?.inscrit" class="inline-flex items-center gap-2 rounded-full bg-[#2fbf4a] px-4 py-2 text-[14px] font-extrabold text-[#062b0f]">
              <font-awesome-icon icon="fa-solid fa-check" /> Inscrit : restez sur cette page
            </span>
            <JeuBoutonJeu v-else icone="fa-solid fa-bolt" :desactive="envoi" @click="participer">
              {{ !userStore.accessToken ? 'Se connecter pour jouer' : etat.phase === 'attente' ? 'Je participe' : 'Rejoindre maintenant' }}
            </JeuBoutonJeu>
          </template>
          <template #scene>
            <div class="mx-auto flex flex-col items-center gap-1 rounded-[20px] bg-white/10 px-8 py-6 text-center backdrop-blur-sm">
              <template v-if="etat.phase === 'attente'">
                <span class="text-[12px] font-bold tracking-[0.12em] text-af-orange uppercase">Coup d'envoi dans</span>
                <span class="text-[48px]/[1] font-extrabold tabular-nums">{{ formatChrono(restant(etat.debut_at)) }}</span>
              </template>
              <template v-else-if="enJeu">
                <span class="text-[12px] font-bold tracking-[0.12em] text-af-orange uppercase">Question</span>
                <span class="text-[56px]/[1] font-extrabold tabular-nums">{{ etat.numero }}<span class="text-[24px] text-white/60">/{{ etat.nombre_questions }}</span></span>
              </template>
              <template v-else>
                <font-awesome-icon icon="fa-solid fa-trophy" class="text-[44px] text-af-or" />
                <span class="mt-1 text-[15px] font-extrabold">{{ etat.phase === 'annule' ? 'Annulé' : 'Terminé' }}</span>
              </template>
            </div>
          </template>
        </JeuEnTeteJeu>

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
        <p
          v-if="messageMoi"
          class="self-center rounded-full px-4 py-2 text-center text-[14px]/[1.4] font-extrabold"
          :class="etat.moi?.elimine_a ? 'bg-af-live/10 text-af-live' : 'bg-af-vert/10 text-af-vert'"
          role="status"
        >
          {{ messageMoi }}
        </p>
        <p v-if="erreur" class="text-center text-[13px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>

        <!-- Fin. -->
        <section v-if="etat.phase === 'termine' && etat.resultat" class="flex flex-col gap-5" aria-labelledby="titre-champions-quiz">
          <h2 id="titre-champions-quiz" class="flex items-center gap-2 text-[20px]/[1.3] font-extrabold text-af-encre">
            <font-awesome-icon icon="fa-solid fa-crown" class="text-af-or" />
            {{ etat.resultat.vainqueurs.length > 1 ? 'Les champions' : etat.resultat.vainqueurs.length ? 'Le champion' : 'Aucun vainqueur' }}
          </h2>
          <ul v-if="etat.resultat.vainqueurs.length" class="flex flex-wrap gap-2.5">
            <li v-for="v in etat.resultat.vainqueurs" :key="v.nom" class="inline-flex items-center gap-2 rounded-full bg-af-or/25 py-1.5 pr-4 pl-1.5 text-[14.5px] font-extrabold text-af-encre ring-2 ring-af-or">
              <span class="grid size-8 place-items-center rounded-full bg-af-or text-[#3a2200]"><font-awesome-icon icon="fa-solid fa-crown" /></span>
              {{ v.nom }}<span v-if="v.pays" class="font-semibold text-af-corps">· {{ v.pays }}</span>
            </li>
          </ul>
          <template v-if="etat.resultat.pays.length">
            <h3 class="text-[16px] font-extrabold text-af-encre">Les pays</h3>
            <ol class="flex flex-col gap-2" role="list">
              <li v-for="(p, i) in etat.resultat.pays" :key="p.pays" class="flex items-center gap-3 rounded-[14px] border border-af-bordure bg-af-surface px-4 py-2.5 text-[14px]/[1.4]">
                <span class="grid size-8 shrink-0 place-items-center rounded-full text-[13px] font-extrabold tabular-nums" :class="MEDAILLES[i] ?? 'bg-af-bordure text-af-corps'">{{ i + 1 }}</span>
                <span class="min-w-0 flex-1 truncate font-bold text-af-encre">{{ p.pays }}</span>
                <span class="shrink-0 text-af-corps"><strong class="text-af-encre">{{ p.survivants }}</strong> en lice · <strong class="text-af-encre">{{ p.bonnes }}</strong> bonnes</span>
              </li>
            </ol>
          </template>
        </section>
        <JeuEtatVide v-else-if="etat.phase === 'annule'" titre="Ce quiz a été annulé." texte="Le prochain Grand Quiz arrive bientôt." />

        <!-- Les survivants par pays, pendant le quiz. -->
        <section v-if="enJeu && etat.survivants_par_pays.length" class="flex flex-col gap-2.5" aria-labelledby="titre-survivants">
          <h2 id="titre-survivants" class="text-[15px] font-extrabold text-af-encre">Encore en lice, par pays</h2>
          <ul class="flex flex-wrap gap-2">
            <li v-for="p in etat.survivants_par_pays" :key="p.pays" class="inline-flex items-center gap-1.5 rounded-full border border-af-bordure bg-af-surface px-3 py-1 text-[13px]/[1.4] font-semibold text-af-corps">
              {{ p.pays }} <span class="rounded-full bg-af-orange px-2 text-[12px] font-extrabold tabular-nums text-af-encre">{{ p.survivants }}</span>
            </li>
          </ul>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
