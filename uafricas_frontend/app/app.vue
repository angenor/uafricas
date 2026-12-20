<template>
  <div data-theme="light">
    <NuxtRouteAnnouncer />
    <NuxtLayout>
      <NuxtPage />
    </NuxtLayout>
  </div>
</template>

<script setup lang="ts">
// Référencement commun à toutes les pages. Une page qui pose sa propre URL canonique
// ou son propre og:url la remplace (même clé, la page passe après).
const route = useRoute()

// Applications visitées, montrées dans le bloc « Explorer » du menu.
suivreVisitesExplorer()

const site = String(useRuntimeConfig().public.siteUrl).replace(/\/$/, '')
// Sans la requête : `?page=2` ou `?filtre=…` ne doivent pas créer des doublons.
const urlCanonique = computed(() => `${site}${route.path === '/' ? '/' : route.path.replace(/\/$/, '')}`)

// Direction « Carnet de route » (DESIGN.md) sur tout le site public : papier,
// Source Sans 3, titres en Young Serif. Posée sur le `body` pour que les modales
// téléportées la portent aussi. Le back-office garde daisyUI et ses polices.
const carnet = computed(() => !route.path.startsWith('/admin'))
useHead({ bodyAttrs: { class: computed(() => (carnet.value ? 'af-carnet af-carnet-texte bg-af-fond text-af-encre' : 'af-admin')) } })

useHead({
  link: [{ rel: 'canonical', href: urlCanonique, key: 'canonical' }],
  meta: [{ property: 'og:url', content: urlCanonique, key: 'og:url' }],
  script: [{
    type: 'application/ld+json',
    key: 'ld-organisation',
    innerHTML: JSON.stringify({
      '@context': 'https://schema.org',
      '@graph': [
        {
          '@type': 'Organization',
          '@id': `${site}/#organisation`,
          'name': 'AfricanS',
          'alternateName': 'UAfricas : United Africa for Sustainable Development',
          'url': `${site}/`,
          'logo': `${site}/icons/app/icon-512.png`,
        },
        {
          '@type': 'WebSite',
          '@id': `${site}/#site`,
          'name': 'AfricanS',
          'url': `${site}/`,
          'inLanguage': 'fr',
          'publisher': { '@id': `${site}/#organisation` },
        },
      ],
    }),
  }],
})
</script>
