<script setup lang="ts">
/** Le champ de recherche des avis, le même à l'accueil et sur « On les cherche ». */
const props = defineProps<{ depart?: string }>()
const { x } = useAfroconnect()
const route = useRoute()
const q = ref(props.depart ?? '')
watch(() => props.depart, (v) => { q.value = v ?? '' })
const partir = () => navigateTo({ path: '/retrouve-amis/rechercher', query: { ...(route.path.endsWith('/rechercher') ? route.query : {}), q: q.value.trim() || undefined, page: undefined } })
</script>

<template>
  <form class="cherche" role="search" @submit.prevent="partir"><MarcheAzmIcone nom="search" /><input v-model="q" type="search" :aria-label="x('avis.chercher')" :placeholder="x('avis.chercher')" maxlength="80"><button class="b p">{{ x('avis.bouton') }}</button></form>
</template>
