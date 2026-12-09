<template>
  <AfricansModaleDecouverte
    :model-value="modelValue"
    :titre="t('jeu.decouverte.titre')"
    :sous-titre="t('jeu.decouverte.sous_titre')"
    icone="fa-solid fa-gamepad"
    :nombre-etapes="3"
    @update:model-value="$emit('update:modelValue', $event)"
  >
    <template #default="{ etape }">
      <!-- Hauteur plancher : la modale ne change pas de taille d'un écran à l'autre. -->
      <div class="min-h-[220px]">
        <i18n-t scope="global" v-if="etape === 0" keypath="jeu.decouverte.intro" tag="p" class="text-[14px]/[1.5] text-af-corps">
          <template #activites><strong class="font-bold text-af-encre">{{ t('jeu.decouverte.activites') }}</strong></template>
          <template #epreuves><strong class="font-bold text-af-encre">{{ t('jeu.decouverte.epreuves') }}</strong></template>
        </i18n-t>

        <div v-else-if="etape === 1" class="grid gap-3 sm:grid-cols-2">
          <div
            v-for="item in FACONS_DE_JOUER"
            :key="item.titre"
            class="flex gap-3 rounded-[10px] border border-af-bordure p-4"
          >
            <font-awesome-icon :icon="item.icone" class="mt-0.5 size-6 shrink-0 text-af-chocolat" />
            <div class="min-w-0">
              <p class="text-[14px]/[1.4] font-bold">{{ item.titre }}</p>
              <p class="mt-1 text-[12px]/[1.4] text-af-corps">{{ item.texte }}</p>
            </div>
          </div>
        </div>

        <div v-else class="flex flex-col gap-3">
          <h3 class="flex items-center gap-3 text-[17px]/[1.4] font-bold text-af-vert">
            <font-awesome-icon icon="fa-solid fa-trophy" class="size-6" />
            {{ t('jeu.decouverte.rapporte_titre') }}
          </h3>
          <i18n-t scope="global" keypath="jeu.decouverte.rapporte" tag="p" class="text-[14px]/[1.5] text-af-corps">
            <template #score><strong class="font-bold text-af-encre">{{ t('jeu.decouverte.score_jeu') }}</strong></template>
          </i18n-t>
          <p class="text-[13px]/[1.5] text-af-atone">
            {{ t('jeu.decouverte.pas_engagement') }}
          </p>
        </div>
      </div>
    </template>
  </AfricansModaleDecouverte>
</template>

<script setup lang="ts">
defineProps<{ modelValue: boolean }>()
defineEmits<{ 'update:modelValue': [boolean] }>()

const { t } = useI18n()

const FACONS_DE_JOUER = computed(() => [
  { titre: t('jeu.decouverte.facons.partie.titre'), texte: t('jeu.decouverte.facons.partie.texte'), icone: 'fa-solid fa-play' },
  { titre: t('jeu.decouverte.facons.defis.titre'), texte: t('jeu.decouverte.facons.defis.texte'), icone: 'fa-solid fa-bolt' },
  { titre: t('jeu.decouverte.facons.duels.titre'), texte: t('jeu.decouverte.facons.duels.texte'), icone: 'fa-solid fa-hand-fist' },
  { titre: t('jeu.decouverte.facons.championship.titre'), texte: t('jeu.decouverte.facons.championship.texte'), icone: 'fa-solid fa-earth-africa' },
])
</script>
