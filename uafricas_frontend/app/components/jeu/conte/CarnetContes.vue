<script setup lang="ts">
/**
 * Le carnet de contes (feature 027, FR-030) : une page par conte écouté
 * jusqu'au bout, avec le peuple qui le raconte, sa morale, la date de la
 * première veillée et la meilleure note. Un conte retiré y reste, avec la
 * mention de son retrait (FR-040), mais ne se réécoute plus.
 */
import type { CarnetContesAPI } from '~/composables/useContes'
import { urlConte } from '~/composables/useContes'

const { carnet } = useContes()
const donnees = ref<CarnetContesAPI | null>(null)
const erreur = ref(false)
onMounted(async () => {
  try {
    donnees.value = await carnet()
  }
  catch {
    erreur.value = true
  }
})
const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' })
</script>

<template>
  <section class="rounded-lg border border-af-bordure bg-af-surface p-6" aria-labelledby="titre-carnet-contes">
    <div class="flex flex-wrap items-baseline justify-between gap-2">
      <h2 id="titre-carnet-contes" class="text-[20px]/[1.3] text-af-encre">Mon carnet de contes</h2>
      <p v-if="donnees" class="text-[13px] text-af-atone tabular-nums">
        {{ donnees.entrees.length }} conte{{ donnees.entrees.length > 1 ? 's' : '' }} écouté{{ donnees.entrees.length > 1 ? 's' : '' }}
        · {{ donnees.contes_disponibles }} à la veillée
      </p>
    </div>

    <p v-if="erreur" class="mt-3 text-[14px] text-af-atone">Le carnet ne s'est pas chargé. Réessayez plus tard.</p>
    <div v-else-if="!donnees" class="mt-4 h-24 animate-pulse rounded bg-af-bordure" />
    <div v-else-if="!donnees.entrees.length" class="mt-4 flex flex-wrap items-center gap-4">
      <p class="flex-1 text-[15px]/[1.5] text-af-corps">
        Écoutez un conte jusqu'au bout et répondez au griot : il s'inscrira ici, avec sa morale et le peuple qui le raconte.
      </p>
      <AfricansBouton vers="/activites/contes" icone="fa-solid fa-book-open">Écouter un conte</AfricansBouton>
    </div>

    <ul v-else class="mt-4 grid gap-4 sm:grid-cols-2">
      <li v-for="e in donnees.entrees" :key="e.conte_id" class="flex gap-4 rounded border border-af-bordure bg-af-fond p-3" :class="e.retire ? 'opacity-70' : ''">
        <img v-if="e.vignette_url" :src="urlConte(e.vignette_url) ?? ''" alt="" class="h-20 w-20 shrink-0 rounded-sm object-cover" loading="lazy">
        <div class="flex min-w-0 flex-col gap-1">
          <p class="text-[12px] font-semibold tracking-[0.06em] text-af-chocolat uppercase">{{ e.peuple ?? 'Conte du terroir' }}</p>
          <p class="text-[16px]/[1.3] text-af-encre">{{ e.titre }}</p>
          <p v-if="e.morale" class="line-clamp-2 text-[13px]/[1.45] text-af-corps italic">« {{ e.morale }} »</p>
          <p class="mt-auto flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px] text-af-atone">
            <span class="text-af-chocolat" :aria-label="`${e.meilleures_etoiles} étoile${e.meilleures_etoiles > 1 ? 's' : ''} sur 3`">
              <font-awesome-icon v-for="k in 3" :key="k" :icon="k <= e.meilleures_etoiles ? 'fa-solid fa-star' : 'fa-regular fa-star'" />
            </span>
            <span>Écouté le {{ date(e.premiere_completion) }}</span>
            <span v-if="e.retire_source" class="text-af-faux">Retiré à la demande de la source</span>
            <span v-else-if="e.retire" class="text-af-faux">Retiré</span>
            <NuxtLink v-else :to="`/activites/contes/${e.slug}`" class="font-semibold text-af-chocolat hover:underline">Réécouter</NuxtLink>
          </p>
        </div>
      </li>
    </ul>
  </section>
</template>
