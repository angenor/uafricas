<script setup lang="ts">
/**
 * Champs d'un Match en direct (feature 018), partagés par la création et la
 * fiche. Le format `createurs` ajoute deux membres qui portent chacun un pays.
 */
import { BORNES_MATCH, LIBELLES_FORMAT_MATCH, type FormatMatch, type MatchSaisie, type PaysDirect } from '~/composables/useAdminDirect'

const saisie = defineModel<MatchSaisie>({ required: true })

defineProps<{
  pays: PaysDirect[]
  nomCreateurA?: string | null
  nomCreateurB?: string | null
  disabled?: boolean
}>()

const formats = Object.keys(LIBELLES_FORMAT_MATCH) as FormatMatch[]
</script>

<template>
  <div class="flex flex-col gap-4">
    <div class="grid gap-4 md:grid-cols-2">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Titre *</span>
        <input v-model="saisie.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full" placeholder="Sénégal contre Côte d'Ivoire">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Thème *</span>
        <input v-model="saisie.theme" type="text" maxlength="160" required class="input input-bordered input-sm w-full" placeholder="Cuisine, musique, histoire…">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Pays A *</span>
        <select v-model="saisie.pays_a_id" required class="select select-bordered select-sm w-full">
          <option value="" disabled>Choisir un pays</option>
          <option v-for="p in pays" :key="p.id" :value="p.id" :disabled="p.id === saisie.pays_b_id">{{ p.nom }}</option>
        </select>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Pays B *</span>
        <select v-model="saisie.pays_b_id" required class="select select-bordered select-sm w-full">
          <option value="" disabled>Choisir un pays</option>
          <option v-for="p in pays" :key="p.id" :value="p.id" :disabled="p.id === saisie.pays_a_id">{{ p.nom }}</option>
        </select>
      </label>
    </div>

    <fieldset class="flex flex-col gap-2">
      <legend class="label-text mb-1 font-medium">Format</legend>
      <div class="flex flex-wrap gap-4">
        <label v-for="f in formats" :key="f" class="flex cursor-pointer items-center gap-2 text-sm">
          <input v-model="saisie.format" type="radio" class="radio radio-sm" :value="f">
          {{ LIBELLES_FORMAT_MATCH[f] }}
        </label>
      </div>
      <span class="text-xs text-base-content/60">
        {{ saisie.format === 'createurs'
          ? 'Deux créateurs animent le direct en vidéo, chacun pour son pays.'
          : 'Les membres soutiennent un pays ; aucun créateur à l\'antenne.' }}
      </span>
    </fieldset>

    <div v-if="saisie.format === 'createurs'" class="grid gap-4 md:grid-cols-2">
      <div class="flex flex-col">
        <span class="label-text mb-1 font-medium">Créateur du pays A *</span>
        <AdminJeuSelecteurMembre v-model="saisie.createur_a_id" :nom-initial="nomCreateurA" :disabled="disabled" />
      </div>
      <div class="flex flex-col">
        <span class="label-text mb-1 font-medium">Créateur du pays B *</span>
        <AdminJeuSelecteurMembre v-model="saisie.createur_b_id" :nom-initial="nomCreateurB" :disabled="disabled" />
      </div>
    </div>

    <div class="grid gap-4 md:grid-cols-3">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Début *</span>
        <input v-model="saisie.debut" type="datetime-local" required class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">Heure locale, dans le futur.</span>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Durée (minutes)</span>
        <input v-model.number="saisie.duree_minutes" type="number" :min="BORNES_MATCH.duree.min" :max="BORNES_MATCH.duree.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_MATCH.duree.min }} à {{ BORNES_MATCH.duree.max }} minutes.</span>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Sprint final (secondes)</span>
        <input v-model.number="saisie.sprint_secondes" type="number" :min="BORNES_MATCH.sprint.min" :max="BORNES_MATCH.sprint.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_MATCH.sprint.min }} à {{ BORNES_MATCH.sprint.max }} secondes.</span>
      </label>
    </div>
  </div>
</template>
