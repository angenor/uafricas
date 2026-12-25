<script setup lang="ts">
/** Un thème et sa petite photo ronde ; sans `theme`, « Tout » sur un pagne. */
const props = defineProps<{ theme: string | null, actif: boolean, afro?: boolean }>()
defineEmits<{ choisir: [] }>()
const { locale } = useI18n()
const image = computed(() => {
  if (props.afro) return photo('goree', locale.value).src
  const t = THEMES_FACTCHECK.find(x => x.cle === props.theme)
  return t ? photo(t.photo, locale.value).src : dessin('pagne-kita-1')
})
</script>

<template>
  <button
    type="button" :aria-pressed="actif"
    class="flex min-h-12 shrink-0 items-center gap-2 rounded-lg border pe-2 ps-1 text-start text-[15px]/[1.2] lg:text-[14px]/[1.2] font-bold text-af-encre transition-colors duration-150 focus-visible:outline-3 focus-visible:outline-af-encre"
    :class="actif ? 'border-af-chocolat bg-af-sable-fonce' : 'border-af-bordure bg-af-surface hover:border-af-chocolat'"
    @click="$emit('choisir')"
  >
    <img :src="image" alt="" class="size-10 shrink-0 rounded-full border-2 object-cover" :class="actif ? 'border-af-chocolat' : 'border-af-surface'" loading="lazy">
    {{ afro ? $t('factcheck.lieu.afro') : $t(cleTheme(theme)) }}
  </button>
</template>
