<script setup lang="ts">
/** Le niveau de confiance d'un compte : la couleur est toujours doublée d'un mot et d'une icône. */
const props = defineProps<{ niveau: number | null | undefined, type?: string | null }>()
const { x } = useMarche()
const n = computed(() => props.niveau ?? 0)
const cle = computed(() => (n.value === 2 ? (['com', 'adm', 'ass'].includes(props.type ?? '') ? `vert_${props.type}` : 'vert_part') : n.value === 1 ? 'orange' : 'gris'))
</script>

<template>
  <span class="jeton" :class="`n${n}`"><MarcheAzmIcone :nom="n === 2 ? 'shield-check' : n === 1 ? 'shield-half' : 'shield'" />{{ x(`niveaux.${cle}`) }}</span>
</template>
