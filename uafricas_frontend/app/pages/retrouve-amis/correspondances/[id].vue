<script setup lang="ts">
/** Un rapprochement, ouvert depuis la cloche ou un message. */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
const { x, appel } = useAfroconnect()
const id = String(useRoute().params.id)
const { data, error, status, refresh } = useAsyncData<Rapprochement>(`afc-rap-${id}`, () => appel('GET', `/correspondances/${encodeURIComponent(id)}`), { server: false })
useHead({ title: () => `${x('deux.titre')} | Afroconnect` })
</script>

<template>
  <div class="w s2"><h1 class="tt">{{ x('deux.titre') }}</h1>
    <AfroconnectRapprochement v-if="data" :r="data" @change="refresh()" />
    <div v-else-if="error" class="vide"><p>{{ x('deux.absente') }}</p></div><p v-else-if="['idle', 'pending'].includes(status)" class="nt" role="status">{{ x('commun.chargement') }}</p>
    <NuxtLink class="l s2" to="/retrouve-amis/correspondances">{{ x('deux.toutes') }}</NuxtLink></div>
</template>
