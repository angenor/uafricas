<template>
  <!-- Silhouette d'un pays, tirée des contours de la carte (svg-maps, CC BY 4.0).
       Le cadrage se calcule une fois monté : sans lui, la forme serait minuscule. -->
  <svg :viewBox="cadre" :width="taille" :height="taille" aria-hidden="true" class="shrink-0" :class="classe">
    <path v-if="chemin" ref="trace" :d="chemin" fill="currentColor" />
  </svg>
</template>

<script setup lang="ts">
import World from '@svg-maps/world'

const props = withDefaults(defineProps<{ iso: string, taille?: number, classe?: string }>(), { taille: 36, classe: '' })
const chemin = computed(() => (World as { locations: { id: string, path: string }[] }).locations.find(l => l.id === props.iso.toLowerCase())?.path ?? '')
const trace = ref<SVGPathElement | null>(null)
const cadre = ref('0 0 1010 666')
const recadrer = () => {
  const b = trace.value?.getBBox()
  if (!b || !b.width) return
  const c = Math.max(b.width, b.height) * 1.08
  cadre.value = `${b.x + b.width / 2 - c / 2} ${b.y + b.height / 2 - c / 2} ${c} ${c}`
}
onMounted(recadrer)
watch(() => props.iso, () => nextTick(recadrer))
</script>
