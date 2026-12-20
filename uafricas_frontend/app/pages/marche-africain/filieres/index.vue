<script setup lang="ts">
/**
 * Toutes les filières d'AfroZmarket : d'abord celles qui ont une page
 * illustrée, puis les autres rangées par famille, chacune avec le nombre de
 * pays qui la produisent et de pays qui l'achètent en Afrique.
 */
import { useZlecaf, FAMILLES_FILIERE, ICONES_FAMILLE, type FiliereAPI } from '~/composables/useZlecaf'

definePageMeta({ layout: false })

const { listerFilieres } = useZlecaf()
const { data, status } = await useAsyncData('zlecaf-filieres', () => listerFilieres())
const filieres = computed<FiliereAPI[]>(() => data.value ?? [])

useHead({ title: 'Les filières : qui produit quoi, qui achète quoi | AfroZmarket' })
useApercuSocial(() => ({
  titre: 'Les filières du commerce africain',
  description: 'Pour chaque produit, les pays d’Afrique qui le produisent et ceux qui l’achètent. AfroZmarket, le marché de la ZLECAf.',
}))

const recherche = ref('')
const normaliser = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const filtrees = computed(() => {
  const q = normaliser(recherche.value.trim())
  return q ? filieres.value.filter(f => normaliser(f.nom).includes(q)) : filieres.value
})
const illustrees = computed(() =>
  SLUGS_ILLUSTRES
    .map(s => filtrees.value.find(f => f.slug === s))
    .filter((f): f is FiliereAPI => Boolean(f)),
)
const parFamille = computed(() => {
  const groupes: Record<string, FiliereAPI[]> = {}
  for (const f of filtrees.value) (groupes[f.famille] ??= []).push(f)
  return Object.entries(FAMILLES_FILIERE)
    .filter(([cle]) => groupes[cle]?.length)
    .map(([cle, libelle]) => ({ cle, libelle, filieres: groupes[cle]! }))
})
const resume = (f: FiliereAPI) => [
  f.nb_pays ? `produite dans ${f.nb_pays} pays` : null,
  f.nb_importateurs ? `achetée par ${f.nb_importateurs} pays` : null,
].filter(Boolean).join(' · ')
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'AfroZmarket', vers: '/marche-africain' }, { libelle: 'Filières' }]" />
    </template>

    <div class="flex flex-col gap-8">
      <header class="flex flex-col gap-3">
        <h1 class="text-[28px]/[1.2] text-af-encre">Les filières</h1>
        <p class="max-w-prose text-[16px]/[1.5] text-af-corps">
          Pour chaque produit, les pays d’Afrique qui le produisent, ceux qui l’achètent à leurs voisins,
          et les organisations qui le travaillent.
        </p>
        <label class="relative max-w-md">
          <span class="sr-only">Chercher une filière</span>
          <font-awesome-icon icon="fa-solid fa-magnifying-glass" class="pointer-events-none absolute start-4 top-1/2 -translate-y-1/2 text-af-atone" />
          <input
            v-model="recherche"
            type="search"
            placeholder="Cacao, ciment, médicaments…"
            class="h-11 w-full rounded border border-af-bordure bg-af-surface ps-11 pe-4 text-[16px]/[1.4] text-af-encre focus:outline-2 focus:outline-af-chocolat"
          />
        </label>
      </header>

      <div v-if="status === 'pending'" class="grid grid-cols-2 gap-3 lg:grid-cols-3">
        <div v-for="n in 6" :key="n" class="h-40 animate-pulse rounded-lg bg-af-bordure" />
      </div>

      <template v-else>
        <section v-if="illustrees.length" aria-labelledby="titre-illustrees" class="flex flex-col gap-3">
          <h2 id="titre-illustrees" class="text-[20px]/[1.3] text-af-encre">Les plus échangées</h2>
          <ul class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
            <li v-for="f in illustrees" :key="f.slug">
              <NuxtLink
                :to="`/marche-africain/filieres/${f.slug}`"
                class="flex h-full flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface transition hover:border-af-chocolat"
              >
                <img
                  :src="photoFiliere(f.slug)!.url"
                  :alt="photoFiliere(f.slug)!.sujet_fr"
                  class="aspect-[16/9] w-full object-cover"
                  loading="lazy"
                />
                <span class="flex flex-col gap-0.5 p-3">
                  <span class="text-[16px]/[1.3] font-semibold text-af-encre">{{ f.nom }}</span>
                  <span class="text-[13px]/[1.4] text-af-atone">{{ resume(f) }}</span>
                </span>
              </NuxtLink>
            </li>
          </ul>
        </section>

        <section v-for="g in parFamille" :key="g.cle" :aria-labelledby="`famille-${g.cle}`" class="flex flex-col gap-3">
          <h2 :id="`famille-${g.cle}`" class="flex items-center gap-2 text-[20px]/[1.3] text-af-encre">
            <font-awesome-icon :icon="ICONES_FAMILLE[g.cle] ?? 'fa-solid fa-box'" class="text-[16px] text-af-chocolat" />
            {{ g.libelle }}
          </h2>
          <ul class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
            <li v-for="f in g.filieres" :key="f.slug">
              <NuxtLink
                :to="`/marche-africain/filieres/${f.slug}`"
                class="flex h-full flex-col gap-0.5 rounded border border-af-bordure bg-af-surface p-3 transition hover:border-af-chocolat"
              >
                <span class="text-[15px]/[1.3] font-semibold text-af-encre">{{ f.nom }}</span>
                <span class="text-[12px]/[1.4] text-af-atone">{{ resume(f) || 'Pas encore de données' }}</span>
              </NuxtLink>
            </li>
          </ul>
        </section>

        <p v-if="!filtrees.length" class="text-[14px]/[1.5] text-af-corps">Aucune filière ne porte ce nom.</p>
      </template>
    </div>

    <template #rail>
      <AfricansPanneau titre="AfroZmarket" icone="fa-solid fa-earth-africa">
        <div class="flex flex-col gap-3">
          <AfricansBouton variante="secondaire" icone="fa-solid fa-route" vers="/marche-africain/guichet">
            Vendre ou acheter
          </AfricansBouton>
          <AfricansBouton variante="secondaire" icone="fa-solid fa-map-location-dot" vers="/marche-africain">
            La carte des filières
          </AfricansBouton>
        </div>
      </AfricansPanneau>
    </template>
  </NuxtLayout>
</template>
