<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Africonnect"
    :sous-titre="t('amis.decouverte.sous_titre')"
    icone="fa-solid fa-users"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : sans elle, la modale change de taille d'un écran
           à l'autre et le bouton « Suivant » se dérobe sous le curseur. -->
      <div class="min-h-[240px]">
        <p v-if="etape === 0" class="text-[14px]/[1.4] text-af-corps">
          <i18n-t keypath="amis.decouverte.intro" scope="global">
            <template #marque><strong class="font-bold text-af-encre">Africonnect</strong></template>
            <template #retrouver><strong class="font-bold text-af-encre">{{ t('amis.decouverte.intro_retrouver') }}</strong></template>
          </i18n-t>
        </p>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('amis.decouverte.que_faire') }}</h3>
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('amis.decouverte.outils') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette v-for="outil in OUTILS" :key="outil">{{ t(outil) }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('amis.decouverte.objectif') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('amis.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Africonnect ? » : portée sur `AfricansModaleDecouverte`, comme
 * Codimoi. Le texte est repris mot pour mot de l'ancienne modale : c'est
 * l'habillage qui change, pas le propos.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()
const { t } = useI18n()

// Clés de traduction (module `amis`), traduites à l'affichage.

const FONCTIONNALITES = [
  { icone: 'fa-solid fa-magnifying-glass', titre: 'amis.decouverte.f_recherche_titre', texte: 'amis.decouverte.f_recherche_texte' },
  { icone: 'fa-solid fa-bullhorn', titre: 'amis.decouverte.f_avis_titre', texte: 'amis.decouverte.f_avis_texte' },
  { icone: 'fa-solid fa-handshake', titre: 'amis.decouverte.f_confiance_titre', texte: 'amis.decouverte.f_confiance_texte' },
  { icone: 'fa-solid fa-user-check', titre: 'amis.decouverte.f_valider_titre', texte: 'amis.decouverte.f_valider_texte' }]

const OUTILS = ['amis.decouverte.o_moteur', 'amis.decouverte.o_profils', 'amis.decouverte.o_notifications', 'amis.decouverte.o_validation']
</script>
