<script setup lang="ts">
/**
 * Aperçu joueur d'une épreuve « Quatre regards » (feature 026) : les quatre
 * photos, les cases et la réserve TELLE QU'ELLE EST STOCKÉE, donc servie.
 * Il se construit sur l'épreuve enregistrée : la réserve est calculée par le
 * serveur, l'aperçu change à chaque enregistrement du mot.
 */
import type { EpreuveAdminAPI } from '~/composables/useAdminJeu'

defineProps<{ epreuve: EpreuveAdminAPI }>()
</script>

<template>
  <section class="mt-6 rounded-box border border-base-300 bg-base-200/40 p-4">
    <h3 class="mb-3 text-sm font-semibold">Aperçu joueur (version enregistrée)</h3>
    <div class="mx-auto flex max-w-sm flex-col gap-3">
      <div class="grid grid-cols-2 gap-1.5">
        <img
          v-for="(url, i) in epreuve.photos_url ?? []"
          :key="url"
          :src="urlMedia(url) ?? ''"
          :alt="epreuve.photos_alt?.[i] ?? ''"
          class="aspect-square w-full rounded object-cover"
        >
      </div>
      <div class="flex justify-center gap-1.5">
        <span
          v-for="n in (epreuve.mot ?? '').normalize('NFD').toUpperCase().replace(/[^A-Z]/g, '').length"
          :key="n"
          class="h-9 w-7 border-b-2 border-base-content/60"
        />
      </div>
      <div class="grid grid-cols-6 gap-1.5">
        <span
          v-for="(l, i) in epreuve.propositions"
          :key="i"
          class="grid h-9 place-items-center rounded border border-base-300 bg-base-100 font-semibold"
        >{{ l }}</span>
      </div>
      <p class="text-center text-xs text-base-content/60">Mot attendu : <strong>{{ epreuve.mot }}</strong></p>
    </div>
  </section>
</template>
