<script setup lang="ts">
/** Les rapprochements du membre : l'accord des deux, un par un. */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
const { x, appel } = useAfroconnect()
const { data, status, refresh } = useAsyncData<Rapprochement[]>('afc-rapproches', () => appel('GET', '/correspondances'), { default: () => [], server: false })
useHead({ title: () => `${x('deux.titre')} | Afroconnect` })
</script>

<template>
  <div class="w s2"><div class="tt"><h1>{{ x('deux.titre') }}</h1><p>{{ x('deux.chapo') }}</p></div>
    <p v-if="['idle', 'pending'].includes(status) && !data.length" class="nt" role="status">{{ x('commun.chargement') }}</p>
    <div v-else-if="!data.length" class="vide"><h2>{{ x('deux.vide') }}</h2><p>{{ x('deux.vide_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/mon-profil">{{ x('accueil.retrouvable') }}</NuxtLink></div>
    <AfroconnectRapprochement v-for="r in data" :key="r.id" :r="r" @change="refresh()" /></div>
</template>
