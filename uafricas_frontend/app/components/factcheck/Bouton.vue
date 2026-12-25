<script setup lang="ts">
/** Bouton de l'application : `plein` (une action par écran), `net` ou `or`. */
withDefaults(defineProps<{ ton?: 'plein' | 'net' | 'or', icone?: string, disabled?: boolean, submit?: boolean }>(), { ton: 'net' })
</script>

<template>
  <button
    :type="submit ? 'submit' : 'button'" :disabled="disabled"
    class="inline-flex min-h-12 items-center justify-center gap-2.5 rounded-lg border-2 px-5 py-2 text-[17px]/[1.25] font-bold transition-colors duration-150 focus-visible:outline-3 focus-visible:outline-offset-2 focus-visible:outline-af-encre disabled:cursor-not-allowed disabled:opacity-45"
    :class="{
      plein: 'border-af-chocolat bg-af-chocolat text-af-surface hover:border-af-chocolat-fonce hover:bg-af-chocolat-fonce',
      net: 'border-af-chocolat/40 bg-af-surface text-af-chocolat hover:border-af-chocolat',
      or: 'border-af-or bg-af-or text-af-encre hover:border-af-orange hover:bg-af-orange',
    }[ton]"
  >
    <font-awesome-icon v-if="icone" :icon="icone" class="rtl:-scale-x-100" />
    <slot />
  </button>
</template>
