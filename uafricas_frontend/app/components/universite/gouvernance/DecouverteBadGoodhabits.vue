<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="BadGoodhabits"
    :sous-titre="t('universite.gouvernance.decouverte.badhabits.sous_titre')"
    icone="fa-solid fa-triangle-exclamation"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t scope="global" keypath="universite.gouvernance.decouverte.badhabits.intro" tag="span">
            <template #marque><strong class="font-bold text-af-encre">BadGoodhabits</strong></template>
            <template #bonnes><strong class="font-bold text-af-encre">{{ t('universite.gouvernance.decouverte.badhabits.intro_bonnes') }}</strong></template>
            <template #nuit><strong class="font-bold text-af-encre">{{ t('universite.gouvernance.decouverte.badhabits.intro_nuit') }}</strong></template>
          </i18n-t>
        </p>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('universite.gouvernance.decouverte.commun.faire') }}</h3>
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
            {{ t('universite.gouvernance.decouverte.badhabits.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/** « C'est quoi BadGoodhabits ? » : contenu repris de la modale inline. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Les constantes portent des CLÉS de traduction, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-flag', titre: 'universite.gouvernance.decouverte.badhabits.fonctions.signaler.titre', texte: 'universite.gouvernance.decouverte.badhabits.fonctions.signaler.texte' },
  { icone: 'fa-solid fa-thumbs-up', titre: 'universite.gouvernance.decouverte.badhabits.fonctions.valoriser.titre', texte: 'universite.gouvernance.decouverte.badhabits.fonctions.valoriser.texte' },
  { icone: 'fa-solid fa-share-nodes', titre: 'universite.gouvernance.decouverte.badhabits.fonctions.partager.titre', texte: 'universite.gouvernance.decouverte.badhabits.fonctions.partager.texte' },
  { icone: 'fa-solid fa-book-open', titre: 'universite.gouvernance.decouverte.badhabits.fonctions.capitaliser.titre', texte: 'universite.gouvernance.decouverte.badhabits.fonctions.capitaliser.texte' }]

const OUTILS = [
  'universite.gouvernance.decouverte.badhabits.outils.signalements',
  'universite.gouvernance.decouverte.badhabits.outils.photos',
  'universite.gouvernance.decouverte.badhabits.outils.gravite',
  'universite.gouvernance.decouverte.badhabits.outils.partage']
</script>
