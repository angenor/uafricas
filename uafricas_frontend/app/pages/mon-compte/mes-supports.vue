<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[{ libelle: t('media.nav.mon_compte'), vers: '/mon-compte/profil' }, { libelle: t('media.page_mes_supports.titre') }]"
      />
    </template>

    <div class="flex flex-col gap-6">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">{{ t('media.page_mes_supports.titre') }}</h1>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('media.page_mes_supports.sous_titre') }}</p>
      </header>
      <MediaMesSupports />
    </div>

    <template #rail>
      <ComptePanneauNavigation />
    </template>
  </NuxtLayout>
</template>

<script setup lang="ts">
/**
 * Page dédiée aux supports que je détiens, US5, US6.
 *
 * Le contenu vit dans `MediaMesSupports`, également monté en onglet de
 * `/mon-compte/profil` : cette URL reste le point d'arrivée des liens envoyés
 * par courriel et des invitations, sans dupliquer l'écran.
 */
definePageMeta({ middleware: 'auth', layout: false })

const { t } = useI18n()
useHead({ title: () => t('media.page_mes_supports.meta_titre') })


</script>
