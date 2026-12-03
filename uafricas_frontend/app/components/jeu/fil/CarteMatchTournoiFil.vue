<template>
  <!-- Carte d'un match de tournoi dans le fil (feature 017, US5). Même geste
       que la bataille photo : un tap vote, les voix se montrent après. -->
  <article :id="`carte-jeu-${carte.id}`" class="scroll-mt-24 overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
    <header class="flex items-start gap-3 p-4 pb-3">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-trophy" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">
          Tournoi · {{ carte.concours.titre }}
        </p>
        <p class="text-[12px]/[1.4] text-af-atone">{{ carte.tour_libelle }} · {{ reste }}</p>
      </div>
      <NuxtLink :to="`/activites/concours/${carte.concours.id}`" class="shrink-0 text-[12px]/[1.4] font-semibold text-af-chocolat hover:underline">
        Tableau
      </NuxtLink>
    </header>

    <!-- Match vidéo (feature 024) : aperçu et lecture au clic, lecture exclusive,
         vote fermé tant que les deux vidéos n'ont pas été lancées. -->
    <div v-if="estVideo" class="relative grid grid-cols-2 gap-1.5 px-4">
      <div v-for="cote in cotes" :key="cote.photo.participation_id" class="flex min-w-0 flex-col gap-1.5">
        <div
          class="overflow-hidden rounded-lg"
          :class="match.mon_vote === cote.photo.participation_id ? 'ring-3 ring-af-orange ring-offset-2 ring-offset-af-surface' : ''"
        >
          <JeuMediaParticipation
            :ref="(el) => { lecteurs[cote.cle] = el as { pause: () => void } | null }"
            :participation="mediaDuCote(cote.photo)"
            :alt="cote.photo.legende ?? ''"
            classe-cadre="aspect-[3/4] w-full"
            :recadrer="false"
            @lecture="enLecture(cote.cle)"
          />
        </div>
        <p class="truncate text-[13px]/[1.3] font-bold text-af-encre">{{ cote.photo.legende || 'Vidéo' }}</p>
        <p v-if="cote.voix !== undefined" class="text-[15px] font-bold tabular-nums text-af-chocolat">{{ pourcentage(cote.voix) }} %</p>
        <button
          v-else
          type="button"
          class="rounded-full bg-af-chocolat/10 px-3 py-1.5 text-[13px] font-bold text-af-chocolat transition hover:bg-af-chocolat hover:text-white focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:pointer-events-none disabled:opacity-50"
          :disabled="envoi || !!match.mon_vote || termine || !deuxLancees"
          :aria-label="`Voter pour ${cote.photo.legende || 'cette vidéo'}`"
          @click="voterPour(cote.photo.participation_id)"
        >
          Voter
        </button>
      </div>
      <span class="pointer-events-none absolute left-1/2 top-[38%] grid size-10 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full border-[3px] border-af-surface bg-gradient-to-br from-af-orange to-af-chocolat text-[13px] font-bold text-white">VS</span>
    </div>

    <div v-else class="relative grid grid-cols-2 gap-1.5 px-4">
      <button
        v-for="cote in cotes"
        :key="cote.photo.participation_id"
        type="button"
        class="group relative aspect-[3/4] overflow-hidden rounded-lg bg-af-bordure text-left focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat disabled:cursor-default"
        :class="match.mon_vote === cote.photo.participation_id ? 'ring-3 ring-af-orange ring-offset-2 ring-offset-af-surface' : ''"
        :disabled="envoi || !!match.mon_vote || termine"
        :aria-label="`Voter pour ${cote.photo.legende || 'cette photo'}`"
        @click="voterPour(cote.photo.participation_id)"
      >
        <img :src="urlMedia(cote.photo.media_url) ?? ''" :alt="cote.photo.legende ?? ''" loading="lazy" class="size-full object-cover">
        <span class="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/75 to-transparent p-2.5 pt-8 text-[13px]/[1.3] font-bold text-white">
          {{ cote.photo.legende || 'Photo' }}
        </span>
        <span v-if="cote.voix !== undefined" class="absolute inset-0 flex items-center justify-center bg-black/45 text-[28px] font-bold tabular-nums text-white">
          {{ pourcentage(cote.voix) }} %
        </span>
      </button>
      <span class="pointer-events-none absolute left-1/2 top-[45%] grid size-10 -translate-x-1/2 -translate-y-1/2 place-items-center rounded-full border-[3px] border-af-surface bg-gradient-to-br from-af-orange to-af-chocolat text-[13px] font-bold text-white">VS</span>
    </div>

    <p class="px-4 py-3 text-[13px]/[1.4]" :class="erreur ? 'text-af-live' : 'text-af-atone'">
      <template v-if="erreur">{{ erreur }}</template>
      <template v-else-if="match.mon_vote">Vote enregistré. La {{ estVideo ? 'vidéo' : 'photo' }} qui a le plus de voix passe au tour suivant.</template>
      <template v-else-if="!userStore.accessToken">Connectez-vous pour voter.</template>
      <template v-else-if="estVideo && !deuxLancees">Regardez les deux vidéos pour voter.</template>
      <template v-else>Laquelle mérite le tour suivant ?</template>
    </p>
  </article>
