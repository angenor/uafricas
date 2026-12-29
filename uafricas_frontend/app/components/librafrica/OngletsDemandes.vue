<script setup lang="ts">
/** « Que cherchez-vous ? » : un texte précis, ou la réponse à une question. */
defineProps<{ actif: 'cherche' | 'demandes' }>()
const { t } = useI18n()
const ONGLETS = [['cherche', 'livre', 'librafrica.cherche.un_travail', 'librafrica.cherche.un_travail_texte'], ['demandes', 'deviner', 'librafrica.questions.reponse', 'librafrica.questions.reponse_texte']] as const
</script>

<template>
  <nav class="mt-[26px] mb-5 grid gap-3 md:grid-cols-2 md:gap-4" :aria-label="t('librafrica.questions.titre')">
    <NuxtLink v-for="[k, icone, titre, texte] in ONGLETS" :key="k" replace :to="{ path: '/bibliotheque/numerique', query: { vue: k } }" :aria-current="actif === k ? 'page' : undefined" class="flex items-center gap-3.5 rounded-lg border-2 px-4 py-3.5 md:gap-5 md:px-6 md:py-5" :class="actif === k ? 'border-af-or bg-af-or text-af-chocolat-fonce' : 'border-af-sable/45 text-af-surface hover:bg-af-chocolat-fonce'">
      <i class="grid size-[50px] shrink-0 place-items-center rounded-full md:size-[66px]" :class="actif === k ? 'bg-af-sable text-af-chocolat' : 'bg-af-chocolat-fonce text-af-sable'"><LibrafricaIcone :nom="icone" class="size-[30px] md:size-[34px]" /></i>
      <span><b class="block font-(family-name:--font-af-titre) text-[21px] leading-tight font-normal md:text-[26px]">{{ t(titre) }}</b><span class="mt-1 block text-[16px] leading-snug md:text-[17px]">{{ t(texte) }}</span></span>
    </NuxtLink>
  </nav>
</template>
