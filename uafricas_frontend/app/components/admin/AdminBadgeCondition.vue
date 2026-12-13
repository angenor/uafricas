<script setup lang="ts">
/**
 * Condition d'un badge : manuel ou automatique, puis les seuls paramètres
 * du type retenu. Partagé par l'assistant de création et le panneau.
 */
import type { AdminCategorie, AdminNiveau, AdminRegle } from '~/composables/useAdminEngagement'

interface FormulaireCondition {
  manuel: boolean
  type_condition: string
  parametre_action: string | null
  parametre_categorie_id: string | null
  parametre_niveau_code: string | null
  seuil: number | null
}

const form = defineModel<FormulaireCondition>({ required: true })

defineProps<{
  champs: readonly string[]
  reglesParCategorie: { libelle: string, liste: AdminRegle[] }[]
  regleChoisie?: AdminRegle
  categories: AdminCategorie[]
  niveaux: AdminNiveau[]
  /** La condition en clair, telle qu'elle s'affichera dans la grille */
  resume: string
  avertissement?: string | null
}>()

const id = useId()
</script>

<template>
  <fieldset class="space-y-3">
    <legend class="text-sm font-semibold">Comment on l'obtient</legend>

    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
      <label class="flex cursor-pointer items-start gap-2 rounded-box border p-2.5" :class="!form.manuel ? 'border-primary bg-primary/5' : 'border-base-300'">
        <input v-model="form.manuel" type="radio" :name="`${id}-mode`" :value="false" class="radio radio-sm radio-primary mt-0.5">
        <span class="text-sm"><span class="font-medium">Automatiquement</span><br><span class="text-xs text-base-content/70">quand le membre remplit une condition</span></span>
      </label>
      <label class="flex cursor-pointer items-start gap-2 rounded-box border p-2.5" :class="form.manuel ? 'border-primary bg-primary/5' : 'border-base-300'">
        <input v-model="form.manuel" type="radio" :name="`${id}-mode`" :value="true" class="radio radio-sm radio-primary mt-0.5">
        <span class="text-sm"><span class="font-medium">À la main</span><br><span class="text-xs text-base-content/70">distinction donnée par l'équipe</span></span>
      </label>
    </div>

    <template v-if="!form.manuel">
      <div class="flex flex-wrap gap-1.5" role="radiogroup" aria-label="Type de condition">
        <button
          v-for="c in CONDITIONS_BADGE"
          :key="c.valeur"
          type="button"
          role="radio"
          class="btn btn-xs"
          :class="form.type_condition === c.valeur ? 'btn-neutral' : 'btn-outline'"
          :aria-checked="form.type_condition === c.valeur"
          @click="form.type_condition = c.valeur"
        >{{ c.libelle }}</button>
      </div>
      <p class="text-xs text-base-content/70">{{ CONDITIONS_BADGE.find(c => c.valeur === form.type_condition)?.aide }}</p>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-[1fr_8rem]">
        <label v-if="champs.includes('action')" class="flex flex-col gap-1">
          <span class="text-xs">Action du barème</span>
          <select v-model="form.parametre_action" class="select select-sm select-bordered">
            <option :value="null" disabled>Choisir</option>
            <optgroup v-for="g in reglesParCategorie" :key="g.libelle" :label="g.libelle">
              <option v-for="r in g.liste" :key="r.id" :value="r.type_action">
                {{ r.libelle }}{{ r.actif ? '' : ' (archivée)' }}
              </option>
            </optgroup>
          </select>
        </label>
        <label v-if="champs.includes('categorie')" class="flex flex-col gap-1">
          <span class="text-xs">Catégorie</span>
          <select v-model="form.parametre_categorie_id" class="select select-sm select-bordered">
            <option :value="null" disabled>Choisir</option>
            <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.libelle }}</option>
          </select>
        </label>
        <label v-if="champs.includes('niveau')" class="flex flex-col gap-1">
          <span class="text-xs">Statut</span>
          <select v-model="form.parametre_niveau_code" class="select select-sm select-bordered">
            <option :value="null" disabled>Choisir</option>
            <option v-for="n in niveaux" :key="n.id" :value="n.code">{{ n.libelle }}</option>
          </select>
        </label>
        <label v-if="champs.includes('seuil')" class="flex flex-col gap-1">
          <span class="text-xs">{{ champs.includes('action') ? 'Nombre de fois' : 'Points' }}</span>
          <input v-model.number="form.seuil" type="number" min="1" class="input input-sm input-bordered tabular-nums">
        </label>
      </div>

      <p v-if="regleChoisie && !regleChoisie.actif" class="text-xs text-warning">
        Cette règle est archivée : plus personne ne peut obtenir le badge tant qu'elle ne sera pas réactivée.
      </p>
    </template>

    <p class="rounded-box bg-base-200 px-3 py-2 text-sm" aria-live="polite">{{ resume }}</p>
    <p v-if="avertissement" class="text-xs text-base-content/60">{{ avertissement }}</p>
  </fieldset>
</template>
