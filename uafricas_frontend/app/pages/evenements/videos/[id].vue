<script setup lang="ts">
import { useUserStore } from '~/stores/user'

/** Une vidéo d'Africalive. Son auteur la voit aussi avant publication. */
definePageMeta({ layout: false })

const { t } = useI18n()
const id = useRoute().params.id as string
const userStore = useUserStore()
const { obtenir } = useVideosAfricalive()
const { libelleInitiative } = useThemesAfricalive()
const { formaterDate } = useFormatLocale()
const nomTerritoire = useNomTerritoire()

const { data: video, status, refresh } = await useAsyncData(`video-africalive-${id}`, () => obtenir(id).catch(() => null))
// Le serveur ne connaît pas le membre : l'auteur d'une vidéo non publiée la charge ici.
onMounted(() => { if (!video.value && userStore.isAuthenticated) refresh() })
watch(() => userStore.isAuthenticated, (c) => { if (c && !video.value) refresh() })

const lieu = computed(() => [video.value?.ville, video.value?.pays && nomTerritoire(video.value.pays)].filter(Boolean).join(', '))

useHead({ title: () => `${video.value?.titre ?? t('africalive.volets.videos')} - Africalive` })
useApercuSocial(() => video.value && {
  titre: video.value.titre,
  description: video.value.description,
  image: video.value.vignette_url,
  type: 'video.other',
})
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Africalive', vers: '/evenements/liste' },
          { libelle: t('africalive.volets.videos'), vers: '/evenements/videos' },
          ...(video ? [{ libelle: video.titre }] : []),
        ]"
      />
    </template>

    <article v-if="video" class="mx-auto flex w-full max-w-4xl flex-col gap-6">
      <p v-if="video.etat !== 'publie'" role="status" class="rounded-lg border border-af-bordure bg-af-surface px-4 py-3 text-[14px]/[1.5] text-af-corps">
        {{ t(video.traitement === 'en_cours' ? 'africalive.etats.en_cours' : `africalive.etats.${video.etat}`) }}
        <template v-if="video.motif_refus"> : {{ video.motif_refus }}</template>
      </p>

      <AfricaliveLecteur v-if="video.video_url" :url="video.video_url" :titre="video.titre" :poster="video.vignette_url" />

      <header class="flex flex-col gap-3">
        <NuxtLink :to="`/evenements/videos?theme=${video.theme}`" class="text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline">
          {{ libelleInitiative(video.theme, video.theme_autre) }}
        </NuxtLink>
        <h1 class="text-[28px]/[1.25] text-balance sm:text-[34px]/[1.2]">{{ video.titre }}</h1>
        <p class="text-[14px]/[1.5] text-af-atone">
          <NuxtLink v-if="video.auteur_id && video.auteur_nom" :to="`/profil/${video.auteur_id}`" class="font-semibold text-af-encre hover:text-af-chocolat">{{ video.auteur_nom }}</NuxtLink>
          <AfricansPointIdentification v-if="video.auteur_id" :membre="video.auteur_id" class="ms-1.5" />
          <span v-if="lieu"> · {{ lieu }}</span>
          <span> · {{ formaterDate(video.decide_at ?? video.created_at) }}</span>
        </p>
      </header>

      <p class="max-w-[70ch] text-[16px]/[1.65] whitespace-pre-line text-af-corps">{{ video.description }}</p>

      <div class="flex flex-wrap gap-3">
        <AfricansBouton v-if="video.africantive_id" variante="secondaire" icone="fa-solid fa-lightbulb" :vers="`/africantives/${video.africantive_id}`">
          {{ t('africalive.videos.voir_initiative') }}
        </AfricansBouton>
        <CommonBoutonPartager v-if="video.etat === 'publie'" :texte="`${video.titre}, sur Africalive`" />
      </div>
    </article>

    <div v-else-if="status !== 'pending'" class="rounded-lg border border-af-bordure bg-af-surface p-10 text-center">
      <h1 class="text-[22px]/[1.3]">{{ t('africalive.videos.introuvable') }}</h1>
      <AfricansBouton class="mt-5" variante="secondaire" vers="/evenements/videos">{{ t('africalive.videos.toutes') }}</AfricansBouton>
    </div>
  </NuxtLayout>
</template>
