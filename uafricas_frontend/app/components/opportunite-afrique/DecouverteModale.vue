<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Afripulse"
    :sous-titre="t('opportunite.decouverte.sous_titre')"
    icone="fa-solid fa-earth-africa"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="opportunite.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque>
            <strong class="font-bold text-af-encre">Afripulse</strong>
          </template>
          <template #actions>
            <strong class="font-bold text-af-encre">{{ t('opportunite.decouverte.intro_actions') }}</strong>
          </template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('opportunite.decouverte.ce_que_vous_pouvez') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.titre"
                class="flex gap-3 rounded-[10px] border border-af-bordure p-4"
              >
                <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-vert" />
                <div class="min-w-0">
                  <p class="text-[14px]/[1.4] font-bold">{{ t(item.titre) }}</p>
                  <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ t(item.texte) }}</p>
                </div>
              </div>
            </div>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('opportunite.decouverte.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('opportunite.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('opportunite.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Afripulse ? » : portée sur `AfricansModaleDecouverte`, comme
 * Codimoi. Le texte est repris mot pour mot de l'ancienne modale : c'est
 * l'habillage qui change, pas le propos.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Clés i18n, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-location-dot', titre: 'opportunite.decouverte.promotion_titre', texte: 'opportunite.decouverte.promotion_texte' },
  { icone: 'fa-solid fa-plane', titre: 'opportunite.decouverte.tourisme_titre', texte: 'opportunite.decouverte.tourisme_texte' },
  { icone: 'fa-solid fa-utensils', titre: 'opportunite.decouverte.saveurs_titre', texte: 'opportunite.decouverte.saveurs_texte' },
  { icone: 'fa-solid fa-briefcase', titre: 'opportunite.decouverte.economie_titre', texte: 'opportunite.decouverte.economie_texte' }]

const OUTILS = ['opportunite.decouverte.outil_cartographie', 'opportunite.decouverte.outil_galeries', 'opportunite.decouverte.outil_avis', 'opportunite.decouverte.outil_repertoire']
</script>
