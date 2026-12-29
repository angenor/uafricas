<script setup lang="ts">
/** Les routes ouvertes d'un membre, sur son profil. L'autre personne n'y est jamais nommée. */
const props = defineProps<{ membre: string }>()
const { x, appel, nom } = useMarche()
const routes = ref<Array<{ de: string, vers: string, le: string }>>([])
onMounted(async () => { routes.value = await appel<typeof routes.value>('GET', `/membres/${props.membre}/routes`).catch(() => []) })
</script>

<template>
  <section v-if="routes.length" class="rounded-lg border border-af-bordure bg-af-surface p-6">
    <h2 class="font-(family-name:--font-af-titre) text-[22px]/[1.3] text-af-encre">{{ x('partout.tampons') }}</h2>
    <ul class="mt-3 flex flex-wrap gap-2"><li v-for="(r, i) in routes" :key="i"><NuxtLink :to="`/marche-africain/route/${r.de}-${r.vers}`" class="inline-flex min-h-11 items-center rounded border-2 border-dashed border-af-vert px-3.5 font-semibold text-af-vert hover:bg-af-sable">{{ x('partout.tampon', { a: nom(r.de), b: nom(r.vers) }) }}</NuxtLink></li></ul>
  </section>
</template>
