<script setup lang="ts">
/**
 * Une visite guidée (feature 023), dans le gabarit plein écran du jeu.
 *
 *   présentation → arrêt (chercher les détails) → quiz éventuel → arrêt
 *   suivant → … → bilan
 *
 * Le serveur tient tout : quels détails sont trouvés, quand le quiz part,
 * combien d'étoiles. La page ne fait qu'afficher l'état qu'il renvoie, et le
 * rafraîchit après chaque geste.
 */
import type { CorrectionAPI, PresentationAPI, ReponseJoueur, IssueReponse } from '~/composables/useJeu'
import type { BilanVisiteAPI, EtatTentativeAPI } from '~/composables/useVisites'
import type { HumeurGriot } from '~/components/jeu/ludique/Griot.vue'
import { messageErreurJeu } from '~/composables/useJeu'
import { useUserStore } from '~/stores/user'

definePageMeta({ layout: false })

const route = useRoute()
const slug = computed(() => String(route.params.slug))
const userStore = useUserStore()
const visites = useVisites()
const { repondre, declarerInjouable } = useJeu()
const { sonActif, basculerSon, jouer } = useSonsJeu()

const { data: visite, error: erreurPresentation } = await useAsyncData(
  () => `visite-${slug.value}`,
  () => visites.presentation(slug.value),
)

// `urlMedia` lit la configuration : appelée DANS le setup, pas dans un getter
// d'en-tête évalué plus tard hors du contexte de la page (erreur 500 en SSR).
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const vignette = computed(() => {
  const chemin = visite.value?.vignette_url
  if (!chemin) return undefined
  return /^https?:\/\//.test(chemin) ? chemin : `${apiBase}${chemin}`
})
useHead(() => ({ title: visite.value ? `${visite.value.titre} | Visites guidées | AfricanS` : 'Visite guidée | AfricanS' }))
useSeoMeta({
  ogTitle: () => visite.value?.titre ?? 'Visite guidée',
  ogDescription: () => visite.value?.accroche ?? 'Une visite guidée de site africain sur AfricanS.',
  ogImage: () => vignette.value,
})

/** Relit la présentation avec la session (tentative en cours, étoiles du membre). */
const relirePresentation = async () => {
  try {
    const p = await visites.presentation(slug.value)
    if (p) visite.value = p
  }
  catch {
    // La présentation rendue côté serveur reste affichée.
  }
}

// ── État de jeu ────────────────────────────────────────────────────────────
const etat = ref<EtatTentativeAPI | null>(null)
const bilan = ref<BilanVisiteAPI | null>(null)
const quiz = ref<PresentationAPI | null>(null)
const correction = ref<CorrectionAPI | null>(null)
const selection = ref<number | null>(null)
const choix = ref<number | null>(null)
const carte = ref<{ valider: () => void, pret: boolean } | null>(null)
const envoi = ref(false)
const erreur = ref('')
const annonce = ref('')
const quitterOuvert = ref(false)

const arret = computed(() => etat.value?.arret_courant ?? null)
const phase = computed<'presentation' | 'arret' | 'quiz' | 'fin' | 'bilan'>(() => {
  if (bilan.value) return 'bilan'
  if (!etat.value) return 'presentation'
  if (quiz.value) return 'quiz'
  if (!arret.value) return 'fin'
  return 'arret'
})
const enJeu = computed(() => phase.value === 'arret' || phase.value === 'quiz' || phase.value === 'fin')

// Griot : la narration de l'arrêt, puis ses réactions.
const humeur = ref<HumeurGriot>('accueil')
const phraseGriot = ref<string | null>(null)
watch(() => arret.value?.id, () => {
  humeur.value = 'accueil'
  phraseGriot.value = null
})

