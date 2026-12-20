<template>
  <div>
    <p v-if="lignes.length === 0" class="px-5 py-8 text-center text-[14px]/[1.5] text-af-corps">
      <slot name="vide">{{ $t('jeu.tableau_classement.vide') }}</slot>
    </p>

    <ol v-else class="divide-y divide-af-bordure">
      <li
        v-for="ligne in lignes"
        :key="ligne.utilisateur_id"
        class="flex items-center gap-3 px-5 py-3 sm:gap-4"
        :class="ligne.utilisateur_id === moiId && 'border-l-4 border-af-orange bg-af-orange/10'"
      >
        <!-- Médaille pour le podium, rang simple ensuite. -->
        <span
          class="grid size-8 shrink-0 place-items-center rounded-full text-[14px] font-bold tabular-nums"
          :class="MEDAILLES[ligne.rang] ?? 'text-af-atone'"
        >{{ ligne.rang }}</span>

        <AfricansAvatar
          :nom="`${ligne.prenom} ${ligne.nom}`"
          :src="urlMedia(ligne.photo_url) ?? undefined"
          :taille="36"
          class="shrink-0"
        />

        <div class="min-w-0 flex-1">
          <NuxtLink
            :to="`/profil/${ligne.utilisateur_id}`"
            class="flex min-w-0 items-center gap-1.5 text-[15px]/[1.4] font-bold text-af-encre hover:text-af-chocolat"
          >
            <span class="truncate">{{ ligne.prenom }} {{ ligne.nom }}</span>
            <AfricansPointIdentification :membre="ligne.utilisateur_id" />
            <span v-if="ligne.utilisateur_id === moiId" class="font-normal text-af-chocolat">{{ $t('jeu.tableau_classement.vous') }}</span>
          </NuxtLink>
          <p class="truncate text-[13px]/[1.4] text-af-atone">
            <template v-if="ligne.pays">{{ ligne.pays }}</template>
            <template v-if="ligne.pays && ligne.niveau_libelle"> · </template>
            <template v-if="ligne.niveau_libelle">{{ ligne.niveau_libelle }}</template>
          </p>
        </div>

        <span class="shrink-0 text-[16px]/[1.4] font-bold tabular-nums text-af-encre">{{ formaterNombre(ligne.score) }}</span>
      </li>
    </ol>
  </div>
</template>

<script setup lang="ts">
import type { LigneClassementAPI } from '~/composables/useChampionship'

const MEDAILLES: Record<number, string> = {
  1: 'bg-af-or text-[#3a2200]',
  2: 'bg-[#c9ced6] text-af-encre',
  3: 'bg-[#d08a54] text-white',
}

/**
 * Un classement de membres. Il ne montre que ce que le classement a le droit
 * de montrer : nom, pays, statut, score.
 */
defineProps<{
  lignes: LigneClassementAPI[]
  /** Identifiant du membre connecté : sa ligne est mise en évidence. */
  moiId?: string | null
}>()
const { formaterNombre } = useFormatLocale()
</script>
