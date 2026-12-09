<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Africa-culture"
    :sous-titre="t('culture.decouverte.sous_titre')"
    icone="fa-solid fa-masks-theater"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="culture.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #marque>
            <strong class="font-bold text-af-encre">Africa-culture</strong>
          </template>
          <template #mission>
            <strong class="font-bold text-af-encre">{{ t('culture.decouverte.intro_mission') }}</strong>
          </template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-3">
          <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('culture.decouverte.ce_que_vous_pouvez') }}</h3>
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

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('culture.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('culture.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Africa-culture ? » : le contenu est repris mot pour mot de la
 * modale qui vivait en ligne dans la page, redécoupé en trois écrans pour
 * entrer dans le composant partagé.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Clés i18n, traduites à l'affichage.
const FONCTIONNALITES = [
  {
    icone: 'fa-solid fa-masks-theater',
    titre: 'culture.decouverte.valeurs_titre',
    texte: 'culture.decouverte.valeurs_texte',
  },
  {
    icone: 'fa-solid fa-user-graduate',
    titre: 'culture.decouverte.expertise_titre',
    texte: 'culture.decouverte.expertise_texte',
  },
  {
    icone: 'fa-solid fa-earth-africa',
    titre: 'culture.decouverte.opportunites_titre',
    texte: 'culture.decouverte.opportunites_texte',
  },
  {
    icone: 'fa-solid fa-right-left',
    titre: 'culture.decouverte.echanges_titre',
    texte: 'culture.decouverte.echanges_texte',
  }]
</script>
