<script setup lang="ts">
/**
 * En direct : les chaînes à l'antenne en ce moment, d'après leur grille de
 * programmation résolue à la lecture (`creneau_programmation`, 09n).
 */
definePageMeta({ layout: false })

useHead({
  title: 'En direct | Africans Télé',
  meta: [{ name: 'description', content: 'Les télés africaines à l’antenne en ce moment.' }],
})

const total = ref<number | null>(null)
const filtres = { en_direct: true }
</script>

<template>
  <NuxtLayout name="africans-cinema">
    <template #bandeau>
      <MediaEnteteFamilleTele
        famille="direct"
        titre="En direct"
        description="Les chaînes à l’antenne en ce moment, d’après leur grille de programmation."
        :nombre="total"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: 'Télé', vers: '/medias/tele' }, { libelle: 'En direct' }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      message-vide="Aucune chaîne n’est à l’antenne en ce moment"
      conseil-vide="Revenez plus tard, ou parcourez toutes les chaînes."
      @total="total = $event"
    >
      <template #vide>
        <NuxtLink
          to="/medias/tele"
          class="mt-5 inline-block rounded-lg border border-af-bordure px-5 py-2 text-[14px]/[1.4] font-bold text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
        >
          Toutes les chaînes
        </NuxtLink>
      </template>
    </MediaCatalogueChainesTele>
  </NuxtLayout>
</template>
