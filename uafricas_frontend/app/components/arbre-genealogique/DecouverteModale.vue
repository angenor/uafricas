<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Rootstree"
    :sous-titre="t('arbre.decouverte.sous_titre')"
    icone="fa-solid fa-sitemap"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t scope="global" keypath="arbre.decouverte.intro" tag="span">
            <template #marque><strong class="font-bold text-af-encre">Rootstree</strong></template>
            <template #memoire><strong class="font-bold text-af-encre">{{ t('arbre.decouverte.intro_memoire') }}</strong></template>
          </i18n-t>
        </p>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('arbre.decouverte.ce_que_vous_pouvez') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in FONCTIONNALITES"
                :key="item.titre"
                class="flex gap-3 rounded-[10px] border border-af-bordure p-4"
              >
                <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-vert" />
                <div class="min-w-0">
                  <p class="text-[14px]/[1.4] font-bold">{{ item.titre }}</p>
                  <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ item.texte }}</p>
                </div>
              </div>
            </div>
          </div>

          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('arbre.decouverte.outils') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ outil }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('arbre.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('arbre.decouverte.objectif') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Rootstree ? » : reprise à l'identique du contenu de
 * `PresentationModal.vue`, porté sur la modale à étapes commune aux modules.
 * Rien n'est ajouté : les trois fonctionnalités, les trois outils et l'objectif
 * sont ceux qui étaient déjà écrits.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

const FONCTIONNALITES = computed(() => [
  { icone: 'fa-solid fa-sitemap', titre: t('arbre.decouverte.fonctions.construire_titre'), texte: t('arbre.decouverte.fonctions.construire_texte') },
  { icone: 'fa-solid fa-image', titre: t('arbre.decouverte.fonctions.photos_titre'), texte: t('arbre.decouverte.fonctions.photos_texte') },
  { icone: 'fa-solid fa-user-check', titre: t('arbre.decouverte.fonctions.correspondances_titre'), texte: t('arbre.decouverte.fonctions.correspondances_texte') }])

const OUTILS = computed(() => [t('arbre.decouverte.outils_liste.interactif'), t('arbre.decouverte.outils_liste.photos'), t('arbre.decouverte.outils_liste.validation')])
</script>
