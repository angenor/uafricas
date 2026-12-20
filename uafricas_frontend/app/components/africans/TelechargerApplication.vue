<template>
  <div class="mt-4 border-t border-af-bordure pt-2">
    <!-- Un seul magasin renseigné : lien direct. Les deux : on choisit. Aucun :
         la ligne l'annonce sans simuler un lien. -->
    <a
      v-if="magasins.length === 1"
      :href="magasins[0]!.url"
      target="_blank"
      rel="noopener noreferrer"
      :class="LIGNE"
      class="hover:text-af-chocolat"
    >
      <AfricansIconeMenu nom="device-mobile" class="size-[18px]" />
      <span>{{ t('menu.nav.telecharger') }}</span>
    </a>

    <details v-else-if="magasins.length" class="text-af-atone">
      <summary :class="LIGNE" class="cursor-pointer list-none hover:text-af-chocolat [&::-webkit-details-marker]:hidden">
        <AfricansIconeMenu nom="device-mobile" class="size-[18px]" />
        <span>{{ t('menu.nav.telecharger') }}</span>
      </summary>
      <ul class="ps-12 pb-1">
        <li v-for="m in magasins" :key="m.nom">
          <a :href="m.url" target="_blank" rel="noopener noreferrer" class="block py-1 text-[13px]/[1.4] text-af-chocolat hover:underline">{{ m.nom }}</a>
        </li>
      </ul>
    </details>

    <p v-else :class="LIGNE">
      <AfricansIconeMenu nom="device-mobile" class="size-[18px]" />
      <span class="min-w-0 flex-1">
        <span>{{ t('menu.nav.telecharger') }}</span>
        <span class="block text-[11px]/[1.4]">{{ t('menu.nav.bientot') }}</span>
      </span>
    </p>
  </div>
</template>

<script setup lang="ts">
const LIGNE = 'flex items-center gap-3 px-4 py-2 text-[14px]/[1.4] text-af-atone'

const { t } = useI18n()
const { appStoreUrl, playStoreUrl } = useRuntimeConfig().public

const magasins = [
  { nom: 'App Store', url: appStoreUrl as string },
  { nom: 'Google Play', url: playStoreUrl as string },
].filter(m => m.url)
</script>
