<script setup lang="ts">
/**
 * Champs d'une Journée d'un pays (feature 019), partagés par la création et la
 * fiche. Le concours éclair est facultatif : un concours existant, mis en avant
 * ce jour-là sur la page de la journée.
 */
import type { ConcoursAdminAPI } from '~/composables/useAdminConcours'
import type { PaysDirect } from '~/composables/useAdminDirect'
import { aujourdhuiUtc, type JourneeForm } from '~/composables/useAdminJeuEvenements'

const form = defineModel<JourneeForm>({ required: true })

const props = defineProps<{
  pays: PaysDirect[]
  concours: ConcoursAdminAPI[]
}>()

/** Les concours annulés ne se proposent plus (sauf s'ils sont déjà choisis). */
const concoursProposes = computed(() =>
  props.concours.filter(c => c.phase !== 'annule' || c.id === form.value.concours_id))

const min = aujourdhuiUtc()
</script>

<template>
  <div class="flex flex-col gap-4">
    <div class="grid gap-4 md:grid-cols-2">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Pays *</span>
        <select v-model="form.pays_id" required class="select select-bordered select-sm w-full">
          <option value="" disabled>Choisir un pays</option>
          <option v-for="p in pays" :key="p.id" :value="p.id">{{ p.nom }}</option>
        </select>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Jour *</span>
        <input v-model="form.jour" type="date" :min="min" required class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">Une seule journée publiée par date (jour compté en temps universel).</span>
      </label>
    </div>

    <label class="flex flex-col">
      <span class="label-text mb-1 font-medium">Titre *</span>
      <input v-model="form.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full" placeholder="Journée du Sénégal">
      <span class="mt-1 text-right text-xs text-base-content/50">{{ form.titre.length }} / 120</span>
    </label>

    <label class="flex flex-col">
      <span class="label-text mb-1 font-medium">Accroche *</span>
      <textarea v-model="form.accroche" rows="2" maxlength="300" required class="textarea textarea-bordered w-full" placeholder="De Gorée au lac Rose, une journée pour découvrir le pays." />
      <span class="mt-1 text-right text-xs text-base-content/50">{{ form.accroche.length }} / 300</span>
    </label>

    <div class="grid gap-4 md:grid-cols-2">
      <fieldset class="flex flex-col gap-2">
        <legend class="label-text mb-1 font-medium">Multiplicateur du score de jeu</legend>
        <div class="flex gap-4">
          <label v-for="m in [2, 3] as const" :key="m" class="flex cursor-pointer items-center gap-2 text-sm">
            <input v-model="form.multiplicateur" type="radio" class="radio radio-sm" :value="m">
            × {{ m }}
          </label>
        </div>
        <span class="text-xs text-base-content/60">Chaque bonne réponse à une épreuve sur ce pays rapporte ce multiple du score, de minuit à minuit (UTC).</span>
      </fieldset>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Concours éclair (facultatif)</span>
        <select v-model="form.concours_id" class="select select-bordered select-sm w-full">
          <option :value="null">Aucun</option>
          <option v-for="c in concoursProposes" :key="c.id" :value="c.id">{{ c.titre }}</option>
        </select>
      </label>
    </div>
  </div>
</template>
