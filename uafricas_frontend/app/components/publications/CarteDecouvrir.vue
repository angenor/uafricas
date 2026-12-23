<script setup lang="ts">
/**
 * Carte « à découvrir » du fil : un site, un plat, une personnalité des fiches
 * pays, ou une Découverte de l'atelier. Marquée comme telle (ce n'est pas la
 * publication d'un membre) et toujours reliée à sa page.
 */
import type { ContenuFil } from '~/composables/useFilContenus'
import { CLE_REACTIONS_FIL } from '~/utils/reactionsFil'

const reactionsFil = inject(CLE_REACTIONS_FIL, null)

const props = defineProps<{ contenu: ContenuFil }>()

const { t } = useI18n()
// Dessin et teinte de la maquette ; les textes sous `accueil.decouvrir.<genre>`.
const GENRES: Record<ContenuFil['genre'], { icone: string, teinte: string }> = {
  site: { icone: 'decouvrir', teinte: '#DDEBDA' },
  plat: { icone: 'nid', teinte: '#FBE3D5' },
  personnalite: { icone: 'mentor', teinte: '#F8EBCB' },
  decouverte: { icone: 'atelier', teinte: '#DFE0EE' },
}
const genre = computed(() => GENRES[props.contenu.genre])
// Le crédit est saisi tantôt avec « Photo : », tantôt sans.
const creditPhoto = computed(() => {
  const c = props.contenu.credit_photo?.trim() ?? ''
  return /^photo\s*:/i.test(c) ? c : t('accueil.decouvrir.credit', { credit: c })
})
</script>

<template>
  <article class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-label="`${t(`accueil.decouvrir.${contenu.genre}.libelle`)} : ${contenu.titre}`">
    <header class="flex items-center gap-3 px-[18px] pt-[14px] pb-2.5">
      <span class="grid size-11 shrink-0 place-items-center rounded-full" :style="{ background: genre.teinte }">
        <FilIcone :nom="genre.icone" class="size-8" />
      </span>
      <div class="min-w-0">
        <p class="text-[14px]/[1.4] font-bold text-af-encre">{{ t(`accueil.decouvrir.${contenu.genre}.libelle`) }}</p>
        <p class="truncate text-[12px]/[1.3] text-af-atone">
          {{ t('accueil.decouvrir.sur') }}<template v-if="contenu.pays_nom"> · {{ contenu.pays_nom }}</template>
        </p>
      </div>
    </header>

    <NuxtLink :to="contenu.lien" class="group block">
      <img
        v-if="contenu.image_url"
        :src="contenu.image_url"
        alt=""
        loading="lazy"
        class="aspect-[16/10] w-full border-y border-af-bordure object-cover"
      />
      <p v-if="contenu.credit_photo" class="px-5 pt-1.5 text-[11px]/[1.4] text-af-atone">{{ creditPhoto }}</p>

      <div class="flex flex-col gap-2 px-5 pt-3 pb-4">
        <p role="heading" aria-level="3" class="text-[20px]/[1.35] font-bold text-af-encre group-hover:underline">{{ contenu.titre }}</p>
        <p v-if="contenu.resume" class="line-clamp-3 text-[15px]/[1.5] text-af-corps">{{ contenu.resume }}</p>
        <span class="mt-1 inline-flex items-center gap-2 text-[14px] font-semibold text-af-chocolat">
          {{ t(`accueil.decouvrir.${contenu.genre}.action`) }}
          <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-3" />
        </span>
      </div>
    </NuxtLink>
    <footer v-if="reactionsFil" class="flex flex-wrap items-center gap-x-6 gap-y-2 border-t border-af-bordure px-4 py-3">
      <FilReactionsCarte />
    </footer>
  </article>
</template>
