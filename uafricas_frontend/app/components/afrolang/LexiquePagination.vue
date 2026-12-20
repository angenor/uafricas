<template>
  <nav v-if="total > 1" class="flex items-center justify-center gap-4 text-[14px]" :aria-label="$t('commun.compteurs.page_sur', { page, total })">
    <button type="button" :class="BOUTON" :disabled="page <= 1" :aria-label="$t('afrolang.accueil.page_precedente')" @click="$emit('aller', page - 1)">
      <font-awesome-icon icon="fa-solid fa-chevron-left" class="rtl:rotate-180" />
    </button>
    <span class="tabular-nums text-af-corps">{{ $t('commun.compteurs.page_sur', { page, total }) }}</span>
    <button type="button" :class="BOUTON" :disabled="page >= total" :aria-label="$t('afrolang.accueil.page_suivante')" @click="$emit('aller', page + 1)">
      <font-awesome-icon icon="fa-solid fa-chevron-right" class="rtl:rotate-180" />
    </button>
  </nav>
</template>

<script setup lang="ts">
const BOUTON = 'grid size-11 place-items-center rounded border border-af-bordure bg-af-surface text-af-encre transition hover:border-af-chocolat disabled:opacity-40'

defineProps<{ page: number, total: number }>()
defineEmits<{ aller: [page: number] }>()
</script>
