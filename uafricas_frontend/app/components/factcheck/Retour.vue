<script setup lang="ts">
/** « Retour » : la page d'avant dans l'application, sinon son accueil. */
const router = useRouter()
const retour = () => {
  const avant = String(router.options.history.state.back ?? '')
  if (avant.startsWith(URL_FACTCHECK)) router.back()
  else navigateTo(URL_FACTCHECK)
}
</script>

<template>
  <FactcheckBouton icone="fa-solid fa-arrow-left" @click="retour">{{ $t('factcheck.commun.retour') }}</FactcheckBouton>
</template>
