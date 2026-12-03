<script setup lang="ts">
/**
 * 0 à 3 étoiles d'une étape (feature 020). Elles s'allument une à une, en
 * mouvement seulement si l'appareil ne demande pas de réduire les animations ;
 * le libellé texte dit toujours le résultat.
 */
const props = withDefaults(defineProps<{
  etoiles: number
  /** Allume les étoiles une à une à l'affichage. */
  anime?: boolean
  taille?: 'petite' | 'grande'
}>(), {
  anime: false,
  taille: 'petite',
})

const emit = defineEmits<{ allumee: [rang: number] }>()

const allumees = ref(props.anime ? 0 : props.etoiles)

onMounted(() => {
  if (!props.anime) return
  const reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  if (reduit) {
    allumees.value = props.etoiles
    return
  }
  for (let k = 1; k <= props.etoiles; k++) {
    setTimeout(() => {
      allumees.value = k
      emit('allumee', k)
    }, 350 * k)
  }
})

const libelle = computed(() =>
  props.etoiles === 0 ? 'Aucune étoile sur 3' : `${props.etoiles} étoile${props.etoiles > 1 ? 's' : ''} sur 3`)
</script>

<template>
  <span class="inline-flex items-center gap-1" role="img" :aria-label="libelle">
    <font-awesome-icon
      v-for="k in 3"
      :key="k"
      icon="fa-solid fa-star"
      :class="[
        props.taille === 'grande' ? 'text-[34px]' : 'text-[14px]',
        k <= allumees ? 'text-amber-400 motion-safe:animate-[etoile-allumee_0.4s_ease-out]' : 'text-af-bordure',
      ]"
    />
  </span>
</template>

<style>
@keyframes etoile-allumee {
  0% { transform: scale(0.3) rotate(-30deg); }
  70% { transform: scale(1.25) rotate(8deg); }
  100% { transform: none; }
}
</style>
