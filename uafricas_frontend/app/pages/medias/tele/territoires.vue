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

useHead({
  title: 'Télés par territoire | AfricanS',
  meta: [{ name: 'description', content: 'Les télés africaines par territoire couvert.' }],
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
        :titre="territoireChoisi ? territoireChoisi.nom : 'Territoires'"
        icone="fa-solid fa-earth-africa"
        description="Les chaînes selon le territoire qu’elles couvrent. Les chaînes continentales apparaissent sous chaque territoire."
        :nombre="total"
      >
        <MediaChoixFamilleTele
          v-if="territoires.length"
          v-model:selection="selection"
          :items="territoires"
          unique
          libelle-tous="Tous les territoires"
        />
        <p v-if="continentales" class="mt-3 text-[12px]/[1.5] text-white/60">
          <font-awesome-icon icon="fa-solid fa-circle-info" class="mr-1" />
          {{ continentales }} chaîne{{ continentales > 1 ? 's' : '' }} continentale{{ continentales > 1 ? 's' : '' }},
          non comptée{{ continentales > 1 ? 's' : '' }} ci-dessus, s’ajoute{{ continentales > 1 ? 'nt' : '' }} à chaque territoire.
        </p>
      </MediaEnteteFamilleTele>
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: 'Télé', vers: '/medias/tele' }, { libelle: 'Territoires' }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      message-vide="Aucune chaîne ne couvre ce territoire"
      conseil-vide="Essayez un autre territoire."
      @total="total = $event"
    />
  </NuxtLayout>
</template>
