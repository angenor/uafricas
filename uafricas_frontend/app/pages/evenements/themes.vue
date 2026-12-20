<script setup lang="ts">
import { normaliserRecherche } from '~/utils/rechercheTexte'

/**
 * Les thèmes d'Africalive et leurs idées de vidéos (document « Africalive :
 * thèmes et actions »). Chaque thème mène aux trois formulaires, déjà remplis.
 */
definePageMeta({ layout: false })

const { t, locale } = useI18n()
const { themes, chargerSujets } = useThemesAfricalive()

const { data: sujets } = await useAsyncData('sujets-africalive', chargerSujets, {
  watch: [locale],
  default: () => ({}),
})

useHead({
  title: () => `${t('themes.page.titre')} - Africalive`,
  meta: [{ name: 'description', content: () => t('themes.page.intro') }],
})

const recherche = ref('')

/** Un thème trouvé par son nom montre tous ses sujets, sinon les seuls qui répondent. */
const resultats = computed(() => {
  const terme = normaliserRecherche(recherche.value.trim())
  return themes.value
    .map((theme) => {
      const tous = sujets.value[theme.id] ?? []
      if (!terme || normaliserRecherche(theme.nom).includes(terme)) return { ...theme, sujets: tous }
      return { ...theme, sujets: tous.filter(s => normaliserRecherche(s).includes(terme)) }
    })
    .filter(theme => theme.sujets.length)
})

const ouverts = ref<string[]>([])
const estOuvert = (id: string) => Boolean(recherche.value.trim()) || ouverts.value.includes(id)
const basculer = (id: string) => {
  ouverts.value = ouverts.value.includes(id) ? ouverts.value.filter(o => o !== id) : [...ouverts.value, id]
}
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <template #bandeau>
      <AfricansBandeauModule titre="Africalive" :sous-titre="t('themes.page.titre')" image="/images/even1.png" />
    </template>

    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Africalive', vers: '/evenements/liste' }, { libelle: t('themes.page.titre') }]">
        <template #centre><AfricaliveVolets /></template>
      </AfricansFilAriane>
    </template>

    <div class="flex flex-col gap-6">
      <div class="flex max-w-[70ch] flex-col gap-3 text-[16px]/[1.6] text-af-corps">
        <p>{{ t('themes.page.intro') }}</p>
        <p>{{ t('themes.page.conseil') }}</p>
      </div>

      <AfricansChamp v-model="recherche" :libelle="t('themes.page.recherche')" icone="fa-solid fa-magnifying-glass" />
      <p class="text-[14px]/[1.4] text-af-atone tabular-nums" aria-live="polite">{{ t('themes.page.nombre', resultats.length) }}</p>

      <ul v-if="resultats.length" class="divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface">
        <li v-for="theme in resultats" :key="theme.id">
          <h2 class="text-[17px]/[1.4]">
            <button
              type="button"
              class="flex w-full items-center gap-3 px-4 py-3.5 text-start hover:bg-af-chocolat/[0.07] focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-af-chocolat"
              :aria-expanded="estOuvert(theme.id)"
              :aria-controls="`theme-${theme.id}`"
              @click="basculer(theme.id)"
            >
              <span class="min-w-0 flex-1">{{ theme.nom }}</span>
              <span class="font-af text-[13px] font-normal text-af-atone tabular-nums">{{ theme.sujets.length }}</span>
              <font-awesome-icon
                icon="fa-solid fa-chevron-down"
                class="size-3.5 shrink-0 text-af-chocolat transition-transform duration-200 ease-out motion-reduce:transition-none"
                :class="estOuvert(theme.id) && 'rotate-180'"
              />
            </button>
          </h2>
          <!-- v-show : les sujets restent lisibles par les moteurs et par Cmd+F. -->
          <div v-show="estOuvert(theme.id)" :id="`theme-${theme.id}`" class="px-4 pb-5">
            <ul class="list-disc space-y-1.5 ps-5 text-[15px]/[1.5] text-af-corps marker:text-af-chocolat">
              <li v-for="sujet in theme.sujets" :key="sujet">{{ sujet }}</li>
            </ul>
            <div class="mt-4 flex flex-wrap gap-3">
              <AfricansBouton icone="fa-solid fa-video" :vers="`/evenements/videos?publier=1&theme=${theme.id}`">
                {{ t('africalive.videos.publier') }}
              </AfricansBouton>
              <AfricansBouton variante="secondaire" icone="fa-solid fa-plus" :vers="`/africantives?publier=1&theme=${theme.id}`">
                {{ t('africantives.liste.publier') }}
              </AfricansBouton>
              <AfricansBouton variante="secondaire" icone="fa-solid fa-calendar-plus" :vers="`/evenements/liste?proposer=1&theme=${theme.id}`">
                {{ t('evenements.filtres.proposer') }}
              </AfricansBouton>
            </div>
          </div>
        </li>
      </ul>
      <p v-else class="rounded-lg border border-af-bordure bg-af-surface p-8 text-center text-af-corps">{{ t('themes.page.aucun') }}</p>
    </div>
  </NuxtLayout>
</template>
