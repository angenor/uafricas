<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Africalive"
    :sous-titre="t('evenements.decouverte.sous_titre')"
    icone="fa-solid fa-calendar-days"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="evenements.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque><strong class="font-bold text-af-encre">Africalive</strong></template>
          <template #accent><strong class="font-bold text-af-encre">{{ t('evenements.decouverte.intro_accent') }}</strong></template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('evenements.decouverte.ce_que_vous_pouvez') }}</h3>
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('evenements.decouverte.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('evenements.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('evenements.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/** « C'est quoi Africalive ? » : contenu repris de `PresentationModal.vue`. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()
const { t } = useI18n()

// Clés i18n (traduites à l'affichage)
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-calendar-plus', titre: 'evenements.decouverte.fonctions.organiser_titre', texte: 'evenements.decouverte.fonctions.organiser_texte' },
  { icone: 'fa-solid fa-comments', titre: 'evenements.decouverte.fonctions.participer_titre', texte: 'evenements.decouverte.fonctions.participer_texte' },
  { icone: 'fa-solid fa-play', titre: 'evenements.decouverte.fonctions.revoir_titre', texte: 'evenements.decouverte.fonctions.revoir_texte' }]

const OUTILS = ['evenements.outils.visioconference', 'evenements.outils.streaming', 'evenements.outils.chat', 'evenements.outils.inscriptions']
</script>
