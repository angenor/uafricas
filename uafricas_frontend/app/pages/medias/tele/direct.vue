<script setup lang="ts">
/**
 * En direct : les chaînes à l'antenne en ce moment, d'après leur grille de
 * programmation résolue à la lecture (`creneau_programmation`, 09n).
 */
definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => t('media.page_tele_direct.meta_titre'),
  meta: [{ name: 'description', content: () => t('media.page_tele_direct.meta_description') }],
})

const total = ref<number | null>(null)
const filtres = { en_direct: true }
</script>

<template>
  <NuxtLayout name="africans-cinema">
    <template #bandeau>
      <MediaEnteteFamilleTele
        famille="direct"
        :titre="t('commun.etats.en_direct')"
        :description="t('media.page_tele_direct.description')"
        :nombre="total"
      />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: 'Africamood', vers: '/medias' }, { libelle: t('media.nav.tele'), vers: '/medias/tele' }, { libelle: t('commun.etats.en_direct') }]"
      />
    </template>

    <MediaCatalogueChainesTele
      :filtres="filtres"
      :message-vide="t('media.page_tele_direct.vide')"
      :conseil-vide="t('media.page_tele_direct.vide_conseil')"
      @total="total = $event"
    >
      <template #vide>
        <NuxtLink
          to="/medias/tele"
          class="mt-5 inline-block rounded-lg border border-af-bordure px-5 py-2 text-[14px]/[1.4] font-bold text-af-corps transition hover:border-af-chocolat hover:text-af-chocolat"
        >
          {{ t('media.page_tele_direct.toutes_chaines') }}

        </NuxtLink>
      </template>
    </MediaCatalogueChainesTele>
  </NuxtLayout>
</template>
