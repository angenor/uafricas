<script setup lang="ts">
/**
 * Le pari sur la suite (FR-013 à FR-016). Le griot pose la question, le
 * membre choisit (1–4 ou A–D au clavier, puis Entrée), et le conte révèle ce
 * qui se passe vraiment. Le choix ne change JAMAIS le récit, et un pari raté
 * n'enlève rien : le ton le dit.
 */
import type { PariServiAPI, RevelationPariAPI } from '~/composables/useContes'

const props = defineProps<{
  pari: PariServiAPI
  revelation: RevelationPariAPI | null
  envoi: boolean
}>()
const emit = defineEmits<{ parier: [choix: number] }>()

const selection = ref<number | null>(null)
const LETTRES = ['A', 'B', 'C', 'D']

const valider = () => {
  if (selection.value != null && !props.revelation && !props.envoi) emit('parier', selection.value)
}

const surTouche = (e: KeyboardEvent) => {
  if (props.revelation || e.metaKey || e.ctrlKey || e.altKey) return
  const cible = e.target
  if (cible instanceof Element && cible.closest('input, textarea, [role="dialog"]')) return
  const t = e.key.toLowerCase()
  const i = '1234'.includes(t) ? '1234'.indexOf(t) : 'abcd'.indexOf(t)
  if (i >= 0 && i < props.pari.suites.length) {
    e.preventDefault()
    selection.value = i + 1
  }
  if (e.key === 'Enter' && selection.value != null) {
    e.preventDefault()
    valider()
  }
}
onMounted(() => window.addEventListener('keydown', surTouche))
onBeforeUnmount(() => window.removeEventListener('keydown', surTouche))

const classe = (n: number) => {
  const r = props.revelation
  if (r) {
    if (n === r.vraie) return 'border-af-vert bg-af-vert/10 text-af-encre'
    if (n === r.mon_choix) return 'border-af-bordure text-af-atone line-through'
    return 'border-af-bordure text-af-atone'
  }
  return selection.value === n
    ? 'border-af-chocolat bg-af-chocolat/10 text-af-encre'
    : 'border-af-bordure text-af-corps hover:border-af-encre'
}
</script>

<template>
  <section class="flex flex-col gap-4 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="pari-question">
    <div class="flex items-start gap-3">
      <JeuLudiqueGriot :humeur="revelation ? (revelation.juste ? 'bravo' : 'accueil') : 'accueil'" :taille="56" />
      <div class="flex flex-col gap-1">
        <p class="text-[12px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">À votre avis…</p>
        <h3 id="pari-question" class="text-[20px]/[1.3] text-af-encre">{{ pari.question }}</h3>
      </div>
    </div>

    <ul class="grid gap-2 sm:grid-cols-2">
      <li v-for="(suite, i) in pari.suites" :key="i">
        <button
          type="button"
          class="flex h-full w-full items-start gap-3 rounded border px-3 py-3 text-left text-[15px]/[1.4] transition-colors duration-150 ease-out disabled:cursor-default"
          :class="classe(i + 1)"
          :disabled="revelation != null || envoi"
          :aria-pressed="selection === i + 1"
          @click="selection = i + 1"
        >
          <span class="grid size-6 shrink-0 place-items-center rounded-full border border-current text-[12px] font-semibold">{{ LETTRES[i] }}</span>
          <span>{{ suite }}</span>
          <font-awesome-icon v-if="revelation && i + 1 === revelation.vraie" icon="fa-solid fa-check" class="ml-auto mt-0.5 text-af-vert" />
        </button>
      </li>
    </ul>

    <p v-if="revelation" class="text-[15px]/[1.5] text-af-encre" aria-live="polite">
      <template v-if="revelation.juste"><font-awesome-icon icon="fa-solid fa-check" class="mr-1 text-af-vert" />Vous l'aviez deviné.</template>
      <template v-else>Le conte en a décidé autrement : c'est ainsi qu'on le raconte.</template>
    </p>
    <div v-else class="flex justify-end">
      <button
        type="button"
        class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-encre disabled:opacity-50"
        :disabled="selection == null || envoi"
        @click="valider"
      >
        Parier sur cette suite
      </button>
    </div>
  </section>
</template>
