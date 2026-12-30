<script setup lang="ts">
/** Le visage d'un membre : sa photo, sinon son initiale. */
const props = withDefaults(defineProps<{ prenom?: string | null, photo?: string | null, taille?: number }>(), { prenom: '', photo: null, taille: 52 })
const { media } = useAfroconnect()
const casse = ref(false)
watch(() => props.photo, () => { casse.value = false })
</script>

<template>
  <span class="tete" :style="{ width: `${taille}px`, height: `${taille}px`, fontSize: `${taille * 0.42}px` }" aria-hidden="true">
    <img v-if="photo && !casse" :src="media(photo)" alt="" loading="lazy" @error="casse = true"><template v-else>{{ prenom?.charAt(0).toUpperCase() || '?' }}</template>
  </span>
</template>
