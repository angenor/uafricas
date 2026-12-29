<script setup lang="ts">
/** « Devinez, puis lisez » : ni compte, ni score gardé. */
const { t } = useI18n()
const { lireDevinettes } = useJeuxLibrafrica()
const { data: questions } = useAsyncData('librafrica-deviner', lireDevinettes)
useHead({ title: () => `${t('librafrica.activites.nom.deviner')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.deviner') })
</script>

<template>
  <LibrafricaEnTete cle="deviner" :titre="t('librafrica.activites.nom.deviner')" :texte="t('librafrica.deviner.texte')">
    <LibrafricaBoiteDeviner v-if="questions?.length" :questions="questions" />
    <LibrafricaRienEncore v-else-if="questions" />
  </LibrafricaEnTete>
</template>
