<template>
  <!-- Le marché (feature 029, US1) : l'étal des ingrédients, le panier, puis la
       vérification qui retourne chaque étiquette : dans le plat ou non, et
       d'où il vient. Aucun score ici : c'est l'apprentissage (FR-004). -->
  <div class="flex flex-col gap-4">
    <ul class="grid grid-cols-2 gap-2 sm:grid-cols-3" role="list" aria-label="Étal du marché">
      <li v-for="i in etal" :key="i.slug" class="flex flex-col gap-1">
        <button
          type="button"
          class="flex w-full flex-1 flex-col items-start overflow-hidden rounded border-2 bg-af-surface text-start transition-colors duration-150 ease-out focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          :class="classes(i)"
          :aria-pressed="panier.has(i.slug)"
          :disabled="verifie"
          @click="basculer(i.slug)"
        >
          <img
            v-if="i.photo_url"
            :src="i.photo_url"
            alt=""
            class="aspect-[4/3] w-full object-cover"
            loading="lazy"
          >
          <span class="flex w-full flex-col items-start gap-1 px-3 py-2">
            <span class="flex w-full items-center gap-2 text-[16px] font-semibold text-af-encre">
              <font-awesome-icon v-if="!verifie && panier.has(i.slug)" icon="fa-solid fa-basket-shopping" class="text-[13px] text-af-chocolat" />
              <font-awesome-icon v-else-if="verifie && i.dans_le_plat && panier.has(i.slug)" icon="fa-solid fa-circle-check" class="text-[14px] text-af-vert" />
              <font-awesome-icon v-else-if="verifie && (i.dans_le_plat !== panier.has(i.slug))" icon="fa-solid fa-circle-xmark" class="text-[14px] text-af-faux" />
              {{ i.nom }}
            </span>
            <template v-if="verifie">
              <span class="inline-flex items-center gap-1.5 text-[12px] font-semibold text-af-corps">
                <span class="size-2.5 rounded-full" :class="PASTILLES[i.region]" aria-hidden="true" />
                {{ LIBELLES_REGION[i.region] }}
              </span>
              <span class="text-[13px]/[1.4] text-af-corps">{{ i.origine }}</span>
              <span v-if="i.dans_le_plat && !panier.has(i.slug)" class="text-[12px] font-semibold text-af-faux">Oublié : il est dans le plat</span>
              <span v-else-if="!i.dans_le_plat && panier.has(i.slug)" class="text-[12px] font-semibold text-af-faux">Intrus : il n'y est pas</span>
            </template>
          </span>
        </button>
        <!-- La fiche ne s'ouvre qu'après la vérification : elle nomme les plats
             de l'ingrédient, et soufflerait donc la réponse. -->
        <button
          v-if="verifie && i.photo_url"
          type="button"
          class="self-start text-[13px] font-semibold text-af-chocolat underline-offset-2 hover:underline"
          @click="ouvrirFiche(i.slug)"
        >
          <font-awesome-icon icon="fa-solid fa-book-open" class="me-1" />Fiche : {{ i.nom }}
        </button>
      </li>
    </ul>

    <p class="sr-only" aria-live="polite">{{ annonce }}</p>

    <!-- Récapitulatif par région (FR-003, US1-5) -->
    <section v-if="verifie" class="rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-provenances">
      <h3 id="titre-provenances" class="mb-2 text-[18px] text-af-encre">D'où vient ce plat ?</h3>
      <ul class="flex flex-col gap-1.5 text-[15px] text-af-corps" role="list">
        <li v-for="[region, n] in provenances" :key="region" class="flex items-center gap-2">
          <span class="size-3 rounded-full" :class="PASTILLES[region]" aria-hidden="true" />
          <span class="tabular-nums">{{ n }}</span> ingrédient{{ n > 1 ? 's' : '' }} sur {{ nbCles }} :
          <span class="font-semibold text-af-encre">{{ LIBELLES_REGION[region] }}</span>
        </li>
      </ul>
    </section>

    <div class="flex flex-wrap items-center gap-3">
      <button
        v-if="!verifie"
        type="button"
        class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-tampon disabled:opacity-50"
        :disabled="panier.size === 0"
        @click="verifier"
      >
        Vérifier le panier
      </button>
      <template v-else>
        <p class="text-[15px] font-semibold" :class="juste ? 'text-af-vert' : 'text-af-faux'">
          <font-awesome-icon :icon="juste ? 'fa-solid fa-circle-check' : 'fa-solid fa-circle-xmark'" />
          {{ juste ? 'Panier juste : direction les fourneaux.' : 'Pas tout à fait. Corrigez votre panier.' }}
        </p>
        <button
          v-if="juste"
          type="button"
          class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-tampon"
          @click="$emit('reussi')"
        >
          Aux fourneaux
        </button>
        <button
          v-else
          type="button"
          class="rounded border border-af-encre px-4 py-2.5 text-[15px] text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5"
          @click="verifie = false"
        >
          Corriger
        </button>
      </template>
    </div>

    <AfricansModale v-model="modaleOuverte" :titre="fiche?.nom ?? 'Fiche de l’ingrédient'" ton="chocolat">
      <p v-if="chargement" class="text-[15px] text-af-atone">Chargement de la fiche…</p>
      <p v-else-if="erreurFiche" class="text-[15px] text-af-faux" role="alert">{{ erreurFiche }}</p>
      <template v-else-if="fiche">
        <JeuCuisineFicheIngredient :fiche="fiche" :avec-carte="false" :avec-plats="false" />
        <NuxtLink
          :to="`/activites/cuisine/ingredients/${fiche.slug}`"
          target="_blank"
          class="mt-4 inline-block text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline"
        >
          La fiche complète, avec la carte des producteurs
        </NuxtLink>
      </template>
    </AfricansModale>
  </div>
