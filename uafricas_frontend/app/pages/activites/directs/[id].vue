<script setup lang="ts">
/**
 * Un match en direct (feature 018, US1, US3, US4) : deux pays, un thème, un
 * chrono et une barre de score relue toutes les 3 secondes. Soutien gratuit,
 * une fois par match, compté double pendant le sprint final. En format
 * « créateurs », deux vidéos côte à côte, qu'on peut couper (« score seul »).
 */
import type { CampDirect, EtatMatchAPI, MatchDetailAPI } from '~/composables/useDirect'
import { formatChrono, messageErreurDirect, useHorlogeServeur } from '~/composables/useDirect'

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

/** « Maroc contre Égypte : la bataille des saveurs » : les pays sont dans le face-à-face, le titre garde l'enjeu. */
const titreCourt = computed(() => {
  const t = detail.value?.match.titre ?? ''
  const suite = t.split(' : ')[1]
  return suite ? suite.charAt(0).toUpperCase() + suite.slice(1) : t
})
const PHASES: Record<string, string> = { a_venir: 'à venir', en_cours: 'en direct', sprint: 'sprint final', termine: 'terminé', annule: 'annulé' }
const enJeu = computed(() => etat.value?.phase === 'en_cours' || etat.value?.phase === 'sprint')
const camps = computed(() => {
  const m = detail.value?.match
  if (!m) return []
  return (['a', 'b'] as const).map(c => {
    const p = c === 'a' ? m.pays_a : m.pays_b
    return { camp: c, nom: p.nom, drapeau: p.code_iso2 ? `/medias-jeu/drapeaux/${p.code_iso2.toLowerCase()}.svg` : null, gagne: etat.value?.vainqueur === c, moi: etat.value?.mon_camp === c }
  })
})
const statsEnTete = computed(() => {
  const e = etat.value
  if (!e) return []
  const soutiens = e.soutiens_a + e.soutiens_b
  return [
    { valeur: soutiens, libelle: soutiens > 1 ? 'soutiens' : 'soutien' },
    ...(e.phase === 'a_venir' || enJeu.value ? [{ valeur: formatChrono(restantPhase.value), libelle: e.phase === 'a_venir' ? 'avant le coup d\'envoi' : 'avant la fin' }] : []),
  ]
})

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

    <template #rail>
      <section class="flex flex-col gap-3 rounded-[16px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-regles-match">
        <h2 id="titre-regles-match" class="flex items-center gap-2 text-[15px] font-extrabold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-flag-checkered" class="text-af-orange" /> Les règles
        </h2>
        <ul class="flex flex-col gap-2.5 text-[13px]/[1.4] text-af-corps">
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-heart" /></span> Un soutien gratuit par match</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-live/15 text-af-live"><font-awesome-icon icon="fa-solid fa-bolt" /></span> Sprint final : il compte double</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-or/30 text-[#7a5200]"><font-awesome-icon icon="fa-solid fa-trophy" /></span> Le plus de points au gong l'emporte</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-bordure text-af-corps"><font-awesome-icon icon="fa-solid fa-user-clock" /></span> Compte créé après le coup d'envoi : voix non comptée</li>
        </ul>
      </section>
      <JeuRailAffrontements actuel="/activites/directs" />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <div v-if="chargement" class="h-80 animate-pulse rounded-[22px] bg-af-bordure" />
      <JeuEtatVide v-else-if="!detail || !etat" titre="Ce match a quitté le stade." :texte="erreur || 'Il est introuvable.'">
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
      </JeuEtatVide>
      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="`Match en direct · ${PHASES[etat.phase] ?? ''}`"
          :titre="titreCourt"
          :accroche="etat.phase === 'a_venir' ? `Thème : ${detail.match.theme}. Coup d'envoi ${dateDebut}.` : `Thème : ${detail.match.theme}`"
          :images="camps.map(c => c.drapeau).filter((x): x is string => !!x)"
          :regles="['Choisissez un camp', 'Un soutien par match', 'Sprint : ×2']"
          :stats="statsEnTete"
        >
          <!-- Le face-à-face des deux pays. -->
          <template #scene>
            <div class="relative grid w-full grid-cols-2 gap-3">
              <div
                v-for="c in camps"
                :key="c.camp"
                class="flex flex-col items-center gap-2 rounded-[18px] px-3 py-5 text-center"
                :class="c.gagne ? 'bg-af-or/20 ring-2 ring-af-or' : c.moi ? 'bg-white/15 ring-2 ring-white/60' : 'bg-white/10'"
              >
                <span class="relative">
                  <img v-if="c.drapeau" :src="c.drapeau" alt="" class="h-16 w-24 rounded-lg object-cover shadow-lg ring-2 ring-white/80">
                  <span v-if="c.gagne" class="absolute -top-4 left-1/2 -translate-x-1/2 text-[22px] text-af-or drop-shadow" aria-label="Vainqueur"><font-awesome-icon icon="fa-solid fa-crown" /></span>
                </span>
                <span class="w-full truncate text-[16px] font-extrabold">{{ c.nom }}</span>
                <span class="text-[30px]/[1] font-extrabold tabular-nums">{{ c.camp === 'a' ? etat.points_a : etat.points_b }}<span class="ml-1 text-[13px] font-bold text-white/60">pts</span></span>
                <span v-if="c.moi" class="rounded-full bg-white/20 px-2.5 py-0.5 text-[11.5px] font-bold">votre camp</span>
              </div>
              <span
                class="absolute top-1/2 left-1/2 grid size-13 -translate-1/2 place-items-center rounded-full border-4 border-[#14131C] text-[16px] font-extrabold"
                :class="enJeu ? 'bg-af-live text-white motion-safe:animate-pulse' : 'bg-af-orange text-af-encre'"
                aria-hidden="true"
              >VS</span>
            </div>
          </template>
        </JeuEnTeteJeu>

        <JeuVideoDirect
          v-if="videoVisible"
          :match-id="detail.match.id"
          :createur-a="detail.match.createur_a"
          :createur-b="detail.match.createur_b"
        />

        <section class="rounded-[22px] border-2 border-af-encre/10 bg-af-surface p-4 shadow-[0_6px_0_rgb(0_0_0/0.08)] sm:p-5" aria-label="Le score">
          <JeuBarreScoreDirect
            :match="detail.match"
            :etat="etat"
            :restant="restantPhase"
            :envoi="envoi"
            @voter="soutenir"
          />
          <p v-if="erreur" class="mt-3 text-center text-[13px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
          <p v-if="!userStore.accessToken && enJeu" class="mt-3 text-center text-[13px]/[1.4] text-af-atone">
            Connectez-vous pour soutenir un camp.
          </p>
          <p v-if="etat.phase === 'a_venir'" class="mt-3 text-center text-[13.5px]/[1.4] font-semibold text-af-corps">
            Les soutiens s'ouvrent au coup d'envoi. Revenez dans {{ formatChrono(restantPhase) }} !
          </p>
        </section>

        <label v-if="detail.match.format === 'createurs'" class="flex items-center justify-center gap-2 text-[13px]/[1.4] text-af-corps">
          <input v-model="scoreSeul" type="checkbox" class="size-4 accent-af-chocolat">
          Score seul (sans vidéo, pour économiser les données)
        </label>
      </template>
    </div>
  </NuxtLayout>
</template>
