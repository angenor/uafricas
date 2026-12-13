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
  if (props.sonActif && voix.value) ecouter()
}

defineExpose({ suite, termine: dernier })
</script>

<template>
  <div class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4">
    <div v-if="courant" class="flex flex-col gap-2" aria-live="polite">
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
      <span class="ml-auto text-[13px] text-af-atone tabular-nums">{{ index + 1 }} / {{ fragments.length }}</span>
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
