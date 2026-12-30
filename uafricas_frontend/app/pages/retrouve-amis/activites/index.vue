<script setup lang="ts">
/** Les activités : huit façons de se souvenir, de jouer et de retrouver quelqu'un. */
definePageMeta({ layout: 'afroconnect' })
const { x } = useAfroconnect()
useHead({ title: () => `${x('barre.activites')} | Afroconnect` })
useApercuSocial(() => ({ titre: x('barre.activites'), description: x('activites.chapo'), type: 'website' }))
</script>

<template>
  <div class="w s2"><div class="tt"><h1>{{ x('barre.activites') }}</h1><p class="chapo">{{ x('activites.chapo') }}</p></div><AfroconnectTuiles /></div>
</template>
