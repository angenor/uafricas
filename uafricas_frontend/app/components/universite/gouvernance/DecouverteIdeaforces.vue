<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Ideaforces"
    :sous-titre="t('universite.gouvernance.decouverte.ideaforces.sous_titre')"
    icone="fa-solid fa-lightbulb"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t scope="global" keypath="universite.gouvernance.decouverte.ideaforces.intro" tag="span">
            <template #marque><strong class="font-bold text-af-encre">Ideaforces</strong></template>
            <template #reponses><strong class="font-bold text-af-encre">{{ t('universite.gouvernance.decouverte.ideaforces.intro_reponses') }}</strong></template>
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
            {{ t('universite.gouvernance.decouverte.ideaforces.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/** « C'est quoi Ideaforces ? » : contenu repris de la modale inline de la page. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Les constantes portent des CLÉS de traduction, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-lightbulb', titre: 'universite.gouvernance.decouverte.ideaforces.fonctions.proposer.titre', texte: 'universite.gouvernance.decouverte.ideaforces.fonctions.proposer.texte' },
  { icone: 'fa-solid fa-layer-group', titre: 'universite.gouvernance.decouverte.ideaforces.fonctions.cibler.titre', texte: 'universite.gouvernance.decouverte.ideaforces.fonctions.cibler.texte' },
  { icone: 'fa-solid fa-magnifying-glass', titre: 'universite.gouvernance.decouverte.ideaforces.fonctions.explorer.titre', texte: 'universite.gouvernance.decouverte.ideaforces.fonctions.explorer.texte' },
  { icone: 'fa-solid fa-share-nodes', titre: 'universite.gouvernance.decouverte.ideaforces.fonctions.diffuser.titre', texte: 'universite.gouvernance.decouverte.ideaforces.fonctions.diffuser.texte' }]

const OUTILS = [
  'universite.gouvernance.decouverte.ideaforces.outils.structurees',
  'universite.gouvernance.decouverte.ideaforces.outils.categories',
  'universite.gouvernance.decouverte.ideaforces.outils.recherche',
  'universite.gouvernance.decouverte.ideaforces.outils.partage']
</script>
