<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Afrolang"
    :sous-titre="$t('afrolang.decouverte.sous_titre')"
    icone="fa-solid fa-language"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="afrolang.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque>
            <strong class="font-bold text-af-encre">Afrolang</strong>
          </template>
          <template #mission>
            <strong class="font-bold text-af-encre">{{ $t('afrolang.decouverte.intro_mission') }}</strong>
          </template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ $t('afrolang.decouverte.que_faire') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.titre"
                class="flex gap-3 rounded-[10px] border border-af-bordure p-4"
              >
                <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-vert" />
                <div class="min-w-0">
                  <p class="text-[14px]/[1.4] font-bold">{{ $t(item.titre) }}</p>
                  <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ $t(item.texte) }}</p>
                </div>
              </div>
            </div>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ $t('afrolang.decouverte.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ $t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ $t('afrolang.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ $t('afrolang.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Afrolang ? » : portée sur `AfricansModaleDecouverte`, comme
 * Codimoi. Le texte est repris mot pour mot de l'ancienne modale : c'est
 * l'habillage qui change, pas le propos.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

// Les libellés sont des CLÉS de traduction, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-video', titre: 'afrolang.decouverte.fonctions.salles.titre', texte: 'afrolang.decouverte.fonctions.salles.texte' },
  { icone: 'fa-solid fa-chalkboard-user', titre: 'afrolang.decouverte.fonctions.ateliers.titre', texte: 'afrolang.decouverte.fonctions.ateliers.texte' },
  { icone: 'fa-solid fa-book-open', titre: 'afrolang.decouverte.fonctions.ressources.titre', texte: 'afrolang.decouverte.fonctions.ressources.texte' },
  { icone: 'fa-solid fa-door-open', titre: 'afrolang.decouverte.fonctions.propres_salles.titre', texte: 'afrolang.decouverte.fonctions.propres_salles.texte' }]

const OUTILS = [
  'afrolang.decouverte.outils.visio',
  'afrolang.decouverte.outils.tableau_blanc',
  'afrolang.decouverte.outils.chat',
  'afrolang.decouverte.outils.ressources',
  'afrolang.decouverte.outils.reactions',
]
</script>
