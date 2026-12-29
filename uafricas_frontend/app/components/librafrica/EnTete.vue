<script setup lang="ts">
/** Le haut d'une activité : son nom, une phrase, son dessin, et comment ça se passe. */
const props = defineProps<{ cle: string, titre: string, texte?: string, etapes?: boolean }>()
const { t } = useI18n()
/** Fond de chaque dessin : l'en-tête le prolonge. */
const FONDS: Record<string, string> = {
  deviner: '#A74916', demandes: '#A74916', partage: '#187A18', adopter: '#187A18', seconde: '#8A3A0F',
  clair: '#FFC24B', langue: '#FFC24B', cousins: '#E6D9BE', perdu: '#E6D9BE', concours: '#E6D9BE', vrai: '#FFF1D6',
}
const clair = computed(() => ['clair', 'langue', 'cousins', 'perdu', 'concours', 'vrai'].includes(props.cle))
</script>

<template>
  <div>
    <header class="overflow-hidden" :class="clair ? 'text-af-chocolat-fonce' : 'text-af-surface'" :style="{ background: FONDS[cle] }">
      <div class="mx-auto grid max-w-[1160px] items-center px-4 pt-6 md:min-h-[240px] md:grid-cols-[minmax(0,1fr)_minmax(0,440px)] md:gap-[30px] md:px-6 md:pt-0">
        <div><h1 class="font-(family-name:--font-af-titre) text-[clamp(34px,4.2vw,54px)] leading-[1.08]">{{ titre }}</h1><p v-if="texte" class="mt-2.5 max-w-[27em] text-[19px] leading-[1.35] md:text-[21px]">{{ texte }}</p></div>
        <img :src="`/librafrica/scenes/activite-${cle}.svg`" alt="" class="block h-[170px] w-full object-cover md:h-[240px]">
      </div>
    </header>
    <div class="mx-auto max-w-[1160px] px-4 pt-[26px] pb-[70px] md:px-6">
      <ol v-if="etapes" class="mb-[30px] grid rounded-lg bg-af-surface py-2 md:grid-cols-3 md:py-0" :aria-label="t('librafrica.activites.comment')">
        <li v-for="n in 3" :key="n" class="flex items-center gap-3 border-af-bordure px-4 py-2 leading-tight font-semibold md:px-5 md:py-4 md:not-first:border-s"><i class="grid size-[34px] shrink-0 place-items-center rounded-full bg-af-chocolat font-(family-name:--font-af-titre) text-[19px] font-normal text-af-surface not-italic">{{ n }}</i>{{ t(`librafrica.activites.pas.${cle}.${n}`) }}</li>
      </ol>
      <slot />
    </div>
  </div>
</template>
