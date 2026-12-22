<template>
  <!-- Un mot du lexique d'AfroLang, validé, dans chacune des langues où il a
       été proposé (décision de l'étape 1 : nouvelle source du fil). « Et chez
       vous ? » viendra avec l'étape des réponses. -->
  <article class="rounded-lg border border-af-bordure bg-af-surface p-5" :aria-label="t('accueil.cartes.mot.aria', { sens: mot.signification })">
    <header class="flex items-center gap-3">
      <span class="grid size-10 shrink-0 place-items-center rounded-full bg-af-fond text-af-chocolat">
        <font-awesome-icon icon="fa-solid fa-language" class="size-4" aria-hidden="true" />
      </span>
      <div class="min-w-0">
        <p class="text-[15px]/[1.3] font-semibold text-af-encre">{{ t('accueil.cartes.mot.titre') }}</p>
        <p class="text-[12px]/[1.3] text-af-atone">{{ t('accueil.cartes.mot.sur') }}</p>
      </div>
    </header>

    <h3 class="mt-4 text-[22px]/[1.25] text-af-encre">« {{ mot.signification }} »</h3>
    <ul class="mt-3 flex flex-col divide-y divide-af-bordure border-y border-af-bordure">
      <li v-for="m in mot.mots.slice(0, 6)" :key="m.id" class="flex flex-wrap items-baseline gap-x-3 py-2">
        <span class="text-[18px]/[1.3] font-semibold text-af-encre" lang="und">{{ m.mot }}</span>
        <span v-if="m.prononciation" class="text-[14px] text-af-atone">[{{ m.prononciation }}]</span>
        <span class="ms-auto text-[14px] text-af-corps">{{ m.langue }}</span>
      </li>
    </ul>
    <NuxtLink
      :to="{ path: '/afrolang/lexique', query: { q: mot.signification } }"
      class="mt-3 inline-flex items-center gap-2 text-[14px] font-semibold text-af-chocolat hover:underline"
    >
      {{ t('accueil.cartes.mot.voir') }}
      <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-3 rtl:-scale-x-100" aria-hidden="true" />
    </NuxtLink>
    <footer v-if="reactionsFil" class="flex flex-wrap items-center gap-x-6 gap-y-2 border-t border-af-bordure px-4 py-3">
      <FilReactionsCarte />
    </footer>
  </article>
</template>

<script setup lang="ts">
import { CLE_REACTIONS_FIL } from '~/utils/reactionsFil'

defineProps<{
  mot: {
    signification: string
    mots: { id: string, langue: string, code?: string | null, mot: string, prononciation?: string | null }[]
  }
}>()
const { t } = useI18n()
const reactionsFil = inject(CLE_REACTIONS_FIL, null)
</script>
