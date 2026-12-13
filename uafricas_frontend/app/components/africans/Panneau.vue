<template>
  <!-- Panneau du rail droit. UN composant pour les neuf contenus relevés :
       Filtres, Statistiques, Tendances, Créateurs à suivre, Communautés,
       Mes ami(e)s, Posts populaires, Langues populaires, Partager cet avis. -->
  <!-- `enLigneSousXl` : sous 1280 px le panneau perd cadre et en-tête pour
       devenir une simple rangée de champs (zone `filtres` du gabarit). -->
  <section :class="enLigneSousXl ? 'xl:rounded-lg xl:border xl:border-af-bordure xl:bg-af-surface' : 'rounded-lg border border-af-bordure bg-af-surface'">
    <header v-if="titre" class="flex items-center gap-3 px-5 pt-5 pb-4" :class="enLigneSousXl && 'max-xl:hidden'">
      <font-awesome-icon v-if="icone" :icon="icone" class="size-6 text-af-chocolat" />
      <h2 class="text-[17px]/[1.4] font-bold">{{ titre }}</h2>
      <button
        v-if="actionLibelle"
        type="button"
        class="ms-auto text-sm font-bold text-af-chocolat transition hover:opacity-70"
        @click="$emit('action')"
      >
        {{ actionLibelle }}
      </button>
    </header>
    <div :class="[enLigneSousXl ? 'xl:px-5 xl:pb-5' : 'px-5 pb-5', !titre && (enLigneSousXl ? 'xl:pt-5' : 'pt-5')]">
      <slot />
    </div>
  </section>
</template>

<script setup lang="ts">
defineProps<{
  titre?: string
  icone?: string
  /** Lien discret à droite du titre, ex. « Réinitialiser ». */
  actionLibelle?: string
  /** Sans cadre ni en-tête sous 1280 px. Le contenu doit alors porter
      lui-même l'action (ex. « Réinitialiser »), l'en-tête étant masqué. */
  enLigneSousXl?: boolean
}>()

defineEmits<{ action: [] }>()
</script>
