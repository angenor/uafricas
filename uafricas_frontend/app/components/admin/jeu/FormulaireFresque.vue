<script setup lang="ts">
/**
 * Champs d'une Fresque d'Afrique (feature 019), partagés par la création et la
 * fiche. La silhouette n'est pas saisie : elle est rasterisée dans le
 * navigateur depuis la carte d'Afrique de la plateforme, à chaque changement
 * de dimensions, et montrée avant l'envoi.
 */
import {
  BORNES_FRESQUE,
  dessinerGrille,
  hauteurPourLargeur,
  rasteriserAfrique,
  type FresqueSaisie,
} from '~/composables/useAdminJeuEvenements'

const saisie = defineModel<FresqueSaisie>({ required: true })
defineProps<{ disabled?: boolean }>()

/** Par défaut, la hauteur suit le ratio de la carte. */
const garderRatio = ref(saisie.value.hauteur === hauteurPourLargeur(saisie.value.largeur))

watch(() => saisie.value.largeur, (l) => {
  if (garderRatio.value && Number.isFinite(l)) saisie.value.hauteur = hauteurPourLargeur(l)
})
watch(garderRatio, (v) => {
  if (v) saisie.value.hauteur = hauteurPourLargeur(saisie.value.largeur)
})

const dimensionsValides = computed(() => {
  const { min, max } = BORNES_FRESQUE.cote
  return [saisie.value.largeur, saisie.value.hauteur].every(v => Number.isInteger(v) && v >= min && v <= max)
})

const apercu = ref<HTMLCanvasElement | null>(null)
const casesDedans = computed(() => [...saisie.value.masque].filter(c => c === '1').length)

/** Rasterise puis dessine l'aperçu (cases de la silhouette en couleur). */
const recalculer = async () => {
  if (!import.meta.client) return
  if (!dimensionsValides.value) {
    saisie.value.masque = ''
    return
  }
  const { largeur, hauteur } = saisie.value
  saisie.value.masque = rasteriserAfrique(largeur, hauteur)
  await nextTick()
  if (!apercu.value) return
  const taille = Math.max(1, Math.floor(360 / Math.max(largeur, hauteur)))
  const m = saisie.value.masque
  dessinerGrille(apercu.value, largeur, hauteur, taille, i => (m[i] === '1' ? '#A54A1C' : '#f1ede8'))
}

let attente: ReturnType<typeof setTimeout> | null = null
watch(() => [saisie.value.largeur, saisie.value.hauteur], () => {
  if (attente) clearTimeout(attente)
  attente = setTimeout(recalculer, 150)
})
onMounted(recalculer)
onBeforeUnmount(() => { if (attente) clearTimeout(attente) })
</script>

<template>
  <div class="flex flex-col gap-4">
    <label class="flex flex-col">
      <span class="label-text mb-1 font-medium">Titre *</span>
      <input v-model="saisie.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full" placeholder="Fresque d'Afrique 2027">
    </label>

    <div class="grid gap-4 md:grid-cols-3">
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Ouverture *</span>
        <input v-model="saisie.debut" type="datetime-local" required class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">Heure locale, dans le futur.</span>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Durée (heures)</span>
        <input v-model.number="saisie.duree_heures" type="number" :min="BORNES_FRESQUE.duree.min" :max="BORNES_FRESQUE.duree.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_FRESQUE.duree.min }} à {{ BORNES_FRESQUE.duree.max }} h ({{ BORNES_FRESQUE.duree.defaut }} par défaut).</span>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Délai entre deux pixels (s)</span>
        <input v-model.number="saisie.delai_pose_s" type="number" :min="BORNES_FRESQUE.delai.min" :max="BORNES_FRESQUE.delai.max" class="input input-bordered input-sm w-full">
        <span class="mt-1 text-xs text-base-content/60">De {{ BORNES_FRESQUE.delai.min }} à {{ BORNES_FRESQUE.delai.max }} s ({{ BORNES_FRESQUE.delai.defaut }} par défaut).</span>
      </label>
    </div>

    <div class="grid gap-4 md:grid-cols-[minmax(0,1fr)_auto]">
      <div class="flex flex-col gap-3">
        <div class="grid grid-cols-2 gap-4">
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Largeur (cases)</span>
            <input v-model.number="saisie.largeur" type="number" :min="BORNES_FRESQUE.cote.min" :max="BORNES_FRESQUE.cote.max" class="input input-bordered input-sm w-full">
          </label>
          <label class="flex flex-col">
            <span class="label-text mb-1 font-medium">Hauteur (cases)</span>
            <input v-model.number="saisie.hauteur" type="number" :min="BORNES_FRESQUE.cote.min" :max="BORNES_FRESQUE.cote.max" :disabled="garderRatio" class="input input-bordered input-sm w-full">
          </label>
        </div>
        <label class="flex items-center gap-2 text-sm">
          <input v-model="garderRatio" type="checkbox" class="checkbox checkbox-sm" :disabled="disabled">
          La hauteur suit le ratio de la carte
        </label>
        <p class="text-xs text-base-content/60">
          De {{ BORNES_FRESQUE.cote.min }} à {{ BORNES_FRESQUE.cote.max }} cases par côté. La silhouette est rasterisée depuis
          la carte d'Afrique de la plateforme (petites îles agrandies) : seules les cases colorées acceptent un pixel.
        </p>
        <p v-if="dimensionsValides && saisie.masque" class="text-sm">
          <strong class="tabular-nums">{{ casesDedans.toLocaleString('fr-FR') }}</strong> cases dans la silhouette
          sur {{ (saisie.largeur * saisie.hauteur).toLocaleString('fr-FR') }}.
        </p>
        <p v-else class="text-sm text-error">Dimensions hors bornes : la silhouette ne peut pas être calculée.</p>
      </div>
      <figure class="flex flex-col items-center gap-1">
        <canvas
          ref="apercu"
          class="max-h-[360px] max-w-[360px] rounded border border-base-300 [image-rendering:pixelated]"
          role="img"
          aria-label="Aperçu de la silhouette de la fresque"
        />
        <figcaption class="text-xs text-base-content/60">Aperçu de la silhouette</figcaption>
      </figure>
    </div>
  </div>
</template>
