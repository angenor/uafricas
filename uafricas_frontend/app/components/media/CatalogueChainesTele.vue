<script setup lang="ts">
/**
 * Liste des chaînes télé, une rangée par chaîne, chargée au défilement.
 *
 * Partagée par la vitrine et les quatre pages dédiées : la page fixe les
 * filtres, ce composant charge, pagine et dit quand il n'y a rien.
 */
import type { FiltresCatalogueTele } from '~/composables/useCatalogueTele'

const props = withDefaults(defineProps<{
  filtres?: FiltresCatalogueTele
  /** Message affiché quand la sélection ne laisse passer aucune chaîne. */
  messageVide?: string
  conseilVide?: string
}>(), {
  filtres: () => ({}),
  messageVide: undefined,
  conseilVide: undefined,
})

const { t } = useI18n()

const emit = defineEmits<{ total: [valeur: number] }>()

const { sections, total, chargement, charge, encore, rolesParChaine, suivante } = useCatalogueTele(() => props.filtres)

watch(total, valeur => emit('total', valeur), { immediate: true })

/**
 * Sentinelle de fin de liste : atteindre le bas charge la page suivante, sans
 * bouton à presser. Le repli manuel reste offert si l'observation échoue.
 */
const sentinelle = ref<HTMLElement | null>(null)
const { estVisible } = useObservateurVisibilite(sentinelle, { uneSeuleFois: false, marge: '400px' })

watch(estVisible, (visible) => {
  if (visible && encore.value && !chargement.value) suivante()
})
</script>

<template>
  <div class="flex flex-col gap-10">
    <MediaSectionChaine
      v-for="section in sections"
      :key="section.chaine.id"
      :section="section"
      :mon-role="rolesParChaine[section.chaine.id] ?? null"
    />

    <div v-if="chargement" class="flex justify-center py-12">
      <div class="animate-spin rounded-full h-10 w-10 border-b-2 border-af-orange" />
    </div>

    <div v-else-if="charge && !sections.length" class="text-center py-16">
      <p class="text-[16px]/[1.4] font-bold text-af-encre">{{ messageVide ?? t('media.catalogue_chaines_tele.vide') }}</p>
      <p class="mt-2 text-[14px]/[1.4] text-af-corps">{{ conseilVide ?? t('media.catalogue_chaines_tele.vide_conseil') }}</p>
      <slot name="vide" />
    </div>

    <div ref="sentinelle" class="h-px" />

    <div v-if="encore && !chargement" class="flex justify-center pt-4">
      <button
        type="button"
        class="rounded-lg border border-af-bordure px-6 py-2.5 text-[14px]/[1.4] font-bold text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
        @click="suivante"
      >
        {{ t('media.catalogue_chaines_tele.voir_plus') }}

      </button>
    </div>
  </div>
</template>