</template>

<script setup lang="ts">
import { estVideoMatch, mediaDuCote } from '~/composables/useConcours'
import type { MatchTournoiAPI } from '~/composables/useConcours'
import { tempsRestant } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'

const props = defineProps<{
  carte: { id: string, concours: { id: string, titre: string }, tour_libelle: string, match: MatchTournoiAPI }
}>()

const userStore = useUserStore()
const route = useRoute()
const { voterMatch } = useConcours()

const match = ref<MatchTournoiAPI>({ ...props.carte.match })
const envoi = ref(false)
const erreur = ref('')
const termine = ref(false)

const cotes = computed(() => [
  { cle: 'a' as const, photo: match.value.a!, voix: match.value.voix_a },
  { cle: 'b' as const, photo: match.value.b!, voix: match.value.voix_b },
].filter(c => c.photo))

/*
 * Match vidéo (feature 024) : rien ne se lit seul, lancer l'une met l'autre en
 * pause, et le vote reste fermé tant que les DEUX n'ont pas été lancées.
 */
const estVideo = computed(() => estVideoMatch(match.value.a) || estVideoMatch(match.value.b))
const lancees = reactive({ a: false, b: false })
const lecteurs: Record<'a' | 'b', { pause: () => void } | null> = { a: null, b: null }
const deuxLancees = computed(() => lancees.a && lancees.b)
const enLecture = (cote: 'a' | 'b') => {
  lancees[cote] = true
  lecteurs[cote === 'a' ? 'b' : 'a']?.pause()
}

const pourcentage = (voix: number) => {
  const total = (match.value.voix_a ?? 0) + (match.value.voix_b ?? 0)
  return total ? Math.round((voix * 100) / total) : 50
}

const reste = computed(() => {
  const r = match.value.echeance_at ? tempsRestant(match.value.echeance_at) : ''
  return r === 'terminée' ? 'tour terminé' : `encore ${r}`
})

const voterPour = async (choix: string) => {
  if (!userStore.accessToken) {
    await navigateTo({ path: '/login', query: { redirect: `${route.path}#carte-jeu-${props.carte.id}` } })
    return
  }
  if (estVideo.value && !deuxLancees.value) return
  envoi.value = true
  erreur.value = ''
  try {
    const maj = await voterMatch(props.carte.concours.id, match.value.id, choix)
    if (maj) match.value = maj
  }
  catch (e) {
    const err = e as { status?: number, data?: { error?: string } }
    if (err?.status === 409) {
      termine.value = true
      erreur.value = 'Ce tour vient de se terminer.'
    }
    else {
      erreur.value = err?.data?.error ?? 'Le vote n\'a pas pu être enregistré.'
    }
  }
  finally {
    envoi.value = false
  }
}
</script>
