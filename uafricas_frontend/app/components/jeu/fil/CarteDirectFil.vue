<template>
  <!-- Un match en direct dans le fil (feature 018, US4) : la barre de score,
       relue toutes les 3 s tant que la carte est à l'écran, et le soutien en
       un geste. Le détail (et la vidéo) se trouve sur la page du match. -->
  <article ref="racine" :id="`carte-jeu-${carte.id}`" class="scroll-mt-24 overflow-hidden rounded-[10px] border bg-af-surface" :class="enJeu ? 'border-af-live' : 'border-af-bordure'">
    <header class="flex items-start gap-3 p-4 pb-3">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-live/10 text-af-live">
        <font-awesome-icon icon="fa-solid fa-tower-broadcast" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-live">Match en direct</p>
        <h3 class="text-[16px]/[1.35] font-bold text-af-encre">{{ carte.match.titre }}</h3>
        <p class="text-[13px]/[1.4] text-af-corps">{{ carte.match.theme }}</p>
      </div>
    </header>
    <div class="px-4 pb-3">
      <JeuBarreScoreDirect compacte :match="carte.match" :etat="etat" :restant="restantPhase" :envoi="envoi" @voter="soutenir" />
      <p v-if="erreur" class="mt-2 text-center text-[13px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
    </div>
    <p class="border-t border-af-bordure px-4 py-3 text-right text-[13px]/[1.4]">
      <NuxtLink :to="`/activites/directs/${carte.match.id}`" class="font-semibold text-af-chocolat hover:underline">
        {{ carte.match.format === 'createurs' ? 'Voir le direct en vidéo' : 'Suivre le match' }}
      </NuxtLink>
    </p>
  </article>
</template>

<script setup lang="ts">
import type { CampDirect, EtatMatchAPI, MatchPublicAPI } from '~/composables/useDirect'
import { messageErreurDirect, useHorlogeServeur } from '~/composables/useDirect'

const props = defineProps<{ carte: { id: string, match: MatchPublicAPI, etat: EtatMatchAPI } }>()

const userStore = useUserStore()
const route = useRoute()
const { etatMatch, voter } = useDirect()
const { recaler, restant } = useHorlogeServeur(1000)

const etat = ref<EtatMatchAPI>(props.carte.etat)
const envoi = ref(false)
const erreur = ref('')
const racine = ref<HTMLElement | null>(null)

const enJeu = computed(() => etat.value.phase === 'en_cours' || etat.value.phase === 'sprint')
const restantPhase = computed(() => restant(etat.value.phase === 'a_venir' ? etat.value.debut_at : etat.value.fin_at))

const appliquer = (e: EtatMatchAPI | null) => {
  if (!e) return
  etat.value = e
  recaler(e.serveur_maintenant)
}

// Relecture seulement quand la carte est visible : un fil long ne doit pas
// interroger le serveur pour des cartes défilées hors de l'écran.
const visible = ref(false)
let observateur: IntersectionObserver | null = null
let minuteur: ReturnType<typeof setInterval> | null = null
onMounted(() => {
  recaler(props.carte.etat.serveur_maintenant)
  observateur = new IntersectionObserver(([e]) => { visible.value = !!e?.isIntersecting })
  if (racine.value) observateur.observe(racine.value)
  minuteur = setInterval(async () => {
    const phase = etat.value.phase
    if (!visible.value || document.hidden || phase === 'termine' || phase === 'annule') return
    if (phase === 'a_venir' && restantPhase.value > 5) return
    try { appliquer(await etatMatch(props.carte.match.id)) }
    catch { /* relecture manquée, la suivante rattrapera */ }
  }, 3000)
})
onBeforeUnmount(() => {
  observateur?.disconnect()
  if (minuteur) clearInterval(minuteur)
})

const soutenir = async (camp: CampDirect) => {
  if (!userStore.accessToken) {
    await navigateTo({ path: '/login', query: { redirect: `${route.path}#carte-jeu-${props.carte.id}` } })
    return
  }
  envoi.value = true
  erreur.value = ''
  try { appliquer(await voter(props.carte.match.id, camp)) }
  catch (e) { erreur.value = messageErreurDirect(e) }
  finally { envoi.value = false }
}
</script>
