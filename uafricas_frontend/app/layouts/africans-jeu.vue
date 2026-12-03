<template>
  <!--
    Gabarit « jeu » : l'écran de partie occupe tout l'écran.

    Ce qui est retiré par rapport au gabarit `africans`, et pourquoi :

      • Barre supérieure, navigation latérale, rail et fil d'Ariane. Une partie
        se joue en quelques minutes, le regard sur une seule chose : la question.
        La page fournit sa propre barre de jeu (quitter, progression, série),
        et quitter passe par une croix, avec confirmation.

      • Le DOCK de messagerie. Il recouvrait la zone d'action en bas d'écran,
        précisément là où se trouvent « Valider » et « Continuer ». Les services
        de la messagerie restent montés (`sans-dock`) : un appel entrant ou une
        invitation à un duel s'affichent toujours pendant la partie.

      • La barre de lecture persistante des médias : une émission qui jouerait
        sous la partie couvrirait les sons des épreuves.
  -->
  <div class="af-carnet af-carnet-texte flex min-h-svh flex-col bg-af-fond font-af text-af-encre antialiased">
    <slot />

    <ClientOnly>
      <SocialMessagerieFlottante v-if="estConnecte" sans-dock />
    </ClientOnly>
  </div>
</template>

<script setup lang="ts">
import { useUserStore } from '~/stores/user'

const userStore = useUserStore()
const estConnecte = computed(() => userStore.isAuthenticated)

// Direction « Carnet de route » (DESIGN.md). Posée aussi sur le body : les
// modales se téléportent hors du gabarit et s'ouvriraient sans le papier.
useHead({ bodyAttrs: { class: 'af-carnet' } })
</script>
