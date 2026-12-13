<template>
  <section v-if="participations.length" class="rounded-lg border border-af-bordure bg-af-surface p-6">
    <h2 class="text-[17px]/[1.4] font-bold text-af-encre">{{ t('jeu.mes_participations.titre') }}</h2>
    <ul class="mt-4 flex flex-col divide-y divide-af-bordure" role="list">
      <li v-for="p in participations" :key="p.id" class="flex items-center gap-4 py-3">
        <!-- Vignette seule : une vidéo se regarde sur la page du concours, pas dans 56 px. -->
        <span class="relative size-14 shrink-0 overflow-hidden rounded-lg bg-af-fond">
          <img
            v-if="p.media_type !== 'video' || p.vignette_url"
            :src="urlMedia(p.media_type === 'video' ? p.vignette_url : p.media_url) ?? undefined"
            alt=""
            class="size-full object-cover"
          >
          <span v-if="p.media_type === 'video'" class="absolute inset-0 grid place-items-center bg-black/30 text-white">
            <font-awesome-icon icon="fa-solid fa-play" class="text-sm" aria-label="Vidéo" />
          </span>
        </span>
        <div class="min-w-0 flex-1">
          <NuxtLink :to="`/activites/concours/${p.concours_id}`" class="font-bold text-af-encre hover:text-af-chocolat">{{ p.concours_titre }}</NuxtLink>
          <p v-if="p.annee || p.recit" class="truncate text-[13px]/[1.4] text-af-corps">
            <template v-if="p.annee">Vers {{ p.annee }}</template><template v-if="p.annee && p.recit"> · </template>{{ p.recit }}
          </p>
          <p class="text-[13px]/[1.4] text-af-corps">
            {{ t(LIBELLES_MA_PARTICIPATION[p.etat]) }}
            <template v-if="p.phase"> · {{ libellePhase(p.phase) }}</template>
            <template v-if="p.motif_rejet"> · {{ t('jeu.mes_participations.motif', { motif: p.motif_rejet }) }}</template>
          </p>
        </div>
        <div class="shrink-0 text-end text-[13px]/[1.4]">
          <p v-if="p.rang" class="font-bold text-af-encre">{{ p.rang }}<sup>{{ suffixeRang(p.rang) }}</sup> {{ t('jeu.mes_participations.place') }}</p>
          <p v-if="p.taux != null" class="text-af-atone">{{ t('jeu.mes_participations.taux', { taux: p.taux }) }}</p>
          <p v-if="p.gain" class="font-bold text-af-vert">+{{ formaterNombre(p.gain) }}</p>
        </div>
      </li>
    </ul>
  </section>
</template>

<script setup lang="ts">
import {
  LIBELLES_MA_PARTICIPATION,
  LIBELLES_PHASE_PUBLIQUE,
  type ParticipationHistoriqueAPI,
} from '~/composables/useConcours'

/** Les participations du membre à des concours, dans « Mes activités » (FR-059). */
const { t } = useI18n()
const { formaterNombre } = useFormatLocale()
const suffixeRang = useSuffixeRang()
const { mesParticipations } = useConcours()
const participations = ref<ParticipationHistoriqueAPI[]>([])

const libellePhase = (phase: string) => {
  const cle = LIBELLES_PHASE_PUBLIQUE[phase as keyof typeof LIBELLES_PHASE_PUBLIQUE]
  return cle ? t(cle) : ''
}

onMounted(async () => {
  try {
    participations.value = (await mesParticipations()) ?? []
  }
  catch {
    participations.value = []
  }
})
</script>
