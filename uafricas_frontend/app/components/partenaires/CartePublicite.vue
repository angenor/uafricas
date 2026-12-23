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

const { t } = useI18n()
const { noterClic } = usePartenariat()
const pourquoi = ref(false)
/** Le monogramme de la maquette : les initiales des mots de plus de trois lettres. */
const initiales = computed(() => props.publicite.organisation.split(/\s+/).filter((m) => m.length > 3).slice(0, 2)
  .map((m) => m.replace(/^[^A-Za-zÀ-ÿ]*(?:l’|d’|l'|d')?/i, '')[0]).join('').toUpperCase() || props.publicite.organisation.charAt(0).toUpperCase())
const domaine = computed(() => {
  try { return new URL(props.publicite.lien_url).hostname.replace(/^www\./, '') }
  catch { return props.publicite.lien_url }
})
const cliquer = () => {
  if (!props.apercu) noterClic(props.publicite.id)
}
</script>

<template>
  <!-- Annonce d'un partenaire, à la manière de la maquette : monogramme,
       « Sponsorisé », « Pourquoi ? », accroche, bouton au trait, puis
       « Devenir partenaire ». -->
  <article class="rounded-lg border border-af-bordure bg-af-surface px-[22px] pt-[18px] pb-4" :aria-label="t('partenaires.carte.aria', { nom: publicite.organisation })">
    <header class="mb-3.5 flex items-center gap-3">
      <img
        v-if="publicite.logo_url"
        :src="publicite.logo_url"
        alt=""
        class="size-11 shrink-0 rounded border border-af-bordure bg-af-surface object-contain p-1"
      />
      <span v-else class="grid size-11 shrink-0 place-items-center rounded bg-af-encre font-af-titre text-[17px] text-af-surface" aria-hidden="true">{{ initiales }}</span>
      <p class="grid min-w-0 flex-1 leading-[1.3]">
        <b class="truncate text-[15px] font-bold text-af-encre">{{ publicite.organisation }}</b>
        <small class="text-[12px] text-af-atone"><b class="font-bold text-af-corps">{{ t('partenaires.carte.sponsorise') }}</b> · {{ t('partenaires.carte.partenaire') }}</small>
      </p>
      <button
        v-if="!apercu"
        type="button"
        class="min-h-[30px] shrink-0 rounded-full border px-2.5 text-[12px] font-semibold transition-colors duration-150 ease-out"
        :class="pourquoi ? 'border-af-encre text-af-encre' : 'border-af-bordure text-af-atone hover:border-af-encre hover:text-af-encre'"
        :aria-expanded="pourquoi"
        @click="pourquoi = !pourquoi"
      >
        {{ t('partenaires.carte.pourquoi') }}
      </button>
    </header>
    <p v-if="pourquoi" class="-mt-1 mb-3.5 rounded bg-af-fond px-3 py-2.5 text-[13px]/[1.5] text-af-corps">{{ t('partenaires.carte.raison') }}</p>

    <h3 class="mb-1.5 text-[26px]/[1.15] text-af-encre">{{ publicite.titre }}</h3>
    <p class="mb-3 max-w-[48ch] text-[16px]/[1.5] whitespace-pre-line text-af-corps">{{ publicite.texte }}</p>

    <img
      v-if="publicite.image_url"
      :src="publicite.image_url"
      alt=""
      class="mb-3 aspect-[1.91/1] w-full rounded object-cover"
      loading="lazy"
    />

    <footer class="flex flex-wrap items-center justify-between gap-2.5 border-t border-af-bordure pt-3.5">
      <a
        :href="publicite.lien_url"
        target="_blank"
        rel="noopener noreferrer sponsored"
        class="inline-flex min-h-10 items-center gap-2 rounded border border-af-encre px-[18px] text-[15px] font-bold text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre hover:text-af-surface"
        @click="cliquer"
      >
        {{ publicite.libelle_bouton }}
        <font-awesome-icon icon="fa-solid fa-arrow-up-right-from-square" class="size-3" aria-hidden="true" />
      </a>
      <span class="text-[12px] text-af-atone">
        {{ domaine }} ·
        <NuxtLink to="/devenir-partenaire" class="font-semibold text-af-chocolat hover:underline">{{ t('partenaires.carte.devenir') }}</NuxtLink>
      </span>
    </footer>
  </article>
</template>
