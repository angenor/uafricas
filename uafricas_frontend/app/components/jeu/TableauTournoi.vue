<template>
  <!-- Tableau d'un concours tournoi (feature 017, US4) : un tour par colonne,
       un match par case. On vote d'un tap dans un match ouvert ; les voix ne
       se montrent qu'après son vote, ou une fois le match tranché. -->
  <section class="flex flex-col gap-3">
    <div v-if="chargement" class="h-72 animate-pulse rounded-[10px] bg-af-bordure" />
    <p v-else-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
    <p v-else-if="!tableau || !tableau.tours.length" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-6 text-center text-[14px]/[1.5] text-af-corps">
      Le tableau sera constitué à l'ouverture du tournoi.
    </p>

    <div v-else class="overflow-x-auto pb-2">
      <div class="grid min-w-max auto-cols-[minmax(220px,1fr)] grid-flow-col gap-4">
        <div v-for="t in tableau.tours" :key="t.tour" class="flex flex-col gap-3">
          <h3 class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-atone">{{ t.libelle }}</h3>
          <div class="flex flex-1 flex-col justify-around gap-3">
            <article
              v-for="m in t.matchs"
              :key="m.id"
              class="flex flex-col gap-1.5 rounded-[10px] border bg-af-surface p-2"
              :class="m.ouvert ? 'border-af-chocolat' : 'border-af-bordure'"
            >
              <template v-for="cote in ([['a', m.a, m.voix_a], ['b', m.b, m.voix_b]] as const)" :key="cote[0]">
                <!-- Côté vidéo (feature 024) : aperçu, lecture au clic, vote par un bouton
                     fermé tant que les deux vidéos du match n'ont pas été lancées. -->
                <div
                  v-if="cote[1] && estVideoMatch(cote[1])"
                  class="flex flex-col gap-1.5 rounded-lg p-1"
                  :class="classeLigne(m, cote[1].participation_id)"
                >
                  <!-- `@container` (inline-size) : le cadre 16/9 ne dicte pas sa largeur
                       à la colonne du tableau (sinon il déborde à 375 px). -->
                  <div class="@container w-full">
                    <JeuMediaParticipation
                      :ref="(el) => enregistrer(m.id, cote[0], el)"
                      :participation="mediaDuCote(cote[1])"
                      :alt="cote[1].legende ?? ''"
                      classe-cadre="aspect-video max-h-56 w-full rounded-md"
                      :recadrer="false"
                      @lecture="enLecture(m.id, cote[0])"
                    />
                  </div>
                  <div class="flex items-center gap-2">
                    <span class="min-w-0 flex-1">
                      <span class="block truncate text-[13px]/[1.3] font-semibold text-af-encre">{{ cote[1].legende || 'Vidéo' }}</span>
                      <span v-if="cote[1].seed" class="text-[11px]/[1.3] text-af-atone">Tête de série {{ cote[1].seed }}</span>
                    </span>
                    <span v-if="cote[2] !== undefined && m.a && m.b" class="text-[14px] font-bold tabular-nums text-af-chocolat">{{ cote[2] }}</span>
                    <font-awesome-icon v-if="m.vainqueur_id === cote[1].participation_id" icon="fa-solid fa-check" class="text-af-vert" />
                    <button
                      v-if="votable(m)"
                      type="button"
                      class="shrink-0 rounded-full bg-af-chocolat/10 px-3 py-1 text-[12px] font-bold text-af-chocolat transition hover:bg-af-chocolat hover:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:pointer-events-none disabled:opacity-50"
                      :disabled="!deuxLancees(m) || envoi === m.id"
                      :aria-label="`Voter pour ${cote[1].legende || 'cette vidéo'}`"
                      @click="voterPour(m, cote[1].participation_id)"
                    >
                      Voter
                    </button>
                  </div>
                </div>
                <button
                  v-else-if="cote[1]"
                  type="button"
                  class="flex items-center gap-2 rounded-lg p-1 text-left transition focus-visible:outline-2 focus-visible:outline-af-chocolat disabled:cursor-default"
                  :class="classeLigne(m, cote[1].participation_id)"
                  :disabled="!votable(m) || envoi === m.id"
                  :aria-label="`Voter pour ${cote[1].legende || 'cette photo'}`"
                  @click="voterPour(m, cote[1].participation_id)"
                >
                  <img :src="urlMedia(cote[1].media_url) ?? ''" :alt="cote[1].legende ?? ''" loading="lazy" class="size-12 shrink-0 rounded-md object-cover">
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-[13px]/[1.3] font-semibold text-af-encre">{{ cote[1].legende || 'Photo' }}</span>
                    <span v-if="cote[1].seed" class="text-[11px]/[1.3] text-af-atone">Tête de série {{ cote[1].seed }}</span>
                  </span>
                  <span v-if="cote[2] !== undefined && m.a && m.b" class="text-[14px] font-bold tabular-nums text-af-chocolat">{{ cote[2] }}</span>
                  <font-awesome-icon v-if="m.vainqueur_id === cote[1].participation_id" icon="fa-solid fa-check" class="text-af-vert" />
                </button>
                <p v-else class="rounded-lg p-1 text-[12px]/[1.3] italic text-af-atone">
                  {{ m.tour === 1 ? 'Exempté de ce tour' : 'À déterminer' }}
                </p>
              </template>
              <p v-if="m.ouvert" class="px-1 text-[11px]/[1.3] text-af-atone">
                <template v-if="m.ma_photo">Votre {{ matchVideo(m) ? 'vidéo' : 'photo' }} est dans ce match.</template>
                <template v-else-if="m.mon_vote">Vote enregistré.</template>
                <template v-else-if="matchVideo(m) && !deuxLancees(m)">Regardez les deux vidéos pour voter · {{ reste(m.echeance_at) }}</template>
                <template v-else-if="matchVideo(m)">Votez pour la vidéo de votre choix · {{ reste(m.echeance_at) }}</template>
                <template v-else>Tapez la photo de votre choix · {{ reste(m.echeance_at) }}</template>
              </p>
            </article>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { estVideoMatch, mediaDuCote } from '~/composables/useConcours'
