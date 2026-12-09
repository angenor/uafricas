<script setup lang="ts">
/**
 * Radios Africans : production propre de la plateforme (US2).
 *
 * Page DISTINCTE de `/medias/radio/nationales` : l'adresse est inchangée
 * (FR-012), aucune redirection, aucune fusion. Seule l'origine `africans`,
 * fixée ici, garantit qu'aucune station ne figure sur les deux pages (FR-014).
 *
 * Le corps est partagé : les deux fichiers ne différaient que par cette
 * origine, une teinte et quatre phrases.
 *
 * L'écoute est confiée à la barre de lecture du gabarit, qui survit au
 * défilement et à la navigation (FR-017) : cette page ne monte aucun lecteur.
 */
definePageMeta({ layout: false })

const { t } = useI18n()

useHead({
  title: () => t('media.page_radio_africans.meta_titre'),
  meta: [
    {
      name: 'description',
      content: () => t('media.page_radio_africans.meta_description'),
    }],
})
</script>

<template>
  <MediaVitrineStationsRadio
    origine="africans"
    :titre="t('media.page_radio_africans.titre')"
    :accroche="t('media.page_radio_africans.accroche')"
    image="/images/banners/radio-africans.avif"
    segment="Africans"
    :vide-titre="t('media.page_radio_africans.vide_titre')"
    :vide-texte="t('media.page_radio_africans.vide_texte')"

  />
</template>
