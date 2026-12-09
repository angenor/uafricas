<template>
  <section id="decouvrir" class="w-full bg-af-fond py-16 font-af md:py-24">
    <div class="mx-auto max-w-af-conteneur px-6">
      <header class="flex flex-col items-center gap-3 text-center">
        <h2 class="text-[28px]/[1.4] font-bold text-af-chocolat sm:text-[36px]/[1.4] lg:text-[40px]/[1.4]">
          {{ $t('coquille.barre.decouvrir') }}
        </h2>
        <p class="max-w-3xl text-[16px]/[1.4] text-af-corps sm:text-[20px]/[1.4]">
          {{ $t('accueil.decouvrir.intro') }}
        </p>
      </header>

      <div class="mt-12 grid grid-cols-1 gap-5 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-5">
        <NuxtLink
          v-for="item in ITEMS"
          :key="item.titre"
          :to="item.vers"
          class="group flex flex-col items-center gap-2 rounded-[10px] border border-af-bordure bg-white p-6 text-center transition hover:border-af-chocolat"
        >
          <font-awesome-icon
            :icon="item.icone"
            class="mb-2 size-8 text-af-chocolat transition group-hover:scale-110"
          />
          <h3 class="text-[16px]/[1.4] font-bold text-af-encre transition group-hover:text-af-chocolat">
            {{ $t(item.titre) }}
          </h3>
          <p class="text-[12px]/[1.4] text-af-corps">{{ $t(item.description) }}</p>
        </NuxtLink>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
// `titre` et `description` sont des CLÉS de traduction.
const ITEMS = [
  {
    icone: 'fa-solid fa-rocket',
    titre: 'accueil.decouvrir.mission.titre',
    description: 'accueil.decouvrir.mission.description',
    vers: '/a-propos/mission',
  },
  {
    icone: 'fa-solid fa-landmark',
    titre: 'accueil.decouvrir.gouvernance.titre',
    description: 'accueil.decouvrir.gouvernance.description',
    vers: '/universite/gouvernance',
  },
  {
    icone: 'fa-solid fa-handshake',
    titre: 'accueil.decouvrir.partenaires.titre',
    description: 'accueil.decouvrir.partenaires.description',
    vers: '/a-propos/partenaires',
  },
  {
    icone: 'fa-solid fa-circle-info',
    titre: 'accueil.decouvrir.faq.titre',
    description: 'accueil.decouvrir.faq.description',
    vers: '/a-propos/faq',
  },
  {
    icone: 'fa-solid fa-envelope',
    titre: 'accueil.decouvrir.contact.titre',
    description: 'accueil.decouvrir.contact.description',
    vers: '/a-propos/contact',
  },
]
</script>
