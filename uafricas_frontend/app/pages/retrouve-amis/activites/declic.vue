<script setup lang="ts">
/** Le petit déclic : une question d'enfance par jour, et le nom qui revient avec elle. */
definePageMeta({ layout: 'afroconnect' })
const { x } = useAfroconnect()
const N = 6
const q = ref(1)
const choix = ref(0)
onMounted(() => { q.value = Math.floor(Date.now() / 864e5) % N + 1 })
const autre = () => { q.value = q.value % N + 1; choix.value = 0 }
</script>

<template>
  <AfroconnectActivite cle="declic" decor="conte">
    <div class="c etroit"><h2>{{ x(`declic.q${q}`) }}</h2>
      <div class="choix s1"><button v-for="i in 5" :key="i" type="button" :aria-pressed="choix === i" @click="choix = i">{{ x(`declic.q${q}_${i}`) }}</button></div>
      <div v-if="choix" role="status"><p class="verdict bon s1"><MarcheAzmIcone nom="check" />{{ x('declic.note') }}</p><div class="rang s1"><NuxtLink class="b p" :to="{ path: '/retrouve-amis/activites/souviens', query: { de: x(`declic.q${q}_${choix}`) } }">{{ x('declic.envoyer') }}</NuxtLink><NuxtLink class="b" to="/retrouve-amis/nouveau">{{ x('declic.perdu') }}</NuxtLink></div></div>
      <button type="button" class="l s1" @click="autre"><MarcheAzmIcone nom="refresh" />{{ x('declic.autre') }}</button></div>
  </AfroconnectActivite>
</template>
