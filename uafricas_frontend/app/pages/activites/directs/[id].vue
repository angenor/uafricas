<script setup lang="ts">
/**
 * Un match en direct (feature 018, US1, US3, US4) : deux pays, un thème, un
 * chrono et une barre de score relue toutes les 3 secondes. Soutien gratuit,
 * une fois par match, compté double pendant le sprint final. En format
 * « créateurs », deux vidéos côte à côte, qu'on peut couper (« score seul »).
 */
import type { CampDirect, EtatMatchAPI, MatchDetailAPI } from '~/composables/useDirect'
import { messageErreurDirect, useHorlogeServeur } from '~/composables/useDirect'

definePageMeta({ layout: false })

const route = useRoute()
const userStore = useUserStore()
const { obtenirMatch, etatMatch, voter } = useDirect()
const { recaler, restant } = useHorlogeServeur()

const id = route.params.id as string
const detail = ref<MatchDetailAPI | null>(null)
const etat = ref<EtatMatchAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const envoi = ref(false)
/** Préférence mémorisée : sur une connexion faible, on ne charge aucune vidéo. */
const scoreSeul = ref(false)

useHead(() => ({ title: detail.value ? `${detail.value.match.titre} | Match en direct | AfricanS` : 'Match en direct | AfricanS' }))

const appliquer = (e: EtatMatchAPI | null) => {
  if (!e) return
  etat.value = e
  recaler(e.serveur_maintenant)
}

let minuteur: ReturnType<typeof setTimeout> | null = null
const relire = async () => {
  try {
    appliquer(await etatMatch(id))
  }
  catch { /* une relecture manquée n'interrompt pas le match */ }
  planifier()
}
/** 3 s en jeu, 15 s avant le début ; plus rien une fois le match clos. */
const planifier = () => {
  if (minuteur) clearTimeout(minuteur)
  const phase = etat.value?.phase
  if (!phase || phase === 'termine' || phase === 'annule') return
  const delai = phase === 'a_venir' && restant(etat.value?.debut_at) > 20 ? 15_000 : 3_000
  minuteur = setTimeout(() => { if (!document.hidden) relire(); else planifier() }, delai)
}

onMounted(async () => {
  scoreSeul.value = localStorage.getItem('direct:score-seul') === '1'
  try {
    detail.value = await obtenirMatch(id)
    appliquer(detail.value?.etat ?? null)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e)
  }
  finally {
    chargement.value = false
  }
  planifier()
})
onBeforeUnmount(() => { if (minuteur) clearTimeout(minuteur) })

watch(scoreSeul, v => localStorage.setItem('direct:score-seul', v ? '1' : '0'))

const restantPhase = computed(() => {
  if (!etat.value) return 0
  return restant(etat.value.phase === 'a_venir' ? etat.value.debut_at : etat.value.fin_at)
})

// Le chrono local franchit une borne avant la prochaine relecture : on relit.
watch(restantPhase, (s, avant) => { if (s === 0 && avant > 0) relire() })

const soutenir = async (camp: CampDirect) => {
  if (!userStore.accessToken) {
    await navigateTo({ path: '/login', query: { redirect: route.fullPath } })
    return
  }
  envoi.value = true
  erreur.value = ''
  try {
    appliquer(await voter(id, camp))
  }
  catch (e) {
    erreur.value = messageErreurDirect(e)
  }
  finally {
    envoi.value = false
  }
}

const videoVisible = computed(() =>
  detail.value?.match.format === 'createurs' && !scoreSeul.value && !!userStore.accessToken
  && (etat.value?.phase === 'en_cours' || etat.value?.phase === 'sprint' || (etat.value?.phase === 'a_venir' && restantPhase.value <= 15 * 60)),
)

const dateDebut = computed(() => detail.value
  ? new Date(detail.value.match.debut_at).toLocaleString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit' })
  : '')
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Matchs en direct' }, { libelle: detail?.match.titre ?? 'Match' }]"
      />
    </template>

    <div class="flex flex-col gap-5 pb-24">
      <div v-if="chargement" class="h-80 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="!detail || !etat" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        {{ erreur || 'Ce match est introuvable.' }}
      </p>
      <template v-else>
        <header class="flex flex-col gap-1 text-center">
          <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-live">Match en direct</p>
          <h1 class="text-[22px]/[1.25] font-bold text-af-encre">{{ detail.match.titre }}</h1>
          <p class="text-[15px]/[1.5] text-af-corps">{{ detail.match.theme }}</p>
          <p v-if="etat.phase === 'a_venir'" class="text-[13px]/[1.4] text-af-atone">Coup d'envoi {{ dateDebut }}</p>
        </header>

        <JeuVideoDirect
          v-if="videoVisible"
          :match-id="detail.match.id"
          :createur-a="detail.match.createur_a"
          :createur-b="detail.match.createur_b"
        />

        <section class="rounded-[10px] border border-af-bordure bg-af-surface p-4 sm:p-5">
          <JeuBarreScoreDirect
            :match="detail.match"
            :etat="etat"
            :restant="restantPhase"
            :envoi="envoi"
            @voter="soutenir"
          />
          <p v-if="erreur" class="mt-3 text-center text-[13px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
          <p v-if="!userStore.accessToken && (etat.phase === 'en_cours' || etat.phase === 'sprint')" class="mt-3 text-center text-[13px]/[1.4] text-af-atone">
            Connectez-vous pour soutenir un camp.
          </p>
        </section>

        <label v-if="detail.match.format === 'createurs'" class="flex items-center justify-center gap-2 text-[13px]/[1.4] text-af-corps">
          <input v-model="scoreSeul" type="checkbox" class="size-4 accent-af-chocolat">
          Score seul (sans vidéo, pour économiser les données)
        </label>

        <details class="rounded-[10px] border border-af-bordure bg-af-surface p-4 text-[14px]/[1.5] text-af-corps">
          <summary class="cursor-pointer font-semibold text-af-encre">Comment ça marche ?</summary>
          <ul class="mt-2 list-disc space-y-1 pl-5">
            <li>Chaque membre soutient un camp, une seule fois par match. C'est gratuit.</li>
            <li>Pendant le sprint final, un soutien compte double.</li>
            <li>À la fin du chrono, le camp qui a le plus de points l'emporte ; à égalité, le match est nul.</li>
            <li>Les comptes créés après le coup d'envoi peuvent soutenir, mais leur voix n'est pas comptée.</li>
          </ul>
        </details>
      </template>
    </div>
  </NuxtLayout>
</template>
