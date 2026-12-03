<script setup lang="ts">
/**
 * La fiche d'un personnage du répertoire, ouverte en le touchant dans la
 * scène (FR-010). Elle ne raconte pas le conte : elle dit qui il est dans la
 * tradition. Échap ferme et rend le focus (géré par la modale).
 */
import type { PersonnageAPI } from '~/composables/useContes'
import { urlConte } from '~/composables/useContes'

const ouvert = defineModel<boolean>({ required: true })
defineProps<{ personnage: PersonnageAPI | null }>()
</script>

<template>
  <AfricansModale
    v-model="ouvert"
    :titre="personnage?.nom ?? ''"
    :sous-titre="personnage?.nom_langue ? `${personnage.nom_langue}${personnage.langue ? ` (${personnage.langue})` : ''}` : undefined"
    ton="chocolat"
    icone="fa-solid fa-feather"
  >
    <div v-if="personnage" class="flex gap-5">
      <div v-if="personnage.silhouette_url" class="grid w-28 shrink-0 place-items-center rounded bg-af-fond p-3">
        <img :src="urlConte(personnage.silhouette_url) ?? ''" alt="" class="max-h-32 w-full object-contain">
      </div>
      <dl class="flex flex-col gap-3 text-[15px]/[1.5]">
        <div>
          <dt class="text-[12px] font-semibold tracking-[0.08em] text-af-atone uppercase">Son trait</dt>
          <dd class="text-af-chocolat">{{ personnage.trait }}</dd>
        </div>
        <div>
          <dt class="text-[12px] font-semibold tracking-[0.08em] text-af-atone uppercase">Ce qu'il représente</dt>
          <dd class="text-af-corps">{{ personnage.symbolique }}</dd>
        </div>
        <div v-if="personnage.tradition">
          <dt class="text-[12px] font-semibold tracking-[0.08em] text-af-atone uppercase">Tradition</dt>
          <dd class="text-af-corps">{{ personnage.tradition }}</dd>
        </div>
      </dl>
    </div>
  </AfricansModale>
</template>
