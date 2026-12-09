<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Muniversa"
    :sous-titre="t('universite.decouverte.sous_titre')"
    icone="fa-solid fa-graduation-cap"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="universite.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #nom><strong class="font-bold text-af-encre">Muniversa</strong></template>
          <template #formations><strong class="font-bold text-af-encre">{{ t('universite.decouverte.formations_masse') }}</strong></template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('universite.decouverte.vision_titre') }}</h3>
            <p class="text-[14px]/[1.4] text-af-corps">
              {{ t('universite.decouverte.vision_texte') }}
            </p>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('universite.decouverte.valeurs_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="v in VALEURS" :key="v">{{ t(`universite.decouverte.valeurs.${v}`) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('universite.decouverte.impact_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('universite.decouverte.impact_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Muniversa ? ».
 *
 * Elle réunit DEUX surcouches qui coexistaient : l'ancienne modale de
 * présentation et la modale « À propos » ouverte depuis une carte de la page.
 * Les deux disaient la même chose : mission, vision, valeurs, impact, à deux
 * endroits différents.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Clés des valeurs (libellés traduits à l'affichage)
const VALEURS = ['excellence', 'accessibilite', 'innovation', 'collaboration', 'durable', 'integrite']
</script>
