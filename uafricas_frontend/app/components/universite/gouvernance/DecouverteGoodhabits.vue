<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Goodhabits"
    :sous-titre="t('universite.gouvernance.decouverte.goodhabits.sous_titre')"
    icone="fa-solid fa-thumbs-up"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t scope="global" keypath="universite.gouvernance.decouverte.goodhabits.intro" tag="span">
            <template #marque><strong class="font-bold text-af-encre">Goodhabits</strong></template>
            <template #bonnes><strong class="font-bold text-af-encre">{{ t('universite.gouvernance.decouverte.goodhabits.intro_bonnes') }}</strong></template>
          </i18n-t>
        </p>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('universite.gouvernance.decouverte.commun.faire') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.titre"
                class="flex gap-3 rounded-lg border border-af-bordure p-4"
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('universite.gouvernance.decouverte.commun.outils') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('universite.gouvernance.decouverte.commun.notre_objectif') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('universite.gouvernance.decouverte.goodhabits.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/** « C'est quoi Goodhabits ? » : contenu repris de la modale inline. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Les constantes portent des CLÉS de traduction, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-thumbs-up', titre: 'universite.gouvernance.decouverte.goodhabits.fonctions.valoriser.titre', texte: 'universite.gouvernance.decouverte.goodhabits.fonctions.valoriser.texte' },
  { icone: 'fa-solid fa-share-nodes', titre: 'universite.gouvernance.decouverte.goodhabits.fonctions.partager.titre', texte: 'universite.gouvernance.decouverte.goodhabits.fonctions.partager.texte' },
  { icone: 'fa-solid fa-book-open', titre: 'universite.gouvernance.decouverte.goodhabits.fonctions.capitaliser.titre', texte: 'universite.gouvernance.decouverte.goodhabits.fonctions.capitaliser.texte' }]

const OUTILS = [
  'universite.gouvernance.decouverte.goodhabits.outils.photos',
  'universite.gouvernance.goodhabits.impact',
  'universite.gouvernance.decouverte.goodhabits.outils.partage']
</script>
