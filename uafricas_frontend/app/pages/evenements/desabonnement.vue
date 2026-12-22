<script setup lang="ts">
/**
 * Désabonnement de l'e-mail d'un rappel d'événement (fil v2, étape 5 ;
 * décision n° 8). Page PUBLIQUE, sans connexion : le lien de l'e-mail porte
 * `?jeton=<uuid>`. L'appel part au montage (un robot qui suit le lien sans
 * JavaScript ne désabonne personne). Le rappel reste dans la cloche.
 */
definePageMeta({ layout: false })
const { t } = useI18n()
useHead(() => ({ title: `${t('evenements.desabonnement.titre')} | AfricanS`, meta: [{ name: 'robots', content: 'noindex' }] }))

const route = useRoute()
const { desabonner } = useSuiviEvenement()
const jeton = computed(() => (typeof route.query.jeton === 'string' ? route.query.jeton.trim() : ''))
const etat = ref<'chargement' | 'fait' | 'erreur'>('chargement')
const titre = ref('')

onMounted(async () => {
  if (!/^[0-9a-f-]{36}$/i.test(jeton.value)) {
    etat.value = 'erreur'
    return
  }
  try {
    titre.value = (await desabonner(jeton.value)).titre
    etat.value = 'fait'
  }
  catch { etat.value = 'erreur' }
})
</script>

<template>
  <NuxtLayout name="africans">
    <div class="mx-auto flex max-w-xl flex-col gap-4 py-10">
      <h1 class="text-[24px]/[1.3] text-af-encre">{{ t('evenements.desabonnement.titre') }}</h1>
      <div v-if="etat === 'chargement'" class="h-28 animate-pulse rounded-lg bg-af-bordure" />
      <div v-else-if="etat === 'fait'" class="flex gap-4 rounded-lg border border-af-bordure bg-af-surface px-5 py-6" role="status">
        <font-awesome-icon icon="fa-solid fa-circle-check" class="mt-0.5 size-6 text-af-vert" aria-hidden="true" />
        <div>
          <p class="text-[15px]/[1.6] text-af-encre">{{ t('evenements.desabonnement.fait', { titre }) }}</p>
          <NuxtLink to="/evenements" class="mt-3 inline-block font-semibold text-af-chocolat hover:underline">{{ t('evenements.desabonnement.retour') }}</NuxtLink>
        </div>
      </div>
      <div v-else class="flex gap-4 rounded-lg border border-af-bordure bg-af-surface px-5 py-6" role="alert">
        <font-awesome-icon icon="fa-solid fa-circle-exclamation" class="mt-0.5 size-6 text-af-faux" aria-hidden="true" />
        <p class="text-[15px]/[1.6] text-af-encre">{{ t('evenements.desabonnement.erreur') }}</p>
      </div>
    </div>
  </NuxtLayout>
</template>
