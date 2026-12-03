<script setup lang="ts">
/**
 * Champs d'un Grand Quiz (feature 018), partagés par la création et la fiche.
 * Les questions sont tirées à la publication parmi les épreuves jouables des
 * modules cochés.
 */
import { BORNES_QUIZ, type ModuleDirect, type QuizSaisie } from '~/composables/useAdminDirect'

const saisie = defineModel<QuizSaisie>({ required: true })

defineProps<{ modules: ModuleDirect[] }>()

const basculer = (code: string) => {
  const liste = saisie.value.modules
  saisie.value.modules = liste.includes(code) ? liste.filter(c => c !== code) : [...liste, code]
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <div class="grid gap-4 md:grid-cols-2">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Titre *</span>
        <input v-model="saisie.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full" placeholder="Grand Quiz du dimanche">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Début *</span>
        <input v-model="saisie.debut" type="datetime-local" required class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">Heure locale, dans le futur.</span>
      </label>
    </div>
    <div class="grid gap-4 md:grid-cols-3">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Nombre de questions</span>
        <input v-model.number="saisie.nombre_questions" type="number" :min="BORNES_QUIZ.questions.min" :max="BORNES_QUIZ.questions.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_QUIZ.questions.min }} à {{ BORNES_QUIZ.questions.max }}.</span>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Temps par question (s)</span>
        <input v-model.number="saisie.duree_question_s" type="number" :min="BORNES_QUIZ.dureeQuestion.min" :max="BORNES_QUIZ.dureeQuestion.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_QUIZ.dureeQuestion.min }} à {{ BORNES_QUIZ.dureeQuestion.max }} secondes.</span>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Pause entre questions (s)</span>
        <input v-model.number="saisie.pause_s" type="number" :min="BORNES_QUIZ.pause.min" :max="BORNES_QUIZ.pause.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_QUIZ.pause.min }} à {{ BORNES_QUIZ.pause.max }} secondes.</span>
      </label>
    </div>
    <fieldset class="flex flex-col gap-2">
      <legend class="label-text mb-1 font-medium">Modules du tirage *</legend>
      <div class="flex flex-wrap gap-x-5 gap-y-2">
        <label v-for="m in modules" :key="m.code" class="flex cursor-pointer items-center gap-2 text-sm">
          <input type="checkbox" class="checkbox checkbox-sm" :checked="saisie.modules.includes(m.code)" @change="basculer(m.code)">
          {{ m.libelle }}
          <span v-if="!m.ouvert" class="badge badge-ghost badge-xs">fermé</span>
        </label>
      </div>
      <span v-if="!modules.length" class="text-xs text-base-content/60">Aucun module de jeu disponible.</span>
      <span class="text-xs text-base-content/60">Les questions sont tirées à la publication parmi les épreuves jouables de ces modules.</span>
    </fieldset>
  </div>
</template>
