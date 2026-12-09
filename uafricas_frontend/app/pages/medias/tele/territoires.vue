<script setup lang="ts">
/**
 * Territoires : les chaînes par territoire COUVERT (`support_territoire`, 09v).
 *
 * Une chaîne couvre un territoire, plusieurs, ou tout le continent : une
 * chaîne continentale remonte donc sous CHAQUE territoire, et ne peut pas être
 * comptée dans le décompte de l'un d'eux. L'API ne filtre qu'un territoire à
 * la fois : la sélection est unique.
 */
import type { TerritoireDecompte } from '~/composables/useMediaSupport'

definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => t('media.page_tele_territoires.meta_titre'),
  meta: [{ name: 'description', content: () => t('media.page_tele_territoires.meta_description') }],
})

const { listerTerritoiresDisponibles } = useMediaSupport()

const territoires = ref<TerritoireDecompte[]>([])
const continentales = ref(0)
const selection = useSelectionDansUrl()
const total = ref<number | null>(null)

const filtres = computed(() => ({ territoire: selection.value[0] || undefined }))

const territoireChoisi = computed(() => territoires.value.find(t => t.id === selection.value[0]))

onMounted(async () => {
  const resultat = await listerTerritoiresDisponibles('chaine_tv')
  territoires.value = resultat.territoires
  continentales.value = resultat.continentales
})
</script>

<template>
  <NuxtLayout name="africans-cinema">
    <template #bandeau>
      <MediaEnteteFamilleTele
        famille="territoires"
        :titre="territoireChoisi ? territoireChoisi.nom : t('media.nav.territoires')"
        icone="fa-solid fa-earth-africa"
        :description="t('media.page_tele_territoires.description')"
        :nombre="total"
      >
        <MediaChoixFamilleTele
          v-if="territoires.length"
          v-model:selection="selection"
          :items="territoires"
          unique
          :libelle-tous="t('media.page_tele_territoires.tous')"
        />
        <p v-if="continentales" class="mt-3 text-[12px]/[1.5] text-white/60">
          <font-awesome-icon icon="fa-solid fa-circle-info" class="mr-1" />
          {{ t('media.page_tele_territoires.continentales', continentales) }}
        </p>
      </MediaEnteteFamilleTele>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: t('media.nav.tele'), vers: '/medias/tele' }, { libelle: t('media.nav.territoires') }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      :message-vide="t('media.page_tele_territoires.vide')"
      :conseil-vide="t('media.page_tele_territoires.vide_conseil')"

      @total="total = $event"
    />
  </NuxtLayout>
</template>