const hudRang = computed(() => {
  const i = etat.value?.arrets.findIndex(a => a.statut === 'courant') ?? -1
  return i >= 0 ? i + 1 : (etat.value?.arrets.length ?? 0)
})
const hudIssues = computed<Record<number, IssueReponse>>(() =>
  Object.fromEntries((etat.value?.arrets ?? []).map((a, i) => [i + 1, a.statut === 'franchi' ? 'bonne' : undefined]).filter(([, v]) => v)),
)
const pointsObligatoiresRestants = computed(() =>
  arret.value?.points.filter(p => p.obligatoire && p.statut === 'a_trouver').length ?? 0,
)
const dernierArret = computed(() => {
  const a = etat.value?.arrets ?? []
  return a.length > 0 && a.filter(x => x.statut !== 'franchi').length === 1
})

const action = async <T>(f: () => Promise<T>, defaut: string): Promise<T | null> => {
  erreur.value = ''
  envoi.value = true
  try {
    return await f()
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, defaut).replace(/^Conflit\s*:\s*/, '')
    return null
  }
  finally {
    envoi.value = false
  }
}

// ── Gestes ─────────────────────────────────────────────────────────────────
const commencer = async () => {
  if (!userStore.isAuthenticated) {
    await navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
    return
  }
  if (!visite.value) return
  const e = await action(() => visites.commencer(visite.value!.id), 'La visite n\'a pas pu commencer.')
  if (e) etat.value = e
}

const rafraichir = async () => {
  if (!visite.value) return
  const e = await action(() => visites.commencer(visite.value!.id), 'La visite n\'a pas pu être rechargée.')
  if (e) etat.value = e
}

const viser = async (u: number, v: number) => {
  if (!etat.value || !arret.value || envoi.value) return
  const r = await action(() => visites.viser(etat.value!.tentative_id, arret.value!.id, u, v), 'La visée n\'a pas abouti.')
  if (!r) return
  etat.value = r.etat
  if (r.trouve && r.point) {
    jouer('juste')
    humeur.value = 'bravo'
    phraseGriot.value = `Bien vu : ${r.point.libelle} !`
    annonce.value = `Trouvé : ${r.point.libelle}. ${r.point.explication}`
  }
  else {
    jouer('faux')
    humeur.value = 'oups'
    phraseGriot.value = 'Pas là… Cherche encore.'
    annonce.value = 'Rien à cet endroit. Cherchez encore.'
  }
}

const passer = async (pointId: string) => {
  if (!etat.value || !arret.value) return
  const e = await action(() => visites.passer(etat.value!.tentative_id, arret.value!.id, pointId), 'Le détail n\'a pas pu être passé.')
  if (e) etat.value = e
}

const servirQuiz = async () => {
  if (!etat.value || !arret.value) return
  const r = await action(() => visites.servirQuiz(etat.value!.tentative_id, arret.value!.id), 'La question n\'a pas pu être posée.')
  if (r) {
    etat.value = r.etat
    quiz.value = r.presentation
    correction.value = null
    selection.value = null
    choix.value = null
  }
  else {
    // Le refus explique quelque chose (« comptée sans réponse ») : on le garde
    // à l'écran après avoir relu l'état.
    const message = erreur.value
    await rafraichir()
    erreur.value = message
  }
}

const envoyer = async (reponse: ReponseJoueur | number | null) => {
  if (!quiz.value?.epreuve || correction.value || envoi.value || !etat.value?.partie_id) return
  choix.value = typeof reponse === 'number' ? reponse : null
  const c = await action(() => repondre(etat.value!.partie_id!, quiz.value!.rang, reponse), 'Votre réponse n\'a pas pu être enregistrée.')
  if (c) {
    correction.value = c
    if (c.issue === 'bonne') {
      jouer('juste')
      humeur.value = 'bravo'
      phraseGriot.value = 'Bravo, c\'est juste !'
    }
    else {
      jouer('faux')
      humeur.value = 'oups'
      phraseGriot.value = c.issue === 'sans_reponse' ? 'Le temps a filé…' : 'Pas cette fois.'
    }
  }
}

const validerQuiz = () => {
  if (!quiz.value?.epreuve) return
  if (quiz.value.epreuve.type_reponse === 'choix') {
    if (selection.value != null) envoyer(selection.value)
  }
  else {
    carte.value?.valider()
  }
}

