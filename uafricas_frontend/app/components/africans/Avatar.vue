<template>
  <img
    v-if="src"
    :src="src"
    :alt="nom"
    class="shrink-0 rounded-full object-cover"
    :style="dimension"
  />
  <!-- Repli sur les initiales plutôt que sur une silhouette générique : dans un
       fil, une colonne d'icônes identiques ne distingue plus les auteurs. -->
  <span
    v-else
    class="grid shrink-0 place-items-center rounded-full font-bold text-af-surface"
    :style="[dimension, { background: teinte, fontSize: `${Math.round(taille * (initiales.length > 1 ? 0.36 : 0.44))}px` }]"
    :title="nom"
    aria-hidden="true"
  >{{ initiales }}</span>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  nom: string
  src?: string | null
  /** 44 dans la barre supérieure et le fil, 32 en liste, 24 en groupe empilé. */
  taille?: number
}>(), { taille: 44 })

const dimension = computed(() => ({ width: `${props.taille}px`, height: `${props.taille}px` }))

/**
 * Comme les « perles » de la maquette du fil v2 : un aplat de couleur par
 * personne, toujours le même (tiré du nom), lettre claire dessus. Une colonne
 * de visages sans photo se distingue ainsi d'un coup d'œil.
 */
const TEINTES = ['#A74916', '#2B2D6E', '#187A18', '#6B4226', '#8E3D11', '#2A251E', '#8A6200', '#B5481F']
const teinte = computed(() => {
  let h = 0
  for (const c of props.nom) h = (h * 31 + c.charCodeAt(0)) >>> 0
  return TEINTES[h % TEINTES.length]
})

const initiales = computed(() =>
  props.nom
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map(m => m[0]?.toUpperCase() ?? '')
    .join(''),
)
</script>
