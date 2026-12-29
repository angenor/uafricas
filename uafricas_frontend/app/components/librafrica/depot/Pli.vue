<script setup lang="ts">
/** Ce qui est facultatif reste fermé, et garde son état. */
defineProps<{ titre: string, texte: string, dans?: boolean }>()
const ouvert = defineModel<boolean>({ default: false })
</script>

<template>
  <details :open="ouvert" class="group/pli min-w-0 rounded-lg [&[open]>summary>svg]:rotate-180" :class="dans ? 'mt-4 bg-af-fond' : 'mb-[18px] border border-af-bordure bg-af-surface'" @toggle="ouvert = ($event.target as HTMLDetailsElement).open">
    <summary class="flex cursor-pointer list-none items-center gap-3.5 rounded-lg [&::-webkit-details-marker]:hidden" :class="dans ? 'px-5 py-3.5' : 'px-[18px] py-4 md:px-[26px] md:py-[18px]'">
      <span class="min-w-0"><b class="block font-(family-name:--font-af-titre) text-[21px] leading-tight font-normal text-af-chocolat-fonce group-hover/pli:text-af-chocolat">{{ titre }}</b><small class="text-[16px] text-af-atone">{{ texte }}</small></span>
      <LibrafricaIcone nom="chevron" class="ms-auto text-af-chocolat transition-transform motion-reduce:transition-none" />
    </summary>
    <div class="pt-1" :class="dans ? 'px-4 pb-5 md:px-5' : 'px-[18px] pb-5 md:px-[26px] md:pb-[26px]'"><slot /></div>
  </details>
</template>
