<template>
  <NuxtLink
    :to="`/activites/concours/${concours.id}`"
    class="group flex flex-col overflow-hidden rounded-lg border-2 border-af-encre/10 bg-af-surface transition hover:-translate-y-1 active:translate-y-1 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat motion-reduce:transition-none"
  >
    <div class="relative grid aspect-[16/8] place-items-center overflow-hidden bg-af-chocolat/[0.08]">
      <img v-if="visuel" :src="visuel" alt="" class="absolute inset-0 size-full object-cover transition duration-500 motion-safe:group-hover:scale-105">
      <font-awesome-icon v-else :icon="concours.format === 'video' ? 'fa-solid fa-video' : 'fa-solid fa-images'" class="text-4xl text-af-chocolat/50" />
      <span class="absolute left-3 top-3 rounded-full px-3 py-1 text-[12px] font-extrabold shadow" :class="classePhase">
        {{ LIBELLES_PHASE_PUBLIQUE[concours.phase] }}
      </span>
    </div>
    <div class="flex flex-1 flex-col gap-2 p-4">
      <p class="text-[12px]/[1.3] font-bold uppercase tracking-wide text-af-atone">
        {{ concours.collection === 'memoire_familles' ? 'Mémoire des familles' : concours.format === 'video' ? 'Défi vidéo' : 'Bataille de photos' }}<template v-if="concours.rattachement"> · {{ libelleModulePlateforme(concours.rattachement) }}</template>
      </p>
      <h3 class="text-[18px]/[1.3] font-extrabold text-af-encre group-hover:text-af-chocolat">{{ concours.titre }}</h3>
      <p class="line-clamp-2 text-[14px]/[1.5] text-af-corps">{{ concours.theme }}</p>
      <p class="mt-auto flex items-center gap-2 pt-2 text-[12.5px]/[1.4] font-semibold text-af-atone">
        <font-awesome-icon icon="fa-solid fa-hourglass-half" />
        <span class="min-w-0 flex-1">{{ echeance }} · {{ concours.participations_publiees }} {{ concours.format === 'video' ? 'vidéo' : 'photo' }}{{ concours.participations_publiees > 1 ? 's' : '' }}</span>
        <span class="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-af-chocolat px-3.5 py-1.5 text-[12.5px] font-extrabold text-white transition group-hover:brightness-110">
          {{ appel }} <font-awesome-icon icon="fa-solid fa-arrow-right" />
        </span>
      </p>
    </div>
  </NuxtLink>
</template>

<script setup lang="ts">
import { LIBELLES_PHASE_PUBLIQUE, type ConcoursPublicAPI } from '~/composables/useConcours'
import { libelleModulePlateforme } from '~/utils/modulesPlateforme'

/** Un concours dans une liste (feature 014) : sa phase et sa prochaine échéance. */
const props = defineProps<{ concours: ConcoursPublicAPI }>()

const visuel = computed(() => urlMedia(props.concours.image_url))

const classePhase = computed(() => ({
  appel: 'bg-af-orange text-white',
  vote: 'bg-af-vert text-white',
  deliberation: 'bg-af-chocolat text-white',
  resultats: 'bg-af-encre text-white',
  annule: 'bg-af-bordure text-af-corps',
}[props.concours.phase]))

const dans = (iso: string) => {
  const ms = new Date(iso).getTime() - Date.now()
  const jours = Math.floor(ms / 86400000)
  if (jours >= 2) return `dans ${jours} jours`
  const heures = Math.max(1, Math.round(ms / 3600000))
  return `dans ${heures} h`
}

/** L'appel à l'action selon la phase. */
const appel = computed(() => ({
  appel: 'Participer',
  vote: 'Voter',
  tableau: 'Suivre',
  deliberation: 'Voir',
  resultats: 'Podium',
  annule: 'Voir',
} as Record<string, string>)[props.concours.phase] ?? 'Voir')

const echeance = computed(() => {
  const c = props.concours
  if (c.phase === 'appel') return `Vote ${dans(c.vote_debut)}`
  if (c.phase === 'vote') return `Résultats ${dans(c.vote_fin)}`
  if (c.phase === 'deliberation') return 'Le jury délibère'
  if (c.phase === 'resultats') return 'Résultats publiés'
  return 'Concours annulé'
})
</script>
