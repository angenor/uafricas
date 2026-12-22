<template>
  <!-- « Mes envies » (note du fil v2, partie 4) : sept façons de trier le fil.
       Colonne de gauche sur ordinateur ; pastilles au nom seul au-dessus du fil
       sur téléphone. Le nombre de cartes ne s'affiche que pour l'envie choisie. -->
  <section v-if="variante === 'colonne'" :aria-label="t('accueil.envies.aria')">
    <!-- Un symbole de filtre à la place du titre et de la consigne (demande du 22/12) ;
         les mots restent pour les lecteurs d'écran et au survol. -->
    <p role="heading" aria-level="2" class="mb-2 ms-3 flex items-center gap-2" :title="t('accueil.envies.consigne')">
      <!-- Le curseur de réglage se lit mieux que l'entonnoir seul : on règle SON fil. -->
      <span class="grid size-8 place-items-center rounded-full bg-af-sable text-af-chocolat">
        <AfricansIconeMenu nom="adjustments-horizontal" class="size-[18px]" />
      </span>
      <span class="text-[12px] font-bold tracking-[.08em] text-af-chocolat uppercase">{{ t('accueil.envies.filtrer') }}</span>
      <span class="sr-only">: {{ t('accueil.envies.consigne') }}</span>
    </p>
    <ul class="flex flex-col gap-0.5">
      <li v-for="e in ENVIES_FIL" :key="e.id">
        <button
          type="button"
          class="group flex w-full items-center gap-3 rounded border border-transparent px-2 py-1.5 text-start transition-colors duration-200 ease-out hover:bg-af-surface focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          :class="e.id === modelValue && 'border-s-[3px] border-af-chocolat border-s-af-chocolat bg-af-surface'"
          :aria-pressed="e.id === modelValue"
          @click="choisir(e.id)"
        >
          <span class="grid size-11 shrink-0 place-items-center rounded-full" :style="{ background: DESSINS[e.id].teinte }" aria-hidden="true">
            <FilIcone :nom="DESSINS[e.id].icone" class="size-7" />
          </span>
          <span class="grid min-w-0 flex-1 leading-tight">
            <span class="flex items-center gap-2">
              <b class="font-semibold text-af-encre group-hover:text-af-chocolat" :class="e.id === modelValue && 'text-af-chocolat'">{{ t(e.cle) }}</b>
              <span
                v-if="e.id === modelValue && total !== null"
                class="ms-auto rounded-full bg-af-chocolat px-2 text-[12px]/[1.5] font-bold tabular-nums text-af-surface"
                :aria-label="t('accueil.envies.nb_cartes', { n: total }, total)"
              >{{ total }}</span>
              <span v-if="e.id === modelValue" class="text-af-chocolat rtl:-scale-x-100" aria-hidden="true">→</span>
            </span>
            <small class="truncate text-[12px] text-af-atone">{{ t(e.aide) }}</small>
          </span>
        </button>
      </li>
    </ul>
  </section>

  <div
    v-else
    class="-mx-2.5 flex gap-2 overflow-x-auto px-2.5 pb-1 [scrollbar-width:none]"
    role="group"
    :aria-label="t('accueil.envies.aria_pastilles')"
  >
    <button
      v-for="e in ENVIES_FIL"
      :key="e.id"
      type="button"
      class="shrink-0 rounded border px-4 py-2.5 text-[16px]/[1.2] font-semibold transition-colors duration-200 ease-out focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
      :class="e.id === modelValue
        ? 'border-af-chocolat bg-af-chocolat text-af-surface'
        : 'border-af-bordure bg-af-surface text-af-encre hover:border-af-chocolat hover:text-af-chocolat'"
      :aria-pressed="e.id === modelValue"
      @click="choisir(e.id)"
    >
      {{ t(e.cle) }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { ENVIES_FIL, type EnvieFil } from '~/utils/filEnvies'

/** Un dessin du fil sur une pastille teintée par envie, à la place des photos. */
const DESSINS: Record<EnvieFil, { icone: string, teinte: string }> = {
  tout: { icone: 'cercle', teinte: '#F3E1D3' },
  voir: { icone: 'decouvrir', teinte: '#F8EBCB' },
  savoir: { icone: 'livre', teinte: '#DFE0EE' },
  ecouter: { icone: 'ecouter', teinte: '#FBE3D5' },
  relier: { icone: 'salut', teinte: '#DDEBDA' },
  agir: { icone: 'atelier', teinte: '#EAD3BF' },
  jouer: { icone: 'jouer', teinte: '#F8EBCB' },
}

const props = withDefaults(defineProps<{
  modelValue: EnvieFil
  /** Nombre de cartes de l'envie choisie ; `null` tant qu'il n'est pas connu. */
  total?: number | null
  variante?: 'colonne' | 'pastilles'
}>(), { total: null, variante: 'colonne' })

const emit = defineEmits<{ 'update:modelValue': [EnvieFil] }>()
const { t } = useI18n()

function choisir(id: EnvieFil) {
  if (id !== props.modelValue) emit('update:modelValue', id)
}
</script>
