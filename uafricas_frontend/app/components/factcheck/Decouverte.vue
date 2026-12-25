<script setup lang="ts">
/** « C'est quoi Afrofactcheck ? » : la présentation de l'ancienne page, avec ce que l'on y fait aujourd'hui. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

// Des CLÉS de traduction, traduites à l'affichage.
const RUBRIQUES = [
  { icone: 'fa-solid fa-play', titre: 'factcheck.nav.jouer', texte: 'factcheck.decouverte.jouer' },
  { icone: 'fa-solid fa-book-open', titre: 'factcheck.commun.preuve', texte: 'factcheck.decouverte.preuve' },
  { icone: 'fa-solid fa-users', titre: 'factcheck.accueil.duel', texte: 'factcheck.decouverte.duel' },
  { icone: 'fa-solid fa-bullhorn', titre: 'factcheck.nav.lancer', texte: 'factcheck.decouverte.lancer' }]
</script>

<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    :titre="$t('factcheck.nav.nom')"
    :sous-titre="$t('universite.gouvernance.decouverte.factcheck.sous_titre')"
    icone="fa-solid fa-scale-balanced"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="text-[16px]/[1.5] text-af-corps sm:min-h-[240px]">
        <i18n-t v-if="etape === 0" scope="global" keypath="universite.gouvernance.decouverte.factcheck.intro" tag="p">
          <template #marque><strong class="font-bold text-af-encre">{{ $t('factcheck.nav.nom') }}</strong></template>
          <template #ensemble><strong class="font-bold text-af-encre">{{ $t('universite.gouvernance.decouverte.factcheck.intro_ensemble') }}</strong></template>
          <template #fiable><strong class="font-bold text-af-encre">{{ $t('universite.gouvernance.decouverte.factcheck.intro_fiable') }}</strong></template>
        </i18n-t>

        <template v-else-if="etape === 1">
          <h3 class="text-[19px]/[1.4]">{{ $t('universite.gouvernance.decouverte.commun.faire') }}</h3>
          <ul class="mt-4 grid gap-x-6 gap-y-5 sm:grid-cols-2">
            <li v-for="r in RUBRIQUES" :key="r.titre" class="flex gap-3">
              <font-awesome-icon :icon="r.icone" class="mt-1 size-5 shrink-0 text-af-vert" />
              <div class="min-w-0">
                <p class="font-bold text-af-encre">{{ $t(r.titre) }}</p>
                <p class="text-[15px]/[1.45]">{{ $t(r.texte) }}</p>
              </div>
            </li>
          </ul>
        </template>

        <template v-else>
          <h3 class="text-[19px]/[1.4]">{{ $t('universite.gouvernance.decouverte.commun.notre_objectif') }}</h3>
          <p class="mt-3">{{ $t('universite.gouvernance.decouverte.factcheck.objectif') }}</p>
        </template>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>
