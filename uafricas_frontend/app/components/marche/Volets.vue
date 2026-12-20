<script setup lang="ts">
/**
 * Les deux volets d'AfroZmarket. La ZLECAf (filières de chaque pays, annuaire
 * des acteurs du commerce) vient en premier : c'est l'entrée du module, et la
 * seule partie remplie dès le départ. Les annonces des membres (vente, troc,
 * don) suivent. Posé dans le slot `centre` du fil d'Ariane.
 */
const route = useRoute()
const VOLETS = [
  { vers: '/marche-africain', libelle: 'Filières et annuaire', icone: 'fa-solid fa-map-location-dot' },
  { vers: '/marche-africain/annonces', libelle: 'Annonces', icone: 'fa-solid fa-store' },
]
const estZlecaf = computed(() =>
  route.path === '/marche-africain' || route.path === '/marche-africain/' || route.path.startsWith('/marche-africain/zlecaf'))
const actif = (vers: string) => (vers === '/marche-africain' ? estZlecaf.value : !estZlecaf.value)
</script>

<template>
  <nav aria-label="Volets d’AfroZmarket" class="flex rounded border border-af-bordure bg-af-surface p-1">
    <NuxtLink
      v-for="v in VOLETS"
      :key="v.vers"
      :to="v.vers"
      class="flex items-center gap-2 rounded-sm px-3 py-1.5 text-[14px]/[1.4] font-semibold transition"
      :class="actif(v.vers) ? 'bg-af-chocolat text-af-surface' : 'text-af-corps hover:text-af-encre'"
      :aria-current="actif(v.vers) ? 'page' : undefined"
    >
      <font-awesome-icon :icon="v.icone" class="size-3.5" />
      {{ v.libelle }}
    </NuxtLink>
  </nav>
</template>
