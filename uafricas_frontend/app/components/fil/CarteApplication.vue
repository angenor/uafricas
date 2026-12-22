<template>
  <!-- Présentation d'une application AfricanS dans le fil (partie 6) : nom et
       phrase tirés du menu (décision 14), jamais réécrits ici. -->
  <article v-if="app" class="rounded-lg border border-af-bordure bg-af-surface p-5" :aria-label="t('accueil.cartes.application.aria', { nom: t(`${app.cle}.label`) })">
    <p class="text-[13px]/[1.3] text-af-atone">
      {{ t('accueil.cartes.application.sur', { famille: t(`${famille!.cle}.label`) }) }}
    </p>
    <div class="mt-3 flex items-start gap-4">
      <span class="grid size-12 shrink-0 place-items-center rounded bg-af-fond text-af-chocolat">
        <font-awesome-icon :icon="app.icon" class="size-5" aria-hidden="true" />
      </span>
      <div class="min-w-0 flex-1">
        <h3 class="text-[20px]/[1.25] text-af-encre">{{ t(`${app.cle}.label`) }}</h3>
        <p class="mt-1 text-[15px]/[1.5] text-af-corps">{{ t(`${app.cle}.description`) }}</p>
      </div>
    </div>
    <NuxtLink
      :to="app.to"
      class="mt-4 inline-flex items-center gap-2 rounded border border-af-encre px-4 py-2 text-[15px] font-semibold text-af-encre transition-colors duration-200 ease-out hover:bg-af-fond"
    >
      {{ t('accueil.cartes.application.ouvrir', { nom: t(`${app.cle}.label`) }) }}
      <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-3 rtl:-scale-x-100" aria-hidden="true" />
    </NuxtLink>
  </article>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

const props = defineProps<{ application: string }>()
const { t } = useI18n()

const famille = computed(() => MODULES_AFRICANS.find(m => m.items.some(i => i.id === props.application)))
const app = computed(() => famille.value?.items.find(i => i.id === props.application))
</script>
