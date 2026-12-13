<script setup lang="ts">
/**
 * Apparence d'un badge : couleur parmi les jetons du carnet, icône
 * FontAwesome (proposée ou saisie). Rendue par `engagement/BadgeSucces`.
 */
interface FormulaireApparence {
  couleur: string | null
  icone: string
}

const form = defineModel<FormulaireApparence>({ required: true })
defineProps<{ icones: string[] }>()
</script>

<template>
  <fieldset class="space-y-3">
    <legend class="text-sm font-semibold">Apparence</legend>
    <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Couleur">
      <button
        v-for="c in COULEURS_BADGE"
        :key="c.valeur"
        type="button"
        role="radio"
        class="btn btn-xs"
        :class="form.couleur === c.valeur ? 'btn-neutral' : 'btn-outline'"
        :aria-checked="form.couleur === c.valeur"
        @click="form.couleur = c.valeur"
      >{{ c.libelle }}</button>
    </div>
    <div class="flex flex-wrap gap-1" role="radiogroup" aria-label="Icône">
      <button
        v-for="i in icones"
        :key="i"
        type="button"
        role="radio"
        class="btn btn-square btn-sm"
        :class="form.icone === i ? 'btn-neutral' : 'btn-ghost border-base-300'"
        :aria-checked="form.icone === i"
        :aria-label="i"
        @click="form.icone = i"
      ><font-awesome-icon :icon="`fa-solid fa-${i}`" /></button>
    </div>
    <label class="flex flex-col gap-1">
      <span class="text-xs">Autre icône FontAwesome (nom sans « fa- »)</span>
      <input v-model="form.icone" class="input input-sm input-bordered w-56 font-mono">
    </label>
  </fieldset>
</template>
