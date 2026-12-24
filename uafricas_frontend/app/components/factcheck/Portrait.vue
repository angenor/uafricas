<script setup lang="ts">
/** Un joueur : sa photo ou son initiale, et le drapeau de son pays. */
defineProps<{ nom: string, photo?: string | null, pays?: string | null }>()
</script>

<template>
  <span class="relative inline-block shrink-0" aria-hidden="true">
    <img v-if="photo" :src="photo" alt="" class="size-12 rounded-full object-cover">
    <span v-else class="grid size-12 place-items-center rounded-full bg-af-sable font-(family-name:--font-af-titre) text-[23px] text-af-chocolat">{{ nom.charAt(0) }}</span>
    <FactcheckDrapeau v-if="pays" :iso="pays" class="absolute -end-2 -bottom-1" />
  </span>
</template>
