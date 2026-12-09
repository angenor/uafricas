<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Factcheck"
    :sous-titre="t('universite.gouvernance.decouverte.factcheck.sous_titre')"
    icone="fa-solid fa-scale-balanced"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t scope="global" keypath="universite.gouvernance.decouverte.factcheck.intro" tag="span">
            <template #marque><strong class="font-bold text-af-encre">Factcheck</strong></template>
            <template #ensemble><strong class="font-bold text-af-encre">{{ t('universite.gouvernance.decouverte.factcheck.intro_ensemble') }}</strong></template>
            <template #fiable><strong class="font-bold text-af-encre">{{ t('universite.gouvernance.decouverte.factcheck.intro_fiable') }}</strong></template>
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
            {{ t('universite.gouvernance.decouverte.factcheck.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/** « C'est quoi Factcheck ? » : contenu repris de la modale inline de la page. */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Les constantes portent des CLÉS de traduction, traduites à l'affichage.
const FONCTIONNALITES = [
  { icone: 'fa-solid fa-users', titre: 'universite.gouvernance.decouverte.factcheck.fonctions.verifier.titre', texte: 'universite.gouvernance.decouverte.factcheck.fonctions.verifier.texte' },
  { icone: 'fa-solid fa-link', titre: 'universite.gouvernance.decouverte.factcheck.fonctions.sources.titre', texte: 'universite.gouvernance.decouverte.factcheck.fonctions.sources.texte' },
  { icone: 'fa-solid fa-book-open', titre: 'universite.gouvernance.decouverte.factcheck.fonctions.publier.titre', texte: 'universite.gouvernance.decouverte.factcheck.fonctions.publier.texte' },
  { icone: 'fa-solid fa-flag', titre: 'universite.gouvernance.decouverte.factcheck.fonctions.reagir.titre', texte: 'universite.gouvernance.decouverte.factcheck.fonctions.reagir.texte' }]

const OUTILS = [
  'universite.gouvernance.decouverte.factcheck.outils.collaborative',
  'universite.gouvernance.decouverte.factcheck.outils.volets',
  'universite.gouvernance.decouverte.factcheck.outils.sources',
  'universite.gouvernance.decouverte.factcheck.outils.reactions']
</script>
