<template>
  <!-- Une réplique de la Bataille des alliances (feature 017, US7). -->
  <article
    class="flex flex-col gap-2 rounded-[16px] border-2 p-3.5"
    :class="[
      replique.camp === 'a' ? 'border-af-chocolat/40 bg-af-chocolat/[0.06]' : 'border-af-vert/40 bg-af-vert/[0.06]',
      choisie ? 'ring-4 ring-af-or/60' : '',
    ]"
  >
    <header class="flex items-center gap-2 text-[12px]/[1.4]">
      <span class="font-bold" :class="replique.camp === 'a' ? 'text-af-chocolat' : 'text-af-vert'">{{ peuple }}</span>
      <span class="text-af-atone">· {{ replique.auteur }}</span>
      <span v-if="replique.gagnante" class="ml-auto flex items-center gap-1 rounded-full bg-af-orange/15 px-2 py-0.5 font-semibold text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-crown" /> Gagnante
      </span>
    </header>
    <p class="text-[16px]/[1.45] font-semibold text-af-encre">« {{ replique.texte }} »</p>
    <audio v-if="replique.audio_url" :src="urlMedia(replique.audio_url) ?? ''" controls preload="none" class="h-9 w-full" />
    <footer class="flex flex-wrap items-center gap-3 text-[12px]/[1.4]">
      <span v-if="replique.voix !== undefined" class="font-semibold tabular-nums text-af-chocolat">
        {{ replique.voix }} voix
      </span>
      <button
        v-if="votable"
        type="button"
        class="inline-flex items-center gap-1.5 rounded-full bg-white px-3 py-1.5 text-[12.5px] font-extrabold text-af-chocolat shadow-[0_3px_0_rgb(0_0_0/0.15)] transition active:translate-y-0.5 disabled:opacity-60"
        :disabled="envoi"
        @click="$emit('voter', replique.id)"
      >
        <font-awesome-icon icon="fa-solid fa-heart" /> La meilleure
      </button>
      <span v-else-if="choisie" class="inline-flex items-center gap-1 font-extrabold text-af-chocolat"><font-awesome-icon icon="fa-solid fa-heart" /> Votre vote</span>
      <button v-if="signalable" type="button" class="ml-auto text-af-atone hover:text-af-live" @click="$emit('signaler', replique.id)">
        Signaler
      </button>
    </footer>
  </article>
</template>

<script setup lang="ts">
import type { RepliquePubliqueAPI } from '~/composables/useAlliances'
import { urlMedia } from '~/utils/media'

defineProps<{
  replique: RepliquePubliqueAPI
  peuple: string
  votable: boolean
  choisie: boolean
  signalable: boolean
  envoi?: boolean
}>()
defineEmits<{ voter: [id: string], signaler: [id: string] }>()
</script>
