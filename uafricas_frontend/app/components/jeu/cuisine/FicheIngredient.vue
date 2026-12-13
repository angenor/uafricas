<template>
  <!-- La fiche d'un ingrédient (migration 65) : photo créditée, origine,
       noms africains, climat de culture, grands producteurs d'Afrique sur la
       carte, ce qu'il apporte, ses usages et les plats du jeu qui l'emploient.
       Servie dans une modale après le panier et sur sa propre page. -->
  <article class="flex flex-col gap-5">
    <figure v-if="fiche.photo_url" class="rounded-lg border border-af-bordure bg-af-surface p-2 shadow-sm">
      <img :src="fiche.photo_url" :alt="fiche.nom" class="aspect-[4/3] w-full rounded-sm object-cover">
      <figcaption v-if="fiche.credit_photo" class="mt-1.5 text-[12px] text-af-atone">
        Photo : {{ fiche.credit_photo }}
        <template v-if="fiche.source_photo_url">
          · <a :href="fiche.source_photo_url" target="_blank" rel="noopener noreferrer" class="underline underline-offset-2 hover:text-af-chocolat">Wikimedia Commons</a>
        </template>
      </figcaption>
    </figure>

    <header class="flex flex-col gap-1.5">
      <p v-if="fiche.nom_scientifique" class="text-[14px] text-af-atone italic">{{ fiche.nom_scientifique }}</p>
      <p class="inline-flex items-center gap-2 text-[14px] font-semibold text-af-encre">
        <span class="size-3 rounded-full" :class="PASTILLES_REGION[fiche.region]" aria-hidden="true" />
        Origine : {{ LIBELLES_REGION[fiche.region] }}
      </p>
      <p class="text-[16px]/[1.55] text-af-corps">{{ fiche.origine }}</p>
    </header>

    <section v-if="fiche.noms_locaux.length" :aria-labelledby="`${id}-noms`">
      <h3 :id="`${id}-noms`" class="mb-2 text-[18px] text-af-encre">Son nom en Afrique</h3>
      <ul class="flex flex-wrap gap-2" role="list">
        <li
          v-for="n in fiche.noms_locaux"
          :key="n"
          class="rounded-sm border border-af-bordure bg-af-surface px-2.5 py-1 text-[14px] text-af-corps"
        >
          {{ n }}
        </li>
      </ul>
    </section>

    <section v-if="fiche.climat" :aria-labelledby="`${id}-climat`">
      <h3 :id="`${id}-climat`" class="mb-1.5 text-[18px] text-af-encre">Où et comment il pousse</h3>
      <p class="text-[16px]/[1.55] text-af-corps">{{ fiche.climat }}</p>
    </section>

    <section v-if="producteurs.length" :aria-labelledby="`${id}-prod`" class="flex flex-col gap-2">
      <h3 :id="`${id}-prod`" class="text-[18px] text-af-encre">Grands producteurs en Afrique</h3>
      <ol class="flex flex-wrap gap-x-4 gap-y-1 text-[15px] text-af-corps" role="list">
        <li v-for="(iso, rang) in producteurs" :key="iso" class="inline-flex items-center gap-1.5">
          <span class="text-[13px] font-semibold text-af-atone tabular-nums">{{ rang + 1 }}.</span>
          <img :src="`/medias-jeu/drapeaux/${iso}.svg`" alt="" class="h-3 w-4.5 rounded-sm border border-af-bordure object-cover">
          {{ nomTerritoire(iso) }}
        </li>
      </ol>
      <div v-if="avecCarte" class="mx-auto w-full max-w-sm">
        <CommonCarteAfriqueValeurs
          :comptes="comptes"
          :selected-iso="null"
          :couleur="couleur"
          :est-cliquable="() => false"
          :libelle-bulle="(_v: number, iso: string) => (comptes[iso] ? 'Grand producteur' : '')"
          bulle-vide=""
        />
      </div>
      <p class="text-[12px] text-af-atone">D'après les statistiques de production de la FAO (FAOSTAT).</p>
    </section>

    <section v-if="fiche.proprietes" :aria-labelledby="`${id}-prop`">
      <h3 :id="`${id}-prop`" class="mb-1.5 text-[18px] text-af-encre">Ce qu'il apporte</h3>
      <p class="text-[16px]/[1.55] text-af-corps">{{ fiche.proprietes }}</p>
    </section>

    <section v-if="fiche.usages" :aria-labelledby="`${id}-usages`">
      <h3 :id="`${id}-usages`" class="mb-1.5 text-[18px] text-af-encre">Dans la cuisine africaine</h3>
      <p class="text-[16px]/[1.55] text-af-corps">{{ fiche.usages }}</p>
    </section>

    <section v-if="fiche.plats.length && avecPlats" :aria-labelledby="`${id}-plats`">
      <h3 :id="`${id}-plats`" class="mb-2 text-[18px] text-af-encre">À jouer dans « En cuisine »</h3>
      <ul class="flex flex-wrap gap-2" role="list">
        <li v-for="p in fiche.plats" :key="p.slug">
          <NuxtLink
            :to="`/activites/cuisine/${p.slug}`"
            class="inline-flex items-center gap-2 rounded border border-af-encre px-3 py-1.5 text-[14px] text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5"
          >
            <img v-if="p.pays_iso" :src="`/medias-jeu/drapeaux/${p.pays_iso}.svg`" alt="" class="h-3 w-4.5 rounded-sm object-cover">
            {{ p.titre }}
          </NuxtLink>
        </li>
      </ul>
    </section>

    <footer v-if="fiche.sources.length" class="border-t border-af-bordure pt-3 text-[12px] text-af-atone">
      Sources :
      <template v-for="(s, i) in fiche.sources" :key="s">
        <a :href="s" target="_blank" rel="noopener noreferrer" class="underline underline-offset-2 hover:text-af-chocolat">{{ libelleSource(s) }}</a><template v-if="i < fiche.sources.length - 1">, </template>
      </template>
    </footer>
  </article>
</template>

<script setup lang="ts">
import { LIBELLES_REGION, PASTILLES_REGION, type IngredientFicheAPI } from '~/composables/useCuisine'

const props = withDefaults(defineProps<{
  fiche: IngredientFicheAPI
  /** La carte des producteurs ; retirée dans la modale du marché, trop étroite. */
  avecCarte?: boolean
  /** Les liens vers les plats ; retirés quand on est déjà dans le plat. */
  avecPlats?: boolean
}>(), { avecCarte: true, avecPlats: true })

const id = useId()
const nomTerritoire = useNomTerritoire()

const producteurs = computed(() => props.fiche.producteurs.map(iso => iso.toLowerCase()))
const comptes = computed<Record<string, number>>(() =>
  Object.fromEntries(producteurs.value.map(iso => [iso, 1])))

/** Hex des jetons : la carte pose la couleur en attribut `fill`, où `var()` ne passe pas. */
const couleur = (_v: number, iso: string) => (comptes.value[iso] ? '#A74916' : '#DDD1BB')

const libelleSource = (url: string) => {
  if (url.includes('fao.org')) return 'FAOSTAT'
  if (url.includes('wikipedia.org')) return 'Wikipédia'
  try {
    return new URL(url).hostname.replace(/^www\./, '')
  }
  catch {
    return url
  }
}
</script>
