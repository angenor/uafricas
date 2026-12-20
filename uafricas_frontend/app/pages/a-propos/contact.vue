<template>
  <div class="min-h-screen bg-af-fond">
    <!-- Hero Section (compact, titre ↔ description au survol) -->
    <div class="group relative overflow-hidden bg-custom-chocolat">
      <div class="absolute inset-0 opacity-10">
        <div class="absolute inset-0" style="background-image: url('data:image/svg+xml,%3Csvg width=&quot;60&quot; height=&quot;60&quot; viewBox=&quot;0 0 60 60&quot; xmlns=&quot;http://www.w3.org/2000/svg&quot;%3E%3Cg fill=&quot;none&quot; fill-rule=&quot;evenodd&quot;%3E%3Cg fill=&quot;%23ffffff&quot; fill-opacity=&quot;0.4&quot;%3E%3Cpath d=&quot;M36 34v-4h-2v4h-4v2h4v4h2v-4h4v-2h-4zm0-30V0h-2v4h-4v2h4v4h2V6h4V4h-4zM6 34v-4H4v4H0v2h4v4h2v-4h4v-2H6zM6 4V0H4v4H0v2h4v4h2V6h4V4H6z&quot;/%3E%3C/g%3E%3C/g%3E%3C/svg%3E');" />
      </div>

      <div class="relative max-w-4xl mx-auto px-4 pt-16 pb-8 text-center text-white select-none">
        <div class="inline-flex items-center gap-2 bg-white/20 px-4 py-1.5 rounded-full text-sm font-medium mb-4">
          <font-awesome-icon :icon="['fas', 'envelope']" class="w-4 h-4" />
          {{ t('apropos.contact.badge') }}
        </div>
        <!-- Conteneur fixe : le titre et la description se superposent (crossfade au survol) -->
        <div class="relative flex items-center justify-center min-h-10 md:min-h-12">
          <h1 class="absolute inset-0 flex items-center justify-center text-2xl md:text-4xl font-bold font-display transition-opacity duration-300 group-hover:opacity-0">
            {{ t('coquille.pied.contact') }}
          </h1>
          <p class="absolute inset-0 flex items-center justify-center text-white/95 text-sm md:text-base px-2 opacity-0 transition-opacity duration-300 group-hover:opacity-100">
            {{ t('apropos.contact.intro') }}
          </p>
        </div>
      </div>

      <div class="absolute bottom-0 left-0 right-0">
        <svg class="w-full h-12 md:h-16" viewBox="0 0 1440 54" fill="none" xmlns="http://www.w3.org/2000/svg" preserveAspectRatio="none">
          <path d="M0 22L60 16.7C120 11 240 1 360 0.7C480 1 600 11 720 16.7C840 22 960 22 1080 16.7C1200 11 1320 1 1380 0.7L1440 0V54H1380C1320 54 1200 54 1080 54C960 54 840 54 720 54C600 54 480 54 360 54C240 54 120 54 60 54H0V22Z" fill="#f9fafb"/>
        </svg>
      </div>
    </div>

    <!-- Breadcrumb -->
    <div class="bg-af-fond">
      <div class="max-w-7xl mx-auto px-4 py-4">
        <CommonBreadcrumbNav />
      </div>
    </div>

    <!-- Contenu -->
    <section class="max-w-7xl mx-auto px-4 md:px-8 py-12">
      <div class="grid grid-cols-1 lg:grid-cols-5 gap-8">
        <div class="lg:col-span-3 bg-af-surface rounded-lg border border-af-bordure p-5 md:p-8">
          <h2 class="text-[22px]/[1.15] text-af-encre mb-6">{{ t('apropos.contact.envoyer_message') }}</h2>
          <AProposFormulaireContact />
        </div>

        <!-- Coordonnées : l'adresse seule. Ni numéro de remplissage ni réseau
             sans adresse ; ils reviendront le jour où ils existeront. -->
        <div class="lg:col-span-2 space-y-6">
          <div class="bg-af-surface rounded-lg border border-af-bordure p-6">
            <h2 class="text-[18px]/[1.3] text-af-encre mb-3">{{ t('apropos.contact.coordonnees') }}</h2>
            <p class="text-[14px]/[1.4] text-af-atone">{{ t('auth.champs.email') }}</p>
            <a href="mailto:uafricas@gmail.com" class="text-[16px]/[1.5] font-semibold text-af-chocolat break-all hover:underline">uafricas@gmail.com</a>
          </div>

          <div class="bg-af-surface rounded-lg border border-af-bordure p-6">
            <h2 class="text-[18px]/[1.3] text-af-encre mb-2">{{ t('apropos.contact.questions_frequentes') }}</h2>
            <p class="text-[14px]/[1.5] text-af-corps mb-3">{{ t('apropos.contact.consulter_faq') }}</p>
            <NuxtLink to="/a-propos/faq" class="text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline">
              {{ t('apropos.contact.voir_faq') }}
            </NuxtLink>
          </div>
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
const { t } = useI18n()

useHead({
  title: () => t('apropos.contact.titre_page'),
  meta: [
    { name: 'description', content: () => t('apropos.contact.meta_description') }
  ]
})
</script>
