<template>
  <!-- « À propos d'AfricanS » (maquette du fil v2, § 10.3) : une fenêtre, et
       non plus un bloc sous le fil. Mission, gouvernance, partenaires, questions
       fréquentes et contact. -->
  <AfricansModale v-model="aProposOuvert" :titre="t('accueil.a_propos.titre')" ton="chocolat" taille="large">
    <AccueilAPropos dans-fenetre />
  </AfricansModale>
</template>

<script setup lang="ts">
const { t } = useI18n()
const { aProposOuvert, aProposSection } = useAPropos()

// « Nos partenaires » descend tout droit à la vitrine.
watch(aProposOuvert, async (ouvert) => {
  if (!ouvert || aProposSection.value !== 'partenaires') return
  await nextTick()
  setTimeout(() => document.getElementById('a-propos-partenaires')?.scrollIntoView({ block: 'start' }), 60)
})
</script>
