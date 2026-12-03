<template>
  <!--
    Le podium d'un classement : les trois premiers sur des marches, le premier
    au centre et plus haut, médailles or, argent, bronze. Sert les membres
    (avatar) comme les pays (drapeau).
  -->
  <ol class="grid grid-cols-3 items-end gap-2 sm:gap-4" aria-label="Podium">
    <li
      v-for="place in ordre"
      :key="place.rang"
      class="flex min-w-0 flex-col items-center gap-2 text-center"
      :class="place.rang === 1 ? 'order-2' : place.rang === 2 ? 'order-1' : 'order-3'"
    >
      <span class="relative">
        <img
          v-if="place.image"
          :src="place.image"
          :alt="place.alternative ?? ''"
          class="rounded-full object-cover ring-4"
          :class="[place.rang === 1 ? 'size-20 sm:size-24' : 'size-16 sm:size-20', MEDAILLES[place.rang]!.anneau, place.drapeau ? 'bg-af-surface object-contain p-2' : '']"
          @error="masquer"
        >
        <span
          v-else
          class="grid place-items-center rounded-full bg-af-surface font-extrabold text-af-chocolat ring-4"
          :class="[place.rang === 1 ? 'size-20 text-[26px] sm:size-24' : 'size-16 text-[20px] sm:size-20', MEDAILLES[place.rang]!.anneau]"
          aria-hidden="true"
        >{{ initiales(place.nom) }}</span>
        <span
          class="absolute -bottom-2 left-1/2 grid size-8 -translate-x-1/2 place-items-center rounded-full text-[14px] font-extrabold shadow-md ring-2 ring-af-surface"
          :class="MEDAILLES[place.rang]!.pastille"
          aria-hidden="true"
        >{{ place.rang }}</span>
      </span>
      <span class="mt-1 w-full truncate text-[13.5px] font-extrabold text-af-encre sm:text-[15px]" :class="place.moi ? 'text-af-chocolat' : ''">
        {{ place.nom }}<template v-if="place.moi"> ({{ libelleMoi }})</template>
      </span>
      <span class="text-[12px] font-bold tabular-nums text-af-atone">{{ place.detail ?? `${place.score} pts` }}</span>
      <span
        class="flex w-full items-start justify-center rounded-t-lg pt-2 text-[22px] font-extrabold text-white/90 shadow-[inset_0_4px_0_rgb(255_255_255/0.25)]"
        :class="[MEDAILLES[place.rang]!.marche, place.rang === 1 ? 'h-24' : place.rang === 2 ? 'h-16' : 'h-12']"
        aria-hidden="true"
      >
        <font-awesome-icon v-if="place.rang === 1" icon="fa-solid fa-crown" />
      </span>
      <span class="sr-only">{{ place.rang }}{{ place.rang === 1 ? 'er' : 'e' }} : {{ place.nom }}, {{ place.detail ?? `${place.score} points` }}</span>
    </li>
  </ol>
</template>

<script setup lang="ts">
export interface PlacePodium {
  rang: number
  nom: string
  score: number
  /** Photo d'un membre ou drapeau d'un pays. */
  image?: string | null
  alternative?: string
  /** L'image est un drapeau : affichée entière. */
  drapeau?: boolean
  moi?: boolean
  /** Remplace « N pts » sous le nom (« 9/10 · 1 min 12 »). */
  detail?: string
}

const props = withDefaults(defineProps<{
  places: PlacePodium[]
  /** Mention de la place du joueur : « vous », ou « votre pays » pour un podium de pays. */
  libelleMoi?: string
}>(), { libelleMoi: 'vous' })

const ordre = computed(() => props.places.filter(p => p.rang >= 1 && p.rang <= 3).slice(0, 3))

const MEDAILLES: Record<number, { anneau: string, pastille: string, marche: string }> = {
  1: { anneau: 'ring-af-or', pastille: 'bg-af-or text-[#3a2200]', marche: 'bg-af-or' },
  2: { anneau: 'ring-[#c9ced6]', pastille: 'bg-[#c9ced6] text-af-encre', marche: 'bg-[#c9ced6]' },
  3: { anneau: 'ring-[#d08a54]', pastille: 'bg-[#d08a54] text-white', marche: 'bg-[#d08a54]' },
}

const initiales = (nom: string) => nom.split(/\s+/).filter(Boolean).slice(0, 2).map(m => m[0]?.toUpperCase()).join('')
const masquer = (e: Event) => { (e.target as HTMLImageElement).style.visibility = 'hidden' }
</script>
