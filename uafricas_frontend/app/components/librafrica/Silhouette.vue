<script setup lang="ts">
/** Forme d'un territoire, de la couleur du texte. Le tracé est un fichier à part, gardé par le navigateur. */
const props = defineProps<{ code: string }>()
const c = computed(() => props.code.toLowerCase())
const cadre = computed(() => CADRES_LIBRAFRICA[c.value])
</script>

<template>
  <svg v-if="cadre" :viewBox="cadre.join(' ')" aria-hidden="true" class="shrink-0 fill-current"><use :href="`/librafrica/pays/${c}.svg#p`" /></svg>
</template>
