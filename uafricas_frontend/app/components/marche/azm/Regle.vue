<script setup lang="ts">
/** La règle d'une activité, en trois gestes (`jeux.<cle>_r1..3`). */
defineProps<{ cle: string }>()
const { x } = useMarche()
</script>

<template><section class="c pale regle"><h2>{{ x('jeux.regle') }}</h2><ol class="g g3" style="list-style: none; padding: 0; margin: 0"><li v-for="i in 3" :key="i" class="rang serre" style="align-items: start"><span class="numero">{{ i }}</span><div><b class="titre">{{ x(`jeux.${cle}_r${i}`) }}</b><p>{{ x(`jeux.${cle}_r${i}_t`) }}</p></div></li></ol></section></template>
