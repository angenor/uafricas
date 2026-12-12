<script setup lang="ts">
/**
 * Annonce d'un partenaire, telle qu'elle paraît dans le fil : toujours marquée
 * « Sponsorisé », le lien s'ouvre dans un nouvel onglet. `apercu` coupe le
 * comptage des clics (espace partenaire, back-office).
 */
import { usePartenariat } from '~/composables/usePartenariat'

const props = defineProps<{
  publicite: {
    id: string
    titre: string
    texte: string
    image_url: string | null
    lien_url: string
    libelle_bouton: string
    organisation: string
    logo_url?: string | null
  }
  apercu?: boolean
}>()

const { noterClic } = usePartenariat()
const domaine = computed(() => {
  try { return new URL(props.publicite.lien_url).hostname.replace(/^www\./, '') }
  catch { return props.publicite.lien_url }
})
const cliquer = () => {
  if (!props.apercu) noterClic(props.publicite.id)
}
</script>

<template>
  <article class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-label="`Annonce de ${publicite.organisation}`">
    <header class="flex items-center gap-3 px-5 pt-4 pb-3">
      <img
        v-if="publicite.logo_url"
        :src="publicite.logo_url"
        alt=""
        class="size-10 shrink-0 rounded-full border border-af-bordure bg-af-surface object-contain p-1"
      />
      <span v-else class="grid size-10 shrink-0 place-items-center rounded-full bg-af-fond text-[16px] text-af-chocolat">
        {{ publicite.organisation.charAt(0) }}
      </span>
      <div class="min-w-0">
        <p class="truncate text-[15px]/[1.3] font-semibold text-af-encre">{{ publicite.organisation }}</p>
        <p class="text-[12px]/[1.3] text-af-atone">Sponsorisé · partenaire d’AfricanS</p>
      </div>
    </header>

    <div class="flex flex-col gap-2 px-5 pb-4">
      <h3 class="text-[18px]/[1.3] text-af-encre">{{ publicite.titre }}</h3>
      <p class="text-[15px]/[1.5] whitespace-pre-line text-af-corps">{{ publicite.texte }}</p>
    </div>

    <img
      v-if="publicite.image_url"
      :src="publicite.image_url"
      alt=""
      class="aspect-[1.91/1] w-full border-y border-af-bordure object-cover"
      loading="lazy"
    />

    <footer class="flex items-center justify-between gap-3 px-5 py-3">
      <span class="min-w-0 truncate text-[13px]/[1.3] text-af-atone">{{ domaine }}</span>
      <a
        :href="publicite.lien_url"
        target="_blank"
        rel="noopener noreferrer sponsored"
        class="inline-flex shrink-0 items-center gap-2 rounded border border-af-encre px-4 py-2 text-[14px]/[1.2] font-semibold text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre hover:text-af-surface"
        @click="cliquer"
      >
        {{ publicite.libelle_bouton }}
        <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="size-3" />
      </a>
    </footer>
  </article>
</template>
