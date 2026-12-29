<script setup lang="ts">
/** Dans « Mes contributions » du compte : ce que le membre a apporté à AfroZmarket. */
import { contributionsDe, type Mien } from '~/marche/contributions'

const { x, appel, nomFiliere, formaterNombre, formaterDateCourte } = useMarche()
const d = ref<Mien | null>(null)
const tout = ref(false)
onMounted(async () => { d.value = await appel<Mien>('GET', '/mon-marche').catch(() => null) })
const liste = computed(() => (d.value ? contributionsDe(d.value, nomFiliere, formaterNombre) : []))
const TON = { ok: 'text-af-vert', non: 'text-af-live', attente: 'text-af-chocolat' }
</script>

<template>
  <section v-if="liste.length" class="rounded-lg border border-af-bordure bg-af-surface p-5">
    <h2 class="text-[20px]/[1.3] text-af-encre">AfroZmarket</h2>
    <ul class="mt-2 divide-y divide-af-bordure">
      <li v-for="(y, i) in tout ? liste : liste.slice(0, 5)" :key="i" class="flex items-start justify-between gap-3 py-3">
        <div class="min-w-0">
          <NuxtLink v-if="y.vers" :to="y.vers" class="font-bold text-af-encre underline-offset-4 hover:underline">{{ y.t }}</NuxtLink>
          <b v-else class="text-af-encre">{{ y.t }}</b>
          <p class="text-[14px]/[1.4] text-af-atone">{{ x(`moi.k_${y.k}`) }} · {{ formaterDateCourte(y.date) }}{{ y.motif ? ` · ${y.motif}` : '' }}</p>
        </div>
        <span class="shrink-0 text-[14px]/[1.4] font-bold" :class="TON[y.e]">{{ x(`moi.${y.e}`) }}</span>
      </li>
    </ul>
    <button v-if="!tout && liste.length > 5" type="button" class="mt-2 min-h-11 font-semibold text-af-chocolat underline underline-offset-4" @click="tout = true">{{ x('moi.toutes') }}</button>
  </section>
</template>
