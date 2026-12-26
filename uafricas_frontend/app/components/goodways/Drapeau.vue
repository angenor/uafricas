<script setup lang="ts">
/** Drapeau tiré de la planche ; sans case pour ce pays, l'image des autres écrans. */
const props = defineProps<{ iso: string | null, rond?: boolean }>()
const position = computed(() => positionDrapeau(props.iso))
</script>

<template>
  <span
    v-if="position" aria-hidden="true" class="inline-block shrink-0 bg-[url(/goodways/drapeaux.webp)] ring-1 ring-af-encre/20"
    :class="rond ? 'size-8 rounded-full bg-[length:1330%_700%]' : 'h-[21px] w-7 rounded-sm bg-[length:1000%_700%]'"
    :style="{ backgroundPosition: position }"
  />
  <img v-else-if="iso" :src="drapeauFactcheck(iso)" alt="" loading="lazy" class="inline-block shrink-0 border border-af-bordure object-cover" :class="rond ? 'size-8 rounded-full' : 'h-[21px] w-7 rounded-sm'">
</template>
