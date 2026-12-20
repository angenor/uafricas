<template>
  <!--
    Gabarit « large » : la barre supérieure du site, puis la page sur toute la
    largeur de l'écran, sans navigation latérale ni rail.

    Fait pour les applications qui portent leur propre navigation et leur propre
    mise en page, comme Afripulse (maquette de l'équipe design, 17/12/2026) :
    sur ordinateur, sa page occupe exactement la hauteur de l'écran sous cette
    barre (`--haut-site`, relié à `--spacing-af-barre` par la page). Un menu
    latéral de 312 px lui retirerait la colonne de photo qui ouvre chaque fiche.

    Même thème clair que le gabarit `africans` (posé sur le `body` par `app.vue`).
  -->
  <div class="flex min-h-screen flex-col bg-af-fond font-af text-af-encre antialiased">
    <AfricansBarreSuperieure />

    <main class="flex min-w-0 flex-1 flex-col"><slot /></main>

    <!-- Services globaux repris du gabarit `africans` : montés hors du <slot/>,
         c'est ce placement qui fait survivre l'écoute et la messagerie à la
         navigation. -->
    <ClientOnly>
      <SocialMessagerieFlottante v-if="estConnecte" />
    </ClientOnly>
    <ClientOnly>
      <MediaBarreLecturePersistante />
    </ClientOnly>
  </div>
</template>

<script setup lang="ts">
import { useUserStore } from '~/stores/user'

const userStore = useUserStore()
const estConnecte = computed(() => userStore.isAuthenticated)
</script>
