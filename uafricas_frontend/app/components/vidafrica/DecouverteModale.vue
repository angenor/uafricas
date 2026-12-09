<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Vidafrica"
    :sous-titre="$t('vidafrica.decouverte.sous_titre')"
    icone="fa-solid fa-video"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="vidafrica.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque>
            <strong class="font-bold text-af-encre">Vidafrica</strong>
          </template>
          <template #a_plusieurs>
            <strong class="font-bold text-af-encre">{{ $t('vidafrica.decouverte.intro_a_plusieurs') }}</strong>
          </template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ $t('vidafrica.decouverte.que_faire') }}</h3>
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ $t('vidafrica.decouverte.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ $t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ $t('vidafrica.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ $t('vidafrica.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Vidafrica ? » : portée sur `AfricansModaleDecouverte`, comme
 * Codimoi. Le texte est repris mot pour mot de l'ancienne modale : c'est
 * l'habillage qui change, pas le propos.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

// Les libellés sont des CLÉS de traduction, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-language', titre: 'vidafrica.decouverte.fonctions.traduire.titre', texte: 'vidafrica.decouverte.fonctions.traduire.texte' },
  { icone: 'fa-solid fa-play', titre: 'vidafrica.decouverte.fonctions.decouvrir.titre', texte: 'vidafrica.decouverte.fonctions.decouvrir.texte' },
  { icone: 'fa-solid fa-thumbs-up', titre: 'vidafrica.decouverte.fonctions.aimer.titre', texte: 'vidafrica.decouverte.fonctions.aimer.texte' }]

const OUTILS = ['vidafrica.decouverte.outils.lecteur', 'vidafrica.decouverte.outils.sous_titrage', 'vidafrica.decouverte.outils.reactions']
</script>
