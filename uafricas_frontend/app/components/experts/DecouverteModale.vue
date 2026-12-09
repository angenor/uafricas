<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Diapertise"
    :sous-titre="t('experts.commun.sous_titre')"
    icone="fa-solid fa-user-tie"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t scope="global" keypath="experts.decouverte.intro" tag="span">
            <template #marque><strong class="font-bold text-af-encre">Diapertise</strong></template>
            <template #visibles><strong class="font-bold text-af-encre">{{ t('experts.decouverte.intro_visibles') }}</strong></template>
          </i18n-t>
        </p>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('experts.decouverte.ce_que_vous_pouvez') }}</h3>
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('experts.decouverte.outils_titre') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('experts.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('experts.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Diapertise ? » : contenu repris à l'identique de
 * `PresentationModal.vue`, porté sur la modale à étapes commune aux modules.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()
const { t } = useI18n()

const FONCTIONNALITES = [
  { icone: 'fa-solid fa-users', titre: 'experts.decouverte.fonctionnalites.repertoire.titre', texte: 'experts.decouverte.fonctionnalites.repertoire.texte' },
  { icone: 'fa-solid fa-magnifying-glass', titre: 'experts.decouverte.fonctionnalites.recherche.titre', texte: 'experts.decouverte.fonctionnalites.recherche.texte' },
  { icone: 'fa-solid fa-envelope', titre: 'experts.decouverte.fonctionnalites.contact.titre', texte: 'experts.decouverte.fonctionnalites.contact.texte' },
  { icone: 'fa-solid fa-user-plus', titre: 'experts.decouverte.fonctionnalites.proposer.titre', texte: 'experts.decouverte.fonctionnalites.proposer.texte' }]

const OUTILS = [
  'experts.decouverte.outils.base',
  'experts.decouverte.outils.multicritere',
  'experts.decouverte.outils.fiches',
  'experts.decouverte.outils.candidature',
  'experts.decouverte.outils.notation']
</script>
