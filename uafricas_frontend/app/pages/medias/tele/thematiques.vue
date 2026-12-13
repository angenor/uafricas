<script setup lang="ts">
/**
 * Africans Thématique : les 22 genres de grille (09s), toutes origines
 * confondues. Plusieurs genres s'entendent comme un OU.
 */
import type { ThematiqueDecompte } from '~/composables/useMediaSupport'

definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: 'Africans Thématique | AfricanS',
  meta: [{ name: 'description', content: () => t('media.page_tele_thematiques.meta_description') }],
})

const { listerThematiquesDisponibles } = useMediaSupport()

const genres = ref<ThematiqueDecompte[]>([])
const selection = useSelectionDansUrl()
const total = ref<number | null>(null)

const filtres = computed(() => ({ thematiques: selection.value }))

onMounted(async () => {
  genres.value = await listerThematiquesDisponibles('chaine_tv')
})
</script>

<template>
  <NuxtLayout name="africans-cinema">
    <template #bandeau>
      <MediaEnteteFamilleTele
        famille="thematiques"
        titre="Africans Thématique"
        icone="fa-solid fa-tags"
        :description="t('media.page_tele_thematiques.description')"
        :nombre="total"
      >
        <MediaChoixFamilleTele
          v-if="genres.length"
          v-model:selection="selection"
          :items="genres"
          :libelle-tous="t('media.page_tele_thematiques.toutes')"
        />
      </MediaEnteteFamilleTele>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: t('media.nav.tele'), vers: '/medias/tele' }, { libelle: t('media.nav.thematiques') }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      :message-vide="t('media.page_tele_thematiques.vide')"
      :conseil-vide="t('media.page_tele_thematiques.vide_conseil')"

      @total="total = $event"
    />
  </NuxtLayout>
</template>
