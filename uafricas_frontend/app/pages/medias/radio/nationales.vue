<script setup lang="ts">
/**
 * Radios Nationales : stations rattachées à un territoire africain (US2).
 *
 * Page DISTINCTE de `/medias/radio/africans` : l'adresse est inchangée
 * (FR-012), aucune redirection, aucune fusion. L'origine `territoire` est fixée
 * ici.
 *
 * Auparavant, les deux pages ne différaient que par un pré-filtre sur le TYPE
 * de station : une même station pouvait donc figurer sur les deux. L'origine de
 * publication est ce qui les sépare réellement (FR-014).
 */
definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => t('media.page_radio_nationales.meta_titre'),
  meta: [
    {
      name: 'description',
      content: () => t('media.page_radio_nationales.meta_description'),
    }],
})
</script>

<template>
  <MediaVitrineStationsRadio
    origine="territoire"
    :titre="t('media.page_radio_nationales.titre')"
    :accroche="t('media.page_radio_nationales.accroche')"
    image="/images/banners/radio-national.jpg"
    :segment="t('media.page_radio_nationales.segment')"
    :vide-titre="t('media.page_radio_nationales.vide_titre')"
    :vide-texte="t('media.page_radio_nationales.vide_texte')"

  />
</template>
