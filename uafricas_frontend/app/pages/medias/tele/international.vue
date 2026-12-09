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

const { t } = useI18n()

useHead({
  title: 'Africans Télé International | AfricanS',
  meta: [{ name: 'description', content: () => t('media.page_tele_international.meta_description') }],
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
        :description="t('media.page_tele_international.description')"
        :nombre="total"
      >
        <MediaChoixFamilleTele
          v-if="lignes.length"
          v-model:selection="selection"
          :items="lignes"
          :libelle-tous="t('media.page_tele_international.toutes_lignes')"
        />
      </MediaEnteteFamilleTele>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: t('media.nav.tele'), vers: '/medias/tele' }, { libelle: t('media.nav.international') }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      :message-vide="t('media.page_tele_international.vide')"
      :conseil-vide="t('media.page_tele_international.vide_conseil')"

      @total="total = $event"
    />
  </NuxtLayout>
</template>
