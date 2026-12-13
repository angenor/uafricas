<template>
  <!--
    Gabarit de la refonte. Mesuré dans Figma sur un artboard de 1920 :
    conteneur 1443, colonnes 312 / 733 / 312.

    Deux écarts de la maquette sont corrigés ici plutôt que reproduits :
      - le conteneur y est décentré (174 px à gauche, 303 à droite) → centré ;
      - les gouttières y valent 73 et 26 px → une seule valeur de 40 px, qui
        redonne 739 px à la colonne principale, à 6 px du 733 d'origine.
  -->
  <div class="flex min-h-screen flex-col bg-af-fond font-af text-af-encre antialiased">
    <AfricansBarreSuperieure />

    <slot name="bandeau" />

    <div class="mx-auto w-full max-w-af-conteneur flex-1 px-6">
      <slot name="fil-ariane" />

      <div class="af-grille py-8" :class="{ 'af-grille--filtres': $slots.filtres }">
        <AfricansNavLaterale class="af-zone-nav" />
        <!-- Filtres et recherche : une zone à part du rail. Le rail s'empile
             SOUS le contenu en dessous de 1280 px — des filtres qui y vivraient
             se retrouveraient après toute la liste qu'ils filtrent. Ici ils
             passent au-dessus du contenu, puis rejoignent la tête du rail
             quand celui-ci devient une vraie colonne latérale. Les panneaux
             posés là prennent `en-ligne-sous-xl` : une barre compacte sous la
             recherche plutôt qu'un panneau de 300 px de haut. -->
        <div v-if="$slots.filtres" class="af-zone-filtres flex min-w-0 flex-col gap-3 xl:gap-6">
          <slot name="filtres" />
        </div>
        <main class="af-zone-principale min-w-0"><slot /></main>
        <aside v-if="$slots.rail" class="af-zone-rail min-w-0">
          <div class="flex flex-col gap-6"><slot name="rail" /></div>
        </aside>
      </div>
    </div>

    <!-- Services globaux repris du layout par défaut : montés hors du <slot/>,
         c'est ce placement qui fait survivre l'écoute et la messagerie à la
         navigation. Les retirer ici casserait les deux. -->
    <ClientOnly>
      <SocialMessagerieFlottante v-if="estConnecte" />
    </ClientOnly>
    <ClientOnly>
      <MediaBarreLecturePersistante />
    </ClientOnly>
    <ClientOnly>
      <JeuProposerJouer v-if="estConnecte" />
    </ClientOnly>
  </div>
</template>

<script setup lang="ts">
import { useUserStore } from '~/stores/user'

const userStore = useUserStore()
const estConnecte = computed(() => userStore.isAuthenticated)

// Couleurs et polices du carnet : posées sur le `body` par `app.vue` pour tout le site public.
</script>

<style>
/* Grille en zones nommées : le rail passe sous le contenu, et la navigation
   devient une bande horizontale en mobile sans changer d'ordre dans le DOM :
   l'ordre de lecture reste celui de la maquette.

   La zone `rail` est déclarée DÈS le premier palier, même quand elle n'est
   qu'une troisième ligne. L'omettre ne la faisait pas disparaître : un
   `grid-area: rail` qui ne correspond à aucune zone nommée fait fabriquer au
   navigateur des lignes IMPLICITES `rail-start`/`rail-end`, donc des pistes de
   colonne supplémentaires en `auto`. La piste automatique du rail prenait alors
   sa largeur de contenu et le `minmax(0, 1fr)` de la colonne principale se
   voyait attribuer ce qui restait, c'est-à-dire ZÉRO : sous 1024 px, le contenu
   des 57 pages qui servent un rail était réduit à une colonne de 0 px de large. */
.af-grille {
  display: grid;
  gap: 2.5rem;
  grid-template-areas:
    'nav'
    'principale'
    'rail';
  grid-template-columns: minmax(0, 1fr);
}
.af-zone-nav { grid-area: nav; }
.af-zone-principale { grid-area: principale; }
.af-zone-rail { grid-area: rail; }
.af-zone-filtres { grid-area: filtres; }

/* Variante servie seulement quand la page fournit des filtres : une zone vide
   déclarée en permanence coûterait une gouttière de 2,5 rem à toutes les autres. */
.af-grille--filtres {
  grid-template-areas:
    'nav'
    'filtres'
    'principale'
    'rail';
}

/* Le rail n'apparaît qu'à partir de 1024 px : en dessous, ses panneaux sont
   secondaires (filtres, statistiques) et écraseraient la colonne principale. */
@media (min-width: 64rem) {
  .af-grille {
    grid-template-areas:
      'nav principale'
      'nav rail';
    grid-template-columns: var(--spacing-af-colonne) minmax(0, 1fr);
    align-content: start;
  }
  .af-grille--filtres {
    grid-template-areas:
      'nav filtres'
      'nav principale'
      'nav rail';
  }

  /* La navigation reste à l'écran pendant que la colonne principale défile.
     `align-self: start` est INDISPENSABLE : par défaut un élément de grille
     s'étire à la hauteur de sa zone, et un élément aussi haut que sa zone n'a
     aucune marge pour coller : la règle `sticky` serait sans effet.
     Le décalage part sous la barre supérieure, elle-même collante. */
  .af-zone-nav {
    position: sticky;
    top: calc(var(--spacing-af-barre) + 1rem);
    align-self: start;
    /* Une colonne plus haute que l'écran doit défiler pour elle-même, sinon
       ses dernières entrées deviennent inatteignables. */
    max-height: calc(100svh - var(--spacing-af-barre) - 2rem);
    overflow-y: auto;
  }
}

@media (min-width: 80rem) {
  .af-grille {
    grid-template-areas: 'nav principale rail';
    grid-template-columns:
      var(--spacing-af-colonne)
      minmax(0, 1fr)
      var(--spacing-af-colonne);
  }

  /* Les filtres coiffent le rail ; la colonne principale couvre les deux
     lignes. `auto 1fr` cale la première ligne sur la hauteur des filtres, et la
     gouttière verticale reprend celle qui sépare les panneaux du rail. */
  .af-grille--filtres {
    grid-template-areas:
      'nav principale filtres'
      'nav principale rail';
    grid-template-rows: auto 1fr;
    row-gap: 1.5rem;
  }

  /* Le rail ne colle QU'À PARTIR DE 1280 px, là où il est une vraie colonne
     latérale. En dessous il est empilé sous le contenu : l'y coller le ferait
     flotter au milieu de la page, ce qui n'aurait aucun sens. */
  .af-zone-rail {
    position: sticky;
    top: calc(var(--spacing-af-barre) + 1rem);
    align-self: start;
    max-height: calc(100svh - var(--spacing-af-barre) - 2rem);
    overflow-y: auto;
  }
}
</style>