</template>

<script setup lang="ts">
import { LIBELLES_REGION, PASTILLES_REGION, type IngredientEtalAPI, type IngredientFicheAPI, type RegionOrigine } from '~/composables/useCuisine'

const props = defineProps<{ etal: IngredientEtalAPI[] }>()
defineEmits<{ reussi: [] }>()

const PASTILLES = PASTILLES_REGION

const { obtenirIngredient } = useCuisine()
const modaleOuverte = ref(false)
const fiche = ref<IngredientFicheAPI | null>(null)
const chargement = ref(false)
const erreurFiche = ref('')
const fiches = new Map<string, IngredientFicheAPI>()

const ouvrirFiche = async (slug: string) => {
  modaleOuverte.value = true
  erreurFiche.value = ''
  const enCache = fiches.get(slug)
  if (enCache) {
    fiche.value = enCache
    return
  }
  fiche.value = null
  chargement.value = true
  try {
    const f = await obtenirIngredient(slug)
    if (f) {
      fiches.set(slug, f)
      fiche.value = f
    }
  }
  catch {
    erreurFiche.value = 'La fiche n’a pas pu être chargée.'
  }
  finally {
    chargement.value = false
  }
}

const panier = ref(new Set<string>())
const verifie = ref(false)
const annonce = ref('')

const basculer = (slug: string) => {
  const s = new Set(panier.value)
  if (s.has(slug)) s.delete(slug)
  else s.add(slug)
  panier.value = s
}

const nbCles = computed(() => props.etal.filter(i => i.dans_le_plat).length)
const juste = computed(() => props.etal.every(i => i.dans_le_plat === panier.value.has(i.slug)))

const provenances = computed(() => {
  const compte = new Map<RegionOrigine, number>()
  for (const i of props.etal) if (i.dans_le_plat) compte.set(i.region, (compte.get(i.region) ?? 0) + 1)
  return [...compte.entries()].sort((a, b) => b[1] - a[1])
})

const verifier = () => {
  verifie.value = true
  annonce.value = juste.value
    ? 'Panier juste.'
    : 'Le panier contient des erreurs : les étiquettes indiquent les oublis et les intrus.'
}

const classes = (i: IngredientEtalAPI) => {
  const dedans = panier.value.has(i.slug)
  if (!verifie.value) return dedans ? 'border-af-chocolat' : 'border-af-bordure hover:border-af-encre'
  if (i.dans_le_plat && dedans) return 'border-af-vert'
  if (i.dans_le_plat !== dedans) return 'border-af-faux'
  return 'border-af-bordure opacity-70'
}
</script>
