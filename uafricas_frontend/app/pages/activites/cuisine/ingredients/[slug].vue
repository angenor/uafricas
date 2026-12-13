<script setup lang="ts">
/**
 * La fiche d'un ingrédient d'« En cuisine » (migration 65) : photo créditée,
 * origine, climat, grands producteurs d'Afrique, apports, usages et plats.
 * Publique, rendue au serveur pour l'aperçu de partage.
 */
definePageMeta({ layout: false })

const route = useRoute()
const slug = computed(() => String(route.params.slug))
const { obtenirIngredient, listerIngredients } = useCuisine()

const { data: fiche, error } = await useAsyncData(`ingredient-${slug.value}`, () => obtenirIngredient(slug.value))
if (error.value || !fiche.value) {
  throw createError({ statusCode: 404, statusMessage: 'Ingrédient introuvable', fatal: true })
}
const { data: autres } = await useAsyncData('cuisine-ingredients', () => listerIngredients())

useHead({ title: () => `${fiche.value?.nom ?? 'Ingrédient'} | En cuisine | AfricanS` })
useApercuSocial(() => fiche.value && {
  titre: `${fiche.value.nom} : d'où vient-il ?`,
  description: fiche.value.origine,
  image: fiche.value.photo_url,
})

const voisins = computed(() => (autres.value ?? []).filter(i => i.slug !== slug.value))
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane
        :segments="[
          { libelle: 'Activités', vers: '/activites' },
          { libelle: 'En cuisine', vers: '/activites/cuisine' },
          { libelle: fiche?.nom ?? 'Ingrédient' },
        ]"
      />
    </template>

    <template #rail>
      <section v-if="voisins.length" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-autres">
        <h2 id="titre-autres" class="text-[18px]/[1.3] text-af-encre">Les autres ingrédients</h2>
        <ul class="grid grid-cols-3 gap-2" role="list">
          <li v-for="i in voisins" :key="i.slug">
            <NuxtLink
              :to="`/activites/cuisine/ingredients/${i.slug}`"
              class="flex flex-col gap-1 text-[12px]/[1.25] text-af-corps hover:text-af-chocolat"
            >
              <img v-if="i.photo_url" :src="i.photo_url" alt="" class="aspect-square w-full rounded-sm object-cover" loading="lazy">
              {{ i.nom }}
            </NuxtLink>
          </li>
        </ul>
      </section>
    </template>

    <div v-if="fiche" class="flex max-w-3xl flex-col gap-4">
      <header class="flex flex-col gap-1">
        <p class="text-[13px] font-semibold tracking-[0.08em] text-af-chocolat uppercase">Au marché</p>
        <h1 class="text-[30px]/[1.1] text-af-encre sm:text-[36px]/[1.1]">{{ fiche.nom }}</h1>
      </header>
      <JeuCuisineFicheIngredient :fiche="fiche" />
      <div class="flex flex-wrap items-center gap-3">
        <CommonBoutonPartager :texte="`${fiche.nom} : d'où vient-il ? Sur AfricanS`" />
        <NuxtLink to="/activites/cuisine" class="text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline">
          Retour aux plats
        </NuxtLink>
      </div>
    </div>
  </NuxtLayout>
</template>
