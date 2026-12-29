<script setup lang="ts">
/** La règle d'une activité, en trois gestes (`jeux.<cle>_r1..3`). */
defineProps<{ cle: string }>()
const { x } = useMarche()
</script>

<template><section class="c pale"><h2>{{ x('jeux.regle') }}</h2><ol class="g g3" style="list-style: none; padding: 0; margin: 0"><li v-for="i in 3" :key="i" class="rang serre" style="align-items: start"><span class="rond" style="background: var(--color-af-or); width: 38px; height: 38px">{{ i }}</span><div><b>{{ x(`jeux.${cle}_r${i}`) }}</b><p>{{ x(`jeux.${cle}_r${i}_t`) }}</p></div></li></ol></section></template>