const passerInjouable = async () => {
  if (!quiz.value || !etat.value?.partie_id) return
  const c = await action(() => declarerInjouable(etat.value!.partie_id!, quiz.value!.rang), 'L\'épreuve n\'a pas pu être passée.')
  if (c) correction.value = c
}

const apresQuiz = async () => {
  quiz.value = null
  correction.value = null
  await rafraichir()
}

const franchir = async () => {
  if (!etat.value || !arret.value) return
  const e = await action(() => visites.franchir(etat.value!.tentative_id, arret.value!.id), 'Impossible de continuer.')
  if (e) {
    etat.value = e
    if (!e.arret_courant) await terminer()
  }
}

const terminer = async () => {
  if (!etat.value) return
  const b = await action(() => visites.terminer(etat.value!.tentative_id), 'La visite n\'a pas pu être terminée.')
  if (b) {
    bilan.value = b
    jouer('fin')
    relirePresentation()
  }
}

/** L'unique bouton de la barre d'action, selon l'état de l'arrêt. */
const actionArret = computed(() => {
  const a = arret.value
  if (!a) return { libelle: 'Terminer la visite', active: true, faire: terminer }
  if (pointsObligatoiresRestants.value > 0) {
    return {
      libelle: `Encore ${pointsObligatoiresRestants.value} détail${pointsObligatoiresRestants.value > 1 ? 's' : ''} à trouver`,
      active: false,
      faire: () => {},
    }
  }
  if (a.quiz.present && !a.quiz.repondu) return { libelle: 'Répondre à la question', active: true, faire: servirQuiz }
  return { libelle: dernierArret.value ? 'Terminer la visite' : 'Arrêt suivant', active: true, faire: franchir }
})

// Clavier : Entrée déclenche l'action de l'arrêt quand le focus n'est pas
// dans la vue (la vue réserve Entrée à la visée).
const surTouche = (e: KeyboardEvent) => {
  if (quitterOuvert.value) return
  if (phase.value === 'quiz') {
    surToucheQuiz(e)
    return
  }
  if (phase.value !== 'arret') return
  const cible = e.target
  if (cible instanceof Element && cible.closest('[role="application"], button, a, input, textarea, [role="dialog"]')) return
  if (e.key === 'Enter' && actionArret.value.active) {
    e.preventDefault()
    actionArret.value.faire()
  }
  if (e.key === 'Escape') quitterOuvert.value = true
}
/** Quiz : mêmes raccourcis que l'écran de partie (1–4 ou A–D, Entrée). */
const surToucheQuiz = (e: KeyboardEvent) => {
  const cible = e.target
  if (cible instanceof Element && cible.closest('input, textarea, select, [role="dialog"]')) return
  if (e.metaKey || e.ctrlKey || e.altKey) return
  if (e.key === 'Enter') {
    e.preventDefault()
    if (correction.value) apresQuiz()
    else validerQuiz()
    return
  }
  const epreuve = quiz.value?.epreuve
  if (!epreuve || epreuve.type_reponse !== 'choix' || correction.value) return
  const touche = e.key.toLowerCase()
  const index = '123456'.includes(touche) ? '123456'.indexOf(touche) : 'abcdef'.indexOf(touche)
  const proposition = index >= 0 ? epreuve.propositions[index] : undefined
  if (proposition) {
    e.preventDefault()
    selection.value = proposition.cle
  }
}

onMounted(() => {
  window.addEventListener('keydown', surTouche)
  // La présentation rendue côté serveur ignore la tentative en cours et les
  // étoiles du membre. On la relit une fois monté (une relecture pendant
  // l'hydratation serait perdue) dès que le jeton est là : il arrive souvent
  // APRÈS le montage, restauré par `plugins/auth.client.ts`. Ne pas relancer
  // la restauration ici : le refresh token tourne à chaque usage, deux
  // rafraîchissements simultanés révoqueraient la session.
  watch(() => userStore.accessToken, (jeton) => {
    if (jeton && !etat.value) relirePresentation()
  }, { immediate: true })
})
onBeforeUnmount(() => window.removeEventListener('keydown', surTouche))

