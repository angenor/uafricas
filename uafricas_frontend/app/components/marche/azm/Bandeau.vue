<script setup lang="ts">
/** Le titre d'une page intérieure, sur l'aplat ocre. */
defineProps<{ titre: string, texte?: string }>()
</script>

<template>
  <header class="tete"><div class="w"><h1>{{ titre }}</h1><p v-if="texte" class="s-t">{{ texte }}</p><div v-if="$slots.default" class="rang" style="margin-top: 1rem"><slot /></div></div></header>
</template>
