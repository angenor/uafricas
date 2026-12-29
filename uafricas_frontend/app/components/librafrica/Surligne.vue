<script setup lang="ts">
defineProps<{ texte: string, racines: readonly string[] }>()
</script>

<template><template v-for="(m, i) in surligner(texte, racines)" :key="i"><mark v-if="m.marque" class="rounded bg-af-or text-af-encre">{{ m.texte }}</mark><template v-else>{{ m.texte }}</template></template></template>