const quitter = async () => {
  quitterOuvert.value = false
  await navigateTo('/activites/visites')
}

const rejouer = async () => {
  bilan.value = null
  etat.value = null
  await commencer()
}
</script>

<template>
  <NuxtLayout name="africans-jeu">
    <JeuHudPartie
      v-if="enJeu && etat"
      :rang="hudRang"
      :sur="etat.arrets.length"
      :issues="hudIssues"
      :serie="0"
      :score="0"
      :avec-score="false"
      :son-actif="sonActif"
      @quitter="quitterOuvert = true"
      @basculer-son="basculerSon"
    />
    <header v-else class="border-b border-af-bordure bg-af-fond">
      <div class="mx-auto flex w-full max-w-5xl items-center gap-3 px-4 py-3">
        <NuxtLink
          to="/activites/visites"
          class="inline-flex items-center gap-2 rounded-full px-3 py-2 text-[14px] font-bold text-af-corps transition hover:bg-af-bordure/60 hover:text-af-encre"
        >
          <font-awesome-icon icon="fa-solid fa-arrow-left" />
          Visites guidées
        </NuxtLink>
      </div>
    </header>

    <main
      class="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-4 px-4 pt-5"
      :class="phase === 'quiz' ? (correction ? 'pb-[22rem]' : 'pb-32') : enJeu ? 'pb-32' : 'pb-16'"
    >
      <p
        v-if="erreur"
        class="flex items-center gap-2 rounded-[10px] border border-af-live/30 bg-af-live/5 px-4 py-3 text-[14px]/[1.4] text-af-live"
        role="alert"
      >
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" />
        {{ erreur }}
      </p>

      <!-- ── Introuvable ─────────────────────────────────────────────── -->
      <div v-if="erreurPresentation || !visite" class="mx-auto flex max-w-md flex-col items-center gap-4 py-16 text-center">
        <JeuLudiqueGriot humeur="oups" phrase="Cette visite n'existe pas, ou elle a été retirée." :taille="88" />
        <AfricansBouton vers="/activites/visites" icone="fa-solid fa-compass">Voir les visites</AfricansBouton>
      </div>

      <!-- ── Présentation ────────────────────────────────────────────── -->
      <section v-else-if="phase === 'presentation'" class="grid gap-8 py-4 lg:grid-cols-[1.1fr_.9fr] lg:items-center">
        <div class="relative overflow-hidden rounded-3xl bg-af-encre">
          <img
            v-if="visite.vignette_url"
            :src="urlMedia(visite.vignette_url) ?? ''"
            alt=""
            class="aspect-[4/3] w-full object-cover opacity-90"
          >
          <div v-else class="grid aspect-[4/3] place-items-center text-[64px] text-white/30">
            <font-awesome-icon icon="fa-solid fa-compass" />
          </div>
          <span class="absolute top-4 left-4 rounded-full bg-white/90 px-3 py-1 text-[12px] font-bold text-af-encre">
            {{ visite.pays.nom }}
          </span>
        </div>
        <div class="flex flex-col gap-5">
          <div class="flex flex-col gap-2">
            <p class="text-[12px] font-bold tracking-[0.12em] text-af-chocolat uppercase">Visite guidée · {{ visite.site.nom }}</p>
            <h1 class="text-[30px]/[1.1] font-extrabold text-balance text-af-encre sm:text-[38px]/[1.05]">{{ visite.titre }}</h1>
            <p v-if="visite.accroche" class="text-[16px]/[1.5] text-af-corps">{{ visite.accroche }}</p>
          </div>
          <JeuLudiqueGriot humeur="accueil" :phrase="visite.introduction" :taille="72" />
          <dl class="flex flex-wrap gap-x-6 gap-y-2 text-[14px] text-af-corps">
            <div class="flex items-center gap-2"><font-awesome-icon icon="fa-solid fa-route" class="text-af-atone" /><dt class="sr-only">Arrêts</dt><dd>{{ visite.nombre_arrets }} arrêts</dd></div>
            <div class="flex items-center gap-2"><font-awesome-icon icon="fa-solid fa-hourglass-half" class="text-af-atone" /><dt class="sr-only">Durée</dt><dd>{{ visite.duree_minutes }} min</dd></div>
            <div class="flex items-center gap-2"><font-awesome-icon icon="fa-solid fa-circle-question" class="text-af-atone" /><dt class="sr-only">Questions</dt><dd>{{ visite.nombre_quiz }} question{{ visite.nombre_quiz > 1 ? 's' : '' }}</dd></div>
          </dl>
          <div class="flex flex-wrap items-center gap-3">
            <button
              type="button"
              class="h-14 rounded-2xl border-b-4 border-[#7a3510] bg-af-chocolat px-8 text-[17px] font-extrabold text-white transition hover:brightness-110 active:translate-y-px disabled:opacity-60"
              :disabled="envoi"
              @click="commencer"
            >
              {{ visite.ma_tentative ? `Reprendre (arrêt ${visite.ma_tentative.arrets_franchis + 1})` : visite.terminee ? 'Refaire la visite' : 'Commencer la visite' }}
            </button>
            <!-- La session n'est connue que dans le navigateur : rendue côté
                 serveur, la mention ne correspondrait pas à l'hydratation. -->
            <ClientOnly>
              <span v-if="!userStore.isAuthenticated" class="text-[13px] text-af-atone">Connexion demandée pour jouer.</span>
            </ClientOnly>
          </div>
        </div>
      </section>

      <!-- ── Arrêt ───────────────────────────────────────────────────── -->
      <section v-else-if="phase === 'arret' && arret" class="grid gap-5 lg:grid-cols-[1fr_340px]">
        <div class="flex min-w-0 flex-col gap-3">
          <p class="text-[13px] font-bold tracking-[0.06em] text-af-atone uppercase">
            Arrêt {{ arret.ordre }} sur {{ etat!.arrets.length }} · <span class="text-af-chocolat">{{ visite.site.nom }}</span>
          </p>
          <h2 class="text-[24px]/[1.15] font-extrabold text-af-encre">{{ arret.titre }}</h2>
          <div class="h-[52svh] min-h-72">
            <JeuVisiteVueArret :arret="arret" :verrouille="envoi" @viser="viser" />
          </div>
          <p class="text-[13px] text-af-atone">
            {{ arret.nature === 'panorama' ? 'Faites glisser pour regarder autour de vous, touchez un détail pour le viser.' : 'Agrandissez et touchez un détail pour le viser.' }}
          </p>
          <p v-if="arret.credit" class="text-[12px]/[1.4] text-af-atone">
            Photo : {{ arret.credit.auteur }}<template v-if="arret.credit.licence_libelle"> · {{ arret.credit.licence_libelle }}</template>
            <template v-if="arret.credit.source_url">
              · <a :href="arret.credit.source_url" target="_blank" rel="noopener noreferrer" class="underline underline-offset-2 hover:text-af-chocolat">source</a>
            </template>
          </p>
        </div>
        <aside class="flex flex-col gap-5">
          <JeuLudiqueGriot :humeur="humeur" :phrase="phraseGriot ?? arret.narration" :taille="64" />
          <JeuVisiteMissionsArret :arret="arret" :annonce="annonce" @passer="passer" />
        </aside>
      </section>

      <!-- ── Quiz de l'arrêt ─────────────────────────────────────────── -->
      <template v-else-if="phase === 'quiz' && quiz?.epreuve">
        <p class="text-[13px] font-bold tracking-[0.06em] text-af-atone uppercase">
          La question du griot · <span class="text-af-chocolat">{{ arret?.titre }}</span>
        </p>
        <div class="mx-auto w-full max-w-3xl">
          <JeuCarteEpreuve
            ref="carte"
            immersif
            :epreuve="quiz.epreuve"
            :selection="selection"
            :choix="choix"
            :bonne-cle="correction?.bonne_cle ?? null"
            :verrouillee="envoi || correction != null"
            :solution="correction"
            :jouee="correction?.jouee ?? null"
            @selectionner="(cle: number) => { if (!correction) selection = cle }"
            @repondre="envoyer"
            @injouable="passerInjouable"
          >
            <template #minuteur>
              <JeuMinuteur
                :key="quiz.rang"
                :variante="quiz.epreuve.media_type ? 'anneau' : 'barre'"
                :expire-a="quiz.expire_a ?? quiz.maintenant"
                :maintenant="quiz.maintenant"
                :duree-s="30"
                :arrete="correction != null"
                @expire="envoyer(null)"
              />
            </template>
          </JeuCarteEpreuve>
        </div>
      </template>

      <!-- ── Tous les arrêts franchis, fin non enregistrée (reprise) ─── -->
      <div v-else-if="phase === 'fin'" class="mx-auto flex max-w-md flex-col items-center gap-4 py-16 text-center">
        <JeuLudiqueGriot humeur="fin" phrase="Tu as tout vu ! Il ne reste qu'à faire le compte." :taille="88" />
      </div>

      <!-- ── Bilan ───────────────────────────────────────────────────── -->
      <template v-else-if="phase === 'bilan' && bilan">
        <JeuVisiteBilanVisite :bilan="bilan" celebrer />
        <div class="flex justify-center">
          <button type="button" class="text-[14px] font-bold text-af-chocolat underline-offset-2 hover:underline" @click="rejouer">
            Refaire la visite
          </button>
        </div>
      </template>
    </main>

    <!-- Barre d'action de l'arrêt : un seul bouton, toujours au même endroit. -->
    <div
      v-if="phase === 'arret' || phase === 'fin'"
      class="fixed inset-x-0 bottom-0 z-30 border-t border-af-bordure bg-af-fond"
    >
      <div class="mx-auto flex w-full max-w-5xl items-center gap-4 px-4 pt-4 pb-[max(1rem,env(safe-area-inset-bottom))]">
        <p class="hidden min-w-0 flex-1 text-[13px] text-af-atone md:block">
          <template v-if="actionArret.active">
            <kbd class="rounded border border-af-bordure px-1.5 font-af text-[12px]">Entrée</kbd> pour continuer
          </template>
          <template v-else>Les détails facultatifs (bonus) rapportent des étoiles mais ne bloquent pas.</template>
        </p>
        <button
          type="button"
          class="h-14 w-full shrink-0 rounded-2xl border-b-4 text-[17px] font-extrabold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat active:translate-y-px disabled:cursor-not-allowed md:w-80"
          :class="actionArret.active ? 'border-[#7a3510] bg-af-chocolat text-white hover:brightness-110' : 'border-af-bordure bg-af-bordure/70 text-af-atone'"
          :disabled="!actionArret.active || envoi"
          @click="actionArret.faire()"
        >
          <font-awesome-icon v-if="envoi" icon="fa-solid fa-spinner" class="mr-2 animate-spin" />
          {{ actionArret.libelle }}
        </button>
      </div>
    </div>

    <JeuBarreAction
      v-if="phase === 'quiz'"
      :correction="correction"
      :pret="carte?.pret ?? false"
      :envoi="envoi"
      :derniere="false"
      :humeur="humeur"
      :phrase="phraseGriot"
      :raccourcis="quiz?.epreuve?.type_reponse === 'choix'"
      @valider="validerQuiz"
      @continuer="apresQuiz"
    />

    <AfricansModale v-model="quitterOuvert" titre="Quitter la visite ?" ton="chocolat" icone="fa-solid fa-door-open">
      <p class="text-[15px]/[1.5] text-af-corps">
        Votre progression est gardée : vous reprendrez à l'arrêt où vous en êtes.
      </p>
      <div class="mt-6 flex flex-wrap justify-end gap-3">
        <AfricansBouton variante="secondaire" @click="quitterOuvert = false">Continuer la visite</AfricansBouton>
        <AfricansBouton icone="fa-solid fa-xmark" @click="quitter">Quitter</AfricansBouton>
      </div>
    </AfricansModale>
  </NuxtLayout>
</template>
