<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="AfroZMarket"
    :sous-titre="t('marche.decouverte.sous_titre')"
    icone="fa-solid fa-store"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="marche.presentation.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #nom><strong class="font-bold text-af-encre">AfroZMarket</strong></template>
          <template #actions><strong class="font-bold text-af-encre">{{ t('marche.presentation.intro_actions') }}</strong></template>
        </i18n-t>
        <p v-if="etape === 0" class="mt-3 text-[14px]/[1.4] text-af-corps">
          Le <strong class="font-bold text-af-encre">Z</strong> est celui de la ZLECAf, la Zone de
          libre-échange continentale africaine : à côté des annonces, AfroZMarket montre les
          filières de chaque pays et l'annuaire des acteurs qui font circuler les marchandises
          (autorités du commerce, chambres de commerce, normes, exportateurs, transporteurs,
          transitaires).
        </p>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('marche.presentation.ce_que_vous_pouvez_faire') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.cle"
                class="flex gap-3 rounded-lg border border-af-bordure p-4"
              >
                <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-vert" />
                <div class="min-w-0">
                  <p class="text-[14px]/[1.4] font-bold">{{ t(`marche.presentation.fonctionnalites.${item.cle}.titre`) }}</p>
                  <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ t(`marche.presentation.fonctionnalites.${item.cle}.texte`) }}</p>
                </div>
              </div>
            </div>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('marche.presentation.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(`marche.presentation.outils.${outil}`) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('marche.presentation.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('marche.presentation.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi AfroZMarket ? »
 *
 * Contenu repris de `PresentationModal.vue`, sous le nom que porte le menu :
 * **AfroZMarket**. Le texte disait « le Marché africain ».
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Clés sous `marche.presentation.fonctionnalites.<cle>.{titre,texte}`
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-store', cle: 'vendre' },
  { icone: 'fa-solid fa-right-left', cle: 'echanger' },
  { icone: 'fa-solid fa-hand-holding-heart', cle: 'donner' },
  { icone: 'fa-solid fa-handshake', cle: 'opportunites' },
]

// Clés sous `marche.presentation.outils.<cle>`
const OUTILS = ['marche_dedie', 'catalogue', 'messagerie']
</script>
