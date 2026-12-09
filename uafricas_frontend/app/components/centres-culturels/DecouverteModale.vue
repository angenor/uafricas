<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    titre="Africa-culture"
    :sous-titre="t('centres.decouverte.sous_titre')"
    icone="fa-solid fa-masks-theater"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <div class="min-h-[240px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="centres.decouverte.intro" tag="p" class="text-[14px]/[1.4] text-af-corps">
          <template #centres>
            <strong class="font-bold text-af-encre">{{ t('centres.decouverte.intro_centres') }}</strong>
          </template>
          <template #partout>
            <strong class="font-bold text-af-encre">{{ t('centres.decouverte.intro_partout') }}</strong>
          </template>
        </i18n-t>

        <div v-else-if="etape === 1" class="flex flex-col gap-6">
          <div class="flex flex-col gap-3">
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('centres.decouverte.ce_qu_un_centre_porte') }}</h3>
            <div class="grid gap-3 sm:grid-cols-2">
              <div
                v-for="item in ACTIVITES"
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
            <h3 class="text-[17px]/[1.4] font-bold text-af-chocolat">{{ t('centres.decouverte.deux_familles') }}</h3>
            <div class="flex flex-wrap gap-2">
              <AfricansEtiquette>Africans International</AfricansEtiquette>
              <AfricansEtiquette>{{ t('centres.familles.locaux') }}</AfricansEtiquette>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-seedling" class="size-6" />
            {{ t('centres.decouverte.objectif_titre') }}
          </h3>
          <p class="text-[14px]/[1.4] text-af-corps">
            {{ t('centres.decouverte.objectif_texte') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
/**
 * « C'est quoi Africa-culture ? »
 *
 * Cette modale N'EXISTAIT PAS : le bandeau de `/centres` affichait le lien
 * depuis le lot 3, sans aucun gestionnaire derrière, cliquer ne faisait rien.
 * Le contenu est repris de la description que porte le cadre Africa-culture du
 * Figma, seul endroit où elle était écrite.
 */
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

// Clés i18n, traduites à l'affichage.
const ACTIVITES = [
  { icone: 'fa-solid fa-earth-africa', titre: 'centres.decouverte.rayonnement_titre', texte: 'centres.decouverte.rayonnement_texte' },
  { icone: 'fa-solid fa-users', titre: 'centres.decouverte.reseautage_titre', texte: 'centres.decouverte.reseautage_texte' },
  { icone: 'fa-solid fa-handshake', titre: 'centres.decouverte.alliances_titre', texte: 'centres.decouverte.alliances_texte' },
  { icone: 'fa-solid fa-masks-theater', titre: 'centres.decouverte.artistes_titre', texte: 'centres.decouverte.artistes_texte' },
  { icone: 'fa-solid fa-graduation-cap', titre: 'centres.decouverte.langues_titre', texte: 'centres.decouverte.langues_texte' },
  { icone: 'fa-solid fa-seedling', titre: 'centres.decouverte.pratiques_titre', texte: 'centres.decouverte.pratiques_texte' }]
</script>
