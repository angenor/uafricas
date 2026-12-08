<script setup lang="ts">
/**
 * Africans Télé International : les chaînes produites par la plateforme
 * (`origine=africans`, 09o), affinées par leurs 44 lignes éditoriales (09u).
 *
 * Les lignes éditoriales n'ont de sens que dans ce périmètre : leur décompte
 * est borné à `origine=africans`, et le filtre l'est toujours.
 */
import type { ThematiqueDecompte } from '~/composables/useMediaSupport'

definePageMeta({ layout: false })

useHead({
  title: 'Africans Télé International | AfricanS',
  meta: [{ name: 'description', content: 'Les chaînes produites par Africans, par ligne éditoriale.' }],
})

const { listerThematiquesDisponibles } = useMediaSupport()

const lignes = ref<ThematiqueDecompte[]>([])
const selection = useSelectionDansUrl()
const total = ref<number | null>(null)

const filtres = computed(() => ({ origine: 'africans', thematiques: selection.value }))

onMounted(async () => {
  lignes.value = await listerThematiquesDisponibles('chaine_tv', 'africans', 'media-groupe-africans-tele-international')
})
</script>

<template>
  <NuxtLayout name="africans-cinema">
    <template #bandeau>
      <MediaEnteteFamilleTele
        famille="international"
        titre="Africans Télé International"
        icone="fa-solid fa-globe"
        description="Les chaînes produites par Africans. Choisissez une ou plusieurs lignes éditoriales pour affiner."
        :nombre="total"
      >
        <MediaChoixFamilleTele
          v-if="lignes.length"
          v-model:selection="selection"
          :items="lignes"
          libelle-tous="Toutes les lignes"
        />
      </MediaEnteteFamilleTele>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: 'Télé', vers: '/medias/tele' }, { libelle: 'International' }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      message-vide="Aucune chaîne Africans ne porte ces lignes éditoriales"
      conseil-vide="Essayez d’en choisir d’autres, ou toutes les lignes."
      @total="total = $event"
    />
  </NuxtLayout>
</template>
