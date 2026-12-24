<script setup lang="ts">
/** Un drapeau à sa taille de texte ; décoratif, le nom du pays est toujours écrit à côté. */
defineProps<{ iso: string }>()
</script>

<template>
  <img :src="drapeauFactcheck(iso)" alt="" class="inline-block h-[18px] w-6 shrink-0 rounded-sm border border-af-bordure object-cover" loading="lazy">
</template>
