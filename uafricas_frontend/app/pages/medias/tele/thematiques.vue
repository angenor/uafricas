<script setup lang="ts">
/**
 * Africans Thématique : les 22 genres de grille (09s), toutes origines
 * confondues. Plusieurs genres s'entendent comme un OU.
 */
import type { ThematiqueDecompte } from '~/composables/useMediaSupport'

definePageMeta({ layout: false })

useHead({
  title: 'Africans Thématique | AfricanS',
  meta: [{ name: 'description', content: 'Les télés africaines par thématique : culture, sport, information…' }],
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
        description="Toutes les chaînes, quelle que soit leur origine, rangées par thématique. Choisissez-en une ou plusieurs."
        :nombre="total"
      >
        <MediaChoixFamilleTele
          v-if="genres.length"
          v-model:selection="selection"
          :items="genres"
          libelle-tous="Toutes les thématiques"
        />
      </MediaEnteteFamilleTele>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: 'Télé', vers: '/medias/tele' }, { libelle: 'Thématiques' }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      message-vide="Aucune chaîne ne déclare ces thématiques"
      conseil-vide="Essayez d’en choisir d’autres, ou toutes les thématiques."
      @total="total = $event"
    />
  </NuxtLayout>
</template>
