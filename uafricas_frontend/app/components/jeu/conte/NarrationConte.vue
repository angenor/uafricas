<script setup lang="ts">
/**
 * La narration d'une scène, fragment par fragment (feature 027, research R5).
 *
 * Quand un fragment porte la voix du conteur, elle se lit et le texte sert de
 * sous-titre ; quand il porte aussi la voix en langue d'origine, le membre
 * peut choisir de l'écouter, sa transcription affichée au-dessus du français.
 * Une voix qui ne se charge pas ne bloque rien : le texte reste là.
 *
 * Les fragments peuvent s'allonger en cours de route (ceux qui suivent un
 * pari arrivent après le choix) : la position courante est gardée.
 *
 * Format webtoon (migration 66) : quand les fragments portent des cases,
 * la narration devient une bande verticale. Chaque fragment dévoilé pose sa
 * case puis son texte en cartouche ; ce qui est lu reste au-dessus, et
 * « Suite » déroule la case suivante sous les yeux.
 */
import type { FragmentAPI } from '~/composables/useContes'
import { urlConte } from '~/composables/useContes'

const props = defineProps<{ fragments: FragmentAPI[], sonActif: boolean }>()
const emit = defineEmits<{ fin: [] }>()

const index = ref(0)
const enLangue = ref(false)
const lecture = ref<HTMLAudioElement | null>(null)
const enCours = ref(false)
const voixEnPanne = ref(false)

const courant = computed(() => props.fragments[index.value] ?? null)
const dernier = computed(() => index.value >= props.fragments.length - 1)
const voix = computed(() => {
  const f = courant.value
  if (!f) return null
  return urlConte(enLangue.value && f.audio_langue_url ? f.audio_langue_url : f.audio_url)
})
const langueDispo = computed(() => props.fragments.some(f => f.audio_langue_url))
const webtoon = computed(() => props.fragments.some(f => f.cases?.length))
const devoiles = computed(() => props.fragments.slice(0, index.value + 1))
const bande = ref<HTMLElement | null>(null)

/** Amène la case qui vient d'apparaître dans le champ, sans saut brutal. */
const montrerDernier = async () => {
  await nextTick()
  const cases = bande.value?.querySelectorAll('[data-fragment]')
  const dernierEl = cases?.[cases.length - 1] as HTMLElement | undefined
  if (!dernierEl) return
  const reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  dernierEl.scrollIntoView({ behavior: reduit ? 'auto' : 'smooth', block: 'start' })
}

// Changement de scène : on repart au premier fragment.
watch(() => props.fragments[0]?.texte, () => { index.value = 0 })

const ecouter = async () => {
  if (!lecture.value || !voix.value) return
  voixEnPanne.value = false
  try {
    lecture.value.currentTime = 0
    await lecture.value.play()
  }
  catch {
    // Lecture refusée (aucun geste encore) ou fichier absent : le texte suffit.
    enCours.value = false
  }
}

const arreter = () => {
  lecture.value?.pause()
  enCours.value = false
}

const suite = async () => {
  arreter()
  if (dernier.value) {
    emit('fin')
    return
  }
  index.value += 1
  await nextTick()
  if (webtoon.value) montrerDernier()
  if (props.sonActif && voix.value) ecouter()
}

defineExpose({ suite, termine: dernier })
</script>

<template>
  <div class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
    <!-- Bande verticale : une case, puis son cartouche, fragment après fragment. -->
    <ol v-if="webtoon" ref="bande" class="mx-auto flex w-full max-w-[640px] flex-col gap-4" role="list" aria-live="polite">
      <li v-for="(f, i) in devoiles" :key="`${f.moment}-${f.ordre}`" :data-fragment="i" class="flex scroll-mt-20 flex-col gap-2">
        <img
          v-for="c in f.cases ?? []"
          :key="c.url"
          :src="urlConte(c.url) ?? ''"
          :alt="c.alt"
          :width="c.largeur"
          :height="c.hauteur"
          class="h-auto w-full bg-af-fond"
          :loading="i === 0 ? 'eager' : 'lazy'"
        >
        <div
          class="rounded-sm border-2 px-4 py-3"
          :class="i === index ? 'border-af-encre bg-af-surface' : 'border-af-bordure bg-af-fond'"
        >
          <p v-if="enLangue && f.texte_langue" class="mb-1 text-[14px]/[1.5] text-af-atone italic" lang="und">{{ f.texte_langue }}</p>
          <p class="text-[17px]/[1.55]" :class="i === index ? 'text-af-encre' : 'text-af-corps'">{{ f.texte }}</p>
        </div>
      </li>
    </ol>

    <div v-else-if="courant" class="flex flex-col gap-2" aria-live="polite">
      <p v-if="enLangue && courant.texte_langue" class="text-[14px]/[1.5] text-af-atone italic" lang="und">
        {{ courant.texte_langue }}
      </p>
      <p class="text-[18px]/[1.55] text-af-encre">{{ courant.texte }}</p>
    </div>

    <audio
      v-if="voix"
      ref="lecture"
      :src="voix"
      preload="none"
      @play="enCours = true"
      @pause="enCours = false"
      @ended="enCours = false"
      @error="voixEnPanne = true; enCours = false"
    />

    <div class="flex flex-wrap items-center gap-3">
      <button
        v-if="voix && !voixEnPanne"
        type="button"
        class="inline-flex items-center gap-2 rounded border border-af-encre px-3 py-2 text-[14px] font-semibold text-af-encre transition-colors duration-150 ease-out hover:bg-af-fond"
        @click="enCours ? arreter() : ecouter()"
      >
        <font-awesome-icon :icon="enCours ? 'fa-solid fa-pause' : 'fa-solid fa-volume-high'" />
        {{ enCours ? 'Pause' : 'Écouter le conteur' }}
      </button>
      <p v-else-if="voixEnPanne" class="text-[13px] text-af-atone">La voix ne se charge pas : le texte suffit.</p>
      <label v-if="langueDispo" class="inline-flex items-center gap-2 text-[14px] text-af-corps">
        <input v-model="enLangue" type="checkbox" class="accent-af-chocolat">
        Écouter en langue d'origine
      </label>
      <span class="ms-auto text-[13px] text-af-atone tabular-nums">{{ index + 1 }} / {{ fragments.length }}</span>
      <button
        type="button"
        class="inline-flex items-center gap-2 rounded bg-af-chocolat px-4 py-2 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-encre"
        @click="suite"
      >
        {{ dernier ? 'Et ensuite ?' : 'Suite' }}
        <font-awesome-icon icon="fa-solid fa-arrow-right" />
      </button>
    </div>
  </div>
</template>
