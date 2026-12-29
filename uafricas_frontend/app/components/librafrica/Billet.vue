<script setup lang="ts">
/** L'annonce de la rencontre, telle qu'elle se prépare. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'
import type { ModeRencontre } from '~/composables/useRencontreLibrafrica'

const props = defineProps<{ titre: CarteLibrafrica, lieu: string, mode: ModeRencontre | '', debut: string | null, invites: string[], publics: string[] }>()
const { t } = useI18n()
const { quand } = useRencontreLibrafrica()
const auteur = computed(() => props.titre.auteurs ?? t('librafrica.seconde.auteur'))
const ROND = 'grid size-10 shrink-0 place-items-center rounded-full font-(family-name:--font-af-titre) text-[16px] not-italic'
</script>

<template>
  <article class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface">
    <div class="relative h-[150px] overflow-hidden bg-af-chocolat">
      <LibrafricaSilhouette v-if="titre.territoires[0]" :code="titre.territoires[0]" class="absolute -top-[18px] -end-2 size-[190px] text-af-sable" />
      <span class="absolute start-[18px] bottom-4 flex items-center gap-[7px] rounded-full bg-af-or py-2 ps-2.5 pe-[15px] font-semibold text-af-chocolat-fonce"><LibrafricaIcone nom="direct" class="size-[21px]" />{{ t(`librafrica.seconde.badge.${mode || 'rien'}`) }}</span>
    </div>
    <div class="px-[22px] pt-5 pb-[22px]">
      <small class="block text-[16px] wrap-anywhere text-af-atone">{{ t('librafrica.seconde.invite', { lieu: lieu.trim() || t('librafrica.seconde.votre_localite') }) }}</small>
      <h3 class="mt-0.5 mb-1.5 font-(family-name:--font-af-titre) text-[27px] leading-tight wrap-anywhere text-af-chocolat-fonce">{{ titre.titre_court ?? titre.titre }}</h3>
      <p class="font-semibold">{{ quand(debut) }}</p>
      <ul class="mt-4 grid gap-[9px]">
        <li class="flex items-center gap-[11px] leading-tight font-semibold"><i :class="ROND" class="bg-af-chocolat-fonce text-af-surface" aria-hidden="true">{{ initialesAuteur(auteur) }}</i><span class="min-w-0 wrap-anywhere">{{ auteur }}<small class="block text-[15px] font-normal text-af-atone">{{ t('librafrica.seconde.auteur') }}</small></span></li>
        <li v-for="n in invites.slice(0, 4)" :key="n" class="flex items-center gap-[11px] leading-tight font-semibold"><i :class="ROND" class="bg-af-or text-af-chocolat-fonce" aria-hidden="true">{{ initialesAuteur(n) }}</i><span class="min-w-0 wrap-anywhere">{{ n }}<small class="block text-[15px] font-normal text-af-atone">{{ t('librafrica.seconde.invite_nom') }}</small></span></li>
        <li v-if="invites.length > 4"><i :class="ROND" class="bg-af-or text-af-chocolat-fonce">+{{ invites.length - 4 }}</i></li>
      </ul>
      <p v-if="publics.length" class="mt-3.5 text-af-atone">{{ t('librafrica.seconde.pour', { qui: publics.map(p => t(`librafrica.activites.profil.${p}`).toLocaleLowerCase()).join(', ') }) }}</p>
      <LibrafricaTemps v-if="mode !== 'place'" class="mt-[18px] border-t border-af-bordure pt-4" />
    </div>
  </article>
</template>
