<script setup lang="ts">
import type { Pratique } from '~/utils/goodways'
/** Photo d'une pratique, ou l'icône de son thème quand sa preuve est un document ou un lien. */
const props = defineProps<{ p: Pratique, grande?: boolean, alt?: string | null }>()
const { vignette, grande: pleine } = useEcranGoodways()
const icone = computed(() => (props.p.themes[0] ? ICONES_THEME[props.p.themes[0]] : ICONES.document))
</script>

<template>
  <img v-if="p.photo" :src="grande ? pleine(p) : vignette(p)" :alt="alt ?? ''" :loading="grande ? 'eager' : 'lazy'" class="size-full object-cover" :style="{ objectPosition: p.position ?? '50% 50%' }">
  <span v-else class="grid size-full place-items-center bg-af-sable-fonce text-af-chocolat"><GoodwaysIcone :d="icone" :taille="grande ? 84 : 44" :trait="1.2" /></span>
</template>
