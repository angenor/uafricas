<template>
  <!-- Une réplique de la Bataille des alliances (feature 017, US7). -->
  <article
    class="flex flex-col gap-2 rounded-[10px] border p-3"
    :class="[
      replique.camp === 'a' ? 'border-l-4 border-l-af-chocolat' : 'border-l-4 border-l-af-vert',
      choisie ? 'border-af-orange bg-af-orange/[0.06]' : 'border-af-bordure bg-af-surface',
    ]"
  >
    <header class="flex items-center gap-2 text-[12px]/[1.4]">
      <span class="font-bold" :class="replique.camp === 'a' ? 'text-af-chocolat' : 'text-af-vert'">{{ peuple }}</span>
      <span class="text-af-atone">· {{ replique.auteur }}</span>
      <span v-if="replique.gagnante" class="ml-auto flex items-center gap-1 rounded-full bg-af-orange/15 px-2 py-0.5 font-semibold text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-crown" /> Gagnante
      </span>
    </header>
    <p class="text-[15px]/[1.5] text-af-encre">« {{ replique.texte }} »</p>
    <audio v-if="replique.audio_url" :src="urlMedia(replique.audio_url) ?? ''" controls preload="none" class="h-9 w-full" />
    <footer class="flex flex-wrap items-center gap-3 text-[12px]/[1.4]">
      <span v-if="replique.voix !== undefined" class="font-semibold tabular-nums text-af-chocolat">
        {{ replique.voix }} voix
      </span>
      <button
        v-if="votable"
        type="button"
        class="rounded-full bg-gradient-to-r from-af-orange to-af-chocolat px-3 py-1 font-semibold text-white disabled:opacity-60"
        :disabled="envoi"
        @click="$emit('voter', replique.id)"
      >
        Meilleure réplique
      </button>
      <span v-else-if="choisie" class="font-semibold text-af-chocolat">Votre vote</span>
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
