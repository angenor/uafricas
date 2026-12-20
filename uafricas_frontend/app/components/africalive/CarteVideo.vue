<template>
  <article class="flex flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <component
      :is="lisible ? LienNuxt : 'div'"
      :to="lisible ? `/evenements/videos/${video.id}` : undefined"
      class="relative block aspect-video overflow-hidden bg-af-fond"
      :aria-label="lisible ? video.titre : undefined"
    >
      <img v-if="video.vignette_url" :src="video.vignette_url" alt="" loading="lazy" class="absolute inset-0 size-full bg-black object-contain">
      <span v-else class="grid size-full place-items-center">
        <font-awesome-icon icon="fa-solid fa-video" class="text-3xl text-af-atone-2" />
      </span>
      <span v-if="lisible" class="absolute inset-0 grid place-items-center" aria-hidden="true">
        <span class="grid size-12 place-items-center rounded-full bg-af-chocolat text-af-surface">
          <font-awesome-icon icon="fa-solid fa-play" class="ms-0.5" />
        </span>
      </span>
      <span v-if="video.duree_ms" class="absolute end-2 bottom-2 rounded-sm bg-black px-1.5 py-0.5 text-[12px]/[1.3] text-white tabular-nums">
        {{ dureeVideo(video.duree_ms) }}
      </span>
    </component>

    <div class="flex flex-1 flex-col gap-2 p-4">
      <p class="text-[13px]/[1.4] text-af-chocolat">{{ libelleInitiative(video.theme, video.theme_autre) }}</p>
      <h3 class="text-[17px]/[1.35]">
        <NuxtLink v-if="lisible" :to="`/evenements/videos/${video.id}`" class="hover:text-af-chocolat">{{ video.titre }}</NuxtLink>
        <template v-else>{{ video.titre }}</template>
      </h3>
      <p v-if="lieu || video.auteur_nom" class="text-[13px]/[1.4] text-af-atone">{{ [video.auteur_nom, lieu].filter(Boolean).join(' · ') }}</p>

      <div v-if="miennes" class="mt-auto flex flex-col gap-2 border-t border-af-bordure pt-3">
        <p class="text-[14px]/[1.4] font-semibold" :class="video.etat === 'publie' ? 'text-af-vert' : video.etat === 'refuse' ? 'text-af-faux' : 'text-af-corps'">
          <font-awesome-icon :icon="etat.icone" class="me-1" />{{ t(etat.cle) }}
        </p>
        <p v-if="video.motif_refus" class="text-[13px]/[1.5] text-af-corps">{{ video.motif_refus }}</p>
        <button type="button" class="self-start text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline" @click="$emit('supprimer')">
          {{ t('commun.actions.supprimer') }}
        </button>
      </div>
    </div>
  </article>
</template>

<script setup lang="ts">
import { dureeVideo, type VideoAfricaliveAPI } from '~/composables/useVideosAfricalive'

const props = defineProps<{
  video: VideoAfricaliveAPI
  /** « Mes vidéos » : état, motif et suppression. */
  miennes?: boolean
}>()
defineEmits<{ supprimer: [] }>()

const { t } = useI18n()
const { libelleInitiative } = useThemesAfricalive()
const nomTerritoire = useNomTerritoire()
const LienNuxt = resolveComponent('NuxtLink')

const lisible = computed(() => Boolean(props.video.video_url) && props.video.etat !== 'refuse')
const lieu = computed(() => [props.video.ville, props.video.pays && nomTerritoire(props.video.pays)].filter(Boolean).join(', '))
const etat = computed(() => {
  if (props.video.etat === 'publie') return { cle: 'africalive.etats.publie', icone: 'fa-solid fa-circle-check' }
  if (props.video.etat === 'refuse') return { cle: 'africalive.etats.refuse', icone: 'fa-solid fa-circle-xmark' }
  if (props.video.traitement === 'en_cours') return { cle: 'africalive.etats.en_cours', icone: 'fa-solid fa-clock' }
  return { cle: 'africalive.etats.en_attente', icone: 'fa-solid fa-clock' }
})
</script>
