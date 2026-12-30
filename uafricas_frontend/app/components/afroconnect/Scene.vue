<script setup lang="ts">
/** Un décor dessiné (école, quartier, marché…), à la place d'une photo. */
withDefaults(defineProps<{ nom?: string | null, alt?: string }>(), { nom: 'cote', alt: '' })
</script>

<template><img class="sce" :src="`/afroconnect/scenes/${nom || 'cote'}.svg`" :alt="alt" loading="lazy" decoding="async"></template>