import type { MatchTournoiAPI, TableauTournoiAPI } from '~/composables/useConcours'
import { tempsRestant } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'

const props = defineProps<{ concoursId: string }>()

const userStore = useUserStore()
const route = useRoute()
const { tableau: chargerTableau, voterMatch } = useConcours()

const tableau = ref<TableauTournoiAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const envoi = ref<string | null>(null)

const charger = async () => {
  try {
    tableau.value = await chargerTableau(props.concoursId)
  }
  catch {
    erreur.value = 'Le tableau n\'a pas pu être chargé.'
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

/*
 * Matchs vidéo (feature 024) : comme au vote à l'aveugle, rien ne se lit seul,
 * une vidéo lancée met en pause toutes les autres du tableau, et le vote d'un
 * match reste fermé tant que ses DEUX vidéos n'ont pas été lancées. Le serveur,
 * lui, n'admet la voix qu'après min(plus courte, 20 s) depuis l'ouverture.
 */
type CoteMatch = 'a' | 'b'
const lancees = reactive<Record<string, boolean>>({})
const lecteurs = new Map<string, { pause: () => void }>()
const cle = (matchId: string, cote: CoteMatch) => `${matchId}:${cote}`

const matchVideo = (m: MatchTournoiAPI) => estVideoMatch(m.a) || estVideoMatch(m.b)
const deuxLancees = (m: MatchTournoiAPI) => !!lancees[cle(m.id, 'a')] && !!lancees[cle(m.id, 'b')]

const enregistrer = (matchId: string, cote: CoteMatch, el: unknown) => {
  if (el) lecteurs.set(cle(matchId, cote), el as { pause: () => void })
  else lecteurs.delete(cle(matchId, cote))
}

const enLecture = (matchId: string, cote: CoteMatch) => {
  const k = cle(matchId, cote)
  lancees[k] = true
  for (const [autre, lecteur] of lecteurs) {
    if (autre !== k) lecteur.pause()
  }
}

const votable = (m: MatchTournoiAPI) => m.ouvert && !m.mon_vote && !m.ma_photo && !!m.a && !!m.b

const reste = (echeance: string | null) => {
  if (!echeance) return ''
  const r = tempsRestant(echeance)
  return r === 'terminée' ? 'tour terminé' : `encore ${r}`
}

const classeLigne = (m: MatchTournoiAPI, id: string) => {
  if (m.mon_vote === id) return 'bg-af-orange/15 ring-2 ring-af-orange'
  if (m.vainqueur_id && m.vainqueur_id !== id) return 'opacity-50'
  return votable(m) ? 'hover:bg-af-chocolat/[0.06]' : ''
}

const voterPour = async (m: MatchTournoiAPI, choix: string) => {
  if (!userStore.accessToken) {
    await navigateTo({ path: '/login', query: { redirect: route.fullPath } })
    return
  }
  if (matchVideo(m) && !deuxLancees(m)) return
  envoi.value = m.id
  erreur.value = ''
  try {
    const maj = await voterMatch(props.concoursId, m.id, choix)
    if (maj && tableau.value) {
      for (const t of tableau.value.tours) {
        const i = t.matchs.findIndex(x => x.id === maj.id)
        if (i !== -1) t.matchs[i] = maj
      }
    }
  }
  catch (e) {
    const err = e as { status?: number, data?: { error?: string } }
    erreur.value = err?.status === 409 ? 'Ce tour vient de se terminer.' : (err?.data?.error ?? 'Le vote n\'a pas pu être enregistré.')
    if (err?.status === 409) await charger()
  }
  finally {
    envoi.value = null
  }
}
</script>
