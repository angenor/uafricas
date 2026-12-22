<template>
  <!-- « Bienvenue chez vous » (inventaire § 10.5), dessinée comme la carte
       « monde » de la maquette du fil v2 : logo AfricanS, six familles en
       tuiles teintées (mêmes teintes et dessins que la page « Agir »). -->
  <article class="rounded-lg border border-af-bordure bg-af-surface px-4 py-[18px] sm:px-[22px] sm:pb-5 sm:pt-[22px]" :aria-labelledby="idTitre">
    <header class="mb-5 grid grid-cols-[1fr_auto] items-center gap-x-6 gap-y-1.5 border-b border-af-bordure pb-[18px]">
      <p class="flex items-center gap-2.5 text-[12px] font-bold uppercase tracking-[.12em] text-af-chocolat before:h-0.5 before:w-[22px] before:bg-af-chocolat">
        {{ t('accueil.cartes.bienvenue.titre') }}
      </p>
      <img src="/logos/logo-africans.png" alt="AfricanS" class="h-9 w-auto justify-self-end sm:h-11" width="110" height="44" loading="lazy">
      <h3 :id="idTitre" class="col-span-2 text-[22px]/[1.25] text-af-encre">{{ t('accueil.cartes.bienvenue.sur') }}</h3>
      <p class="col-span-2 mt-1.5 border-s-[3px] border-af-chocolat ps-3 font-af-titre text-[15px]/[1.45] text-af-corps">{{ t('accueil.cartes.bienvenue.texte') }}</p>
    </header>
    <ul class="mb-[18px] grid grid-cols-3 gap-2 md:grid-cols-6">
      <li v-for="m in MODULES_AFRICANS" :key="m.id">
        <NuxtLink
          :to="m.to"
          class="flex h-full flex-col items-center gap-2 rounded-lg px-1.5 pb-3 pt-3.5 text-af-encre transition-colors duration-150 ease-out hover:[background:color-mix(in_srgb,var(--clair)_70%,var(--fonce))]"
          :style="{ background: allureFamille(m.id).clair, '--clair': allureFamille(m.id).clair, '--fonce': allureFamille(m.id).fonce }"
        >
          <span class="grid size-[42px] place-items-center rounded-full bg-af-surface"><FilIcone :nom="allureFamille(m.id).icone" class="size-[26px]" /></span>
          <b class="text-balance text-center text-[12px]/[1.2] font-semibold">{{ t(`${m.cle}.label`) }}</b>
        </NuxtLink>
      </li>
    </ul>
    <NuxtLink
      to="/agir"
      class="inline-flex w-full items-center justify-center gap-2 rounded bg-af-chocolat px-4 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-chocolat-fonce sm:w-auto"
    >
      {{ t('accueil.cartes.bienvenue.action') }}
      <span aria-hidden="true" class="rtl:-scale-x-100">→</span>
    </NuxtLink>
  </article>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import { allureFamille } from '~/utils/famillesAfricans'

const { t } = useI18n()
const idTitre = useId()
</script>
