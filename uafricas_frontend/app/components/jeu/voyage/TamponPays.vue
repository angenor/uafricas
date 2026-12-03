<template>
  <!--
    Le tampon d'un pays dans le passeport du Tour d'Afrique (feature 025) :
    cercle en pointillés, nom du pays, date de la première réussite, étoiles.
    Penché comme un vrai coup de tampon. « petit » sur la carte, « grand »
    dans le bilan d'étape et le passeport.
  -->
  <span
    class="inline-grid shrink-0 rotate-[-10deg] place-items-center rounded-full border-dashed text-center font-extrabold uppercase select-none"
    :class="[
      grand ? 'size-32 border-4 p-3 text-[13px]/[1.1]' : 'size-14 border-2 p-1 text-[8px]/[1.05]',
      couleur,
    ]"
    role="img"
    :aria-label="libelle"
  >
    <span class="flex flex-col items-center gap-0.5">
      <span class="max-w-full truncate">{{ nom }}</span>
      <span v-if="date" class="font-bold tracking-wide opacity-80" :class="grand ? 'text-[11px]' : 'text-[7px]'">{{ dateCourte }}</span>
      <span v-if="etoiles > 0" class="tracking-tight" :class="grand ? 'text-[15px]' : 'text-[8px]'" aria-hidden="true">
        <template v-for="k in 3" :key="k">{{ k <= etoiles ? '★' : '☆' }}</template>
      </span>
    </span>
  </span>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  nom: string
  /** Date ISO du tampon (première réussite). */
  date?: string | null
  etoiles?: number
  grand?: boolean
  /** Sur fond sombre (carte du voyage) ou clair (passeport). */
  surSombre?: boolean
}>(), { date: null, etoiles: 0, grand: false, surSombre: false })

const couleur = computed(() => props.surSombre ? 'border-af-or text-af-or' : 'border-af-chocolat text-af-chocolat')

const dateCourte = computed(() =>
  props.date ? new Date(props.date).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: props.grand ? 'numeric' : undefined }) : '',
)

const libelle = computed(() => {
  const morceaux = [`Tampon : ${props.nom}`]
  if (props.date) morceaux.push(`le ${new Date(props.date).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' })}`)
  if (props.etoiles) morceaux.push(`${props.etoiles} étoile${props.etoiles > 1 ? 's' : ''}`)
  return morceaux.join(', ')
})
</script>
