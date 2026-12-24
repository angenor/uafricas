<template>
  <!--
    Gabarit de la refonte. Mesuré dans Figma sur un artboard de 1920 :
    conteneur 1443, colonnes 312 / 733 / 312.

    Deux écarts de la maquette sont corrigés ici plutôt que reproduits :
      - le conteneur y est décentré (174 px à gauche, 303 à droite) → centré ;
      - les gouttières y valent 73 et 26 px → une seule valeur de 40 px, qui
        redonne 739 px à la colonne principale, à 6 px du 733 d'origine.
  -->
  <div class="flex min-h-screen flex-col bg-af-fond pb-16 font-af text-af-encre antialiased [--af-reserve-bas:4rem] md:pb-0">
    <AfricansBarreSuperieure />
    <AfricansOngletsApplications />

    <slot name="bandeau" />

    <div class="mx-auto w-full max-w-af-conteneur flex-1 px-2.5 sm:px-6">
      <slot name="fil-ariane" />

      <div class="af-grille py-4 sm:py-8" :class="{ 'af-grille--filtres': $slots.filtres, 'af-grille--pleine': pleineLargeur }">
        <!-- `sous-nav` : un bloc propre à la page sous le menu (« Mes envies »
             du fil), à partir de 1024 px seulement, quand le menu est une
             vraie colonne. La page le reprend elle-même sous cette largeur. -->
        <div class="af-zone-nav">
          <AfricansNavLaterale />
          <div v-if="$slots['sous-nav']" class="mt-6 hidden border-t border-af-bordure pt-5 lg:block">
            <slot name="sous-nav" />
          </div>
          <AfricansPiedColonne class="mt-6 hidden lg:flex" />
        </div>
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
    <AfricansBarreBas />
    <ClientOnly>
      <FilFenetreQuestions v-if="estConnecte" />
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

/** `pleine-largeur` : page sans rail dont le contenu prend aussi sa place. */
defineProps<{ pleineLargeur?: boolean }>()

const userStore = useUserStore()
const estConnecte = computed(() => userStore.isAuthenticated)

// Couleurs et polices du carnet : posées sur le `body` par `app.vue` pour tout le site public.
</script>

<style>
/* Grille en zones nommées : deux colonnes à TOUTES les largeurs (cahier des
   charges du menu, 12/12/2026), le rail passant sous le contenu tant qu'il n'a
   pas sa propre colonne. L'ordre de lecture reste celui du DOM.

   La zone `rail` est déclarée DÈS le premier palier : un `grid-area: rail` qui
   ne correspond à aucune zone nommée fait fabriquer au navigateur des pistes
   IMPLICITES en `auto`, qui prennent leur largeur de contenu et laissent ZÉRO au
   `minmax(0, 1fr)` de la colonne principale.

   `--af-menu` : largeur du menu. Sous 1024 px, une barre d'icônes ; le menu
   complet s'ouvre alors PAR-DESSUS la page, sans déplacer le contenu. */
.af-grille {
  --af-menu: 46px;
  display: grid;
  column-gap: 0.625rem;
  row-gap: 2.5rem;
  grid-template-areas:
    'nav principale'
    'nav rail';
  grid-template-columns: var(--af-menu) minmax(0, 1fr);
  align-content: start;
}
.af-zone-nav { grid-area: nav; }
.af-zone-principale { grid-area: principale; }
.af-zone-rail { grid-area: rail; }
.af-zone-filtres { grid-area: filtres; }

/* Variante servie seulement quand la page fournit des filtres : une zone vide
   déclarée en permanence coûterait une gouttière de 2,5 rem à toutes les autres. */
.af-grille--filtres {
  grid-template-areas:
    'nav filtres'
    'nav principale'
    'nav rail';
}

/* La navigation reste à l'écran pendant que la colonne principale défile.
   `align-self: start` est INDISPENSABLE : par défaut un élément de grille
   s'étire à la hauteur de sa zone, et un élément aussi haut que sa zone n'a
   aucune marge pour coller. Une colonne plus haute que l'écran défile pour
   elle-même, sinon ses dernières entrées seraient inatteignables. */
.af-zone-nav {
  position: sticky;
  top: calc(var(--spacing-af-barre) + 0.5rem);
  align-self: start;
  max-height: calc(100svh - var(--spacing-af-barre) - 1rem);
  overflow-y: auto;
  scrollbar-width: none;
}

/* Téléphone : la barre du bas (maquette) remplace le menu d'icônes. */
@media (width < 48rem) {
  .af-grille { grid-template-columns: minmax(0, 1fr); grid-template-areas: 'principale' 'rail'; }
  .af-grille--filtres { grid-template-areas: 'filtres' 'principale' 'rail'; }
  .af-zone-nav { display: none; }
}
@media (min-width: 48rem) {
  .af-grille { column-gap: 1.5rem; }
}
@media (width < 64rem) {
  /* Une position collante crée un contexte d'empilement : sans `z-index`, le
     tiroir ouvert passerait SOUS les éléments positionnés du contenu. */
  .af-zone-nav { z-index: 40; }
}
@media (min-width: 64rem) {
  .af-grille { --af-menu: var(--spacing-af-colonne); column-gap: 2.5rem; }
  .af-zone-nav {
    top: calc(var(--spacing-af-barre) + 1rem);
    max-height: calc(100svh - var(--spacing-af-barre) - 2rem);
  }
}

@media (min-width: 80rem) {
  .af-grille {
    grid-template-areas: 'nav principale rail';
    grid-template-columns:
      var(--af-menu)
      minmax(0, 1fr)
      var(--spacing-af-colonne);
  }

  .af-grille--pleine {
    grid-template-areas: 'nav principale';
    grid-template-columns: var(--af-menu) minmax(0, 1fr);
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
