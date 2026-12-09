<script setup lang="ts">
/**
 * En-tête des pages dédiées de la Télé.
 *
 * Plus sobre que la vedette plein écran de la vitrine : on vient ici pour
 * choisir, pas pour regarder. Le titre, la barre de navigation entre familles
 * et les choix de la page tiennent donc dans le premier écran, sans vidéo.
 */
import type { FamilleTele } from '~/utils/media'

defineProps<{
  famille: FamilleTele
  titre: string
  description: string
  /** Pastille, ou point rouge pour le direct. */
  icone?: string
  /** Nombre de chaînes remontées par la sélection courante. */
  nombre?: number | null
}>()

const { t } = useI18n()
</script>

<template>
  <header class="relative overflow-hidden border-b border-white/10 bg-black">
    <!-- Halo chocolat de la charte : fait le lien avec la barre de navigation,
         teintée de la même couleur, sans recourir à une image. -->
    <div
      class="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_70%_90%_at_15%_0%,rgb(165_74_28/0.55),transparent_70%)]"
      aria-hidden="true"
    />
    <div
      class="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_50%_70%_at_95%_100%,rgb(34_139_34/0.18),transparent_70%)]"
      aria-hidden="true"
    />

    <div class="relative px-[4%] pt-8 pb-8 sm:pt-12">
      <div class="flex flex-wrap items-end justify-between gap-4">
        <div class="max-w-2xl">
          <h1 class="flex items-center gap-3 text-2xl sm:text-3xl font-bold tracking-tight text-white">
            <span v-if="famille === 'direct'" class="relative flex h-3 w-3">
              <span class="absolute inline-flex h-full w-full animate-ping rounded-full bg-af-live opacity-60" />
              <span class="relative inline-flex h-3 w-3 rounded-full bg-af-live" />
            </span>
            <font-awesome-icon v-else-if="icone" :icon="icone" class="text-af-orange text-xl sm:text-2xl" />
            {{ titre }}
          </h1>
          <p class="mt-2 text-[14px]/[1.6] text-white/75">{{ description }}</p>
        </div>
        <p v-if="nombre !== null && nombre !== undefined" class="text-[13px]/[1.4] text-white/70">
          <i18n-t keypath="media.entete_famille_tele.nombre_chaines" :plural="nombre" scope="global">
            <template #n><span class="text-lg font-bold text-white">{{ nombre }}</span></template>
          </i18n-t>

        </p>
      </div>

      <div class="mt-6">
        <MediaBarreFiltresTele :actif="famille" en-tete />
      </div>

      <!-- Choix propres à la page (lignes, genres, territoires). -->
      <div v-if="$slots.default" class="mt-6">
        <slot />
      </div>
    </div>
  </header>
</template>
