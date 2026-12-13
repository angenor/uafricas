<script setup lang="ts">
/**
 * Un plat (feature 029, US1 et US2) en trois temps : au marché (panier,
 * origines), aux fourneaux (les étapes de la recette), à table (histoire,
 * photo créditée, fiche). Puis l'épreuve, jouée sur l'écran de partie.
 */
import { messageErreurJeu } from '~/composables/useJeu'
import { noterMarche } from '~/composables/useCuisine'

definePageMeta({ layout: false })

const route = useRoute()
const slug = computed(() => String(route.params.slug))
const { obtenir, passerEpreuve } = useCuisine()
const userStore = useUserStore()

const { data: plat, error } = await useAsyncData(`plat-${slug.value}`, () => obtenir(slug.value))
if (error.value || !plat.value) {
  throw createError({ statusCode: 404, statusMessage: 'Plat introuvable', fatal: true })
}

useHead({ title: () => `${plat.value?.titre ?? 'Plat'} | En cuisine | AfricanS` })
useApercuSocial(() => plat.value && { titre: `${plat.value.titre} : en cuisine`, description: plat.value.accroche, image: plat.value.photo })

type Temps = 'marche' | 'fourneaux' | 'table'
const temps = ref<Temps>('marche')
const etape = ref(0)
const TEMPS: { code: Temps, libelle: string }[] = [
  { code: 'marche', libelle: 'Au marché' },
  { code: 'fourneaux', libelle: 'Aux fourneaux' },
  { code: 'table', libelle: 'À table' },
]
const rangTemps = computed(() => TEMPS.findIndex(t => t.code === temps.value))

const marcheReussi = () => {
  noterMarche(slug.value)
  temps.value = 'fourneaux'
  etape.value = 0
}
const etapeSuivante = () => {
  if (!plat.value) return
  if (etape.value < plat.value.etapes.length - 1) etape.value += 1
  else temps.value = 'table'
}

const lancement = ref(false)
const erreur = ref('')
const lancerEpreuve = async () => {
  if (!userStore.isAuthenticated) {
    await navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
    return
  }
  erreur.value = ''
  lancement.value = true
  try {
    const partie = await passerEpreuve(slug.value)
    if (partie) await navigateTo(`/activites/partie/${partie.id}`)
  }
  catch (e) {
    erreur.value = messageErreurJeu(e, 'L\'épreuve n\'a pas pu commencer.')
  }
  finally {
    lancement.value = false
  }
}
</script>

<template>
  <NuxtLayout name="africans-jeu">
    <div v-if="plat" class="mx-auto flex w-full max-w-4xl flex-1 flex-col gap-5 px-4 pt-3 pb-8 sm:px-6">
      <header class="flex items-center gap-3">
        <NuxtLink
          to="/activites/cuisine"
          class="grid size-10 shrink-0 place-items-center rounded-full text-af-encre transition-colors duration-150 ease-out hover:bg-af-encre/5"
          aria-label="Revenir aux plats"
        >
          <font-awesome-icon icon="fa-solid fa-xmark" class="text-[20px]" />
        </NuxtLink>
        <div class="min-w-0 flex-1">
          <p class="flex items-center gap-2 text-[12px] font-semibold tracking-[0.06em] text-af-chocolat uppercase">
            <img :src="`/medias-jeu/drapeaux/${plat.pays.iso}.svg`" alt="" class="h-3 w-4.5 rounded-sm object-cover">
            {{ plat.pays.nom }}
          </p>
          <p class="truncate text-[15px] font-semibold text-af-encre">{{ plat.titre }}</p>
        </div>
      </header>

      <!-- Les trois temps -->
      <ol class="grid grid-cols-3 gap-2 text-center text-[13px] font-semibold" role="list" aria-label="Étapes du jeu">
        <li
          v-for="(t, i) in TEMPS"
          :key="t.code"
          class="border-b-2 pb-1.5"
          :class="i <= rangTemps ? 'border-af-chocolat text-af-encre' : 'border-af-bordure text-af-atone'"
          :aria-current="t.code === temps ? 'step' : undefined"
        >
          {{ t.libelle }}
        </li>
      </ol>

      <!-- Au marché -->
      <section v-if="temps === 'marche'" class="flex flex-col gap-4" aria-labelledby="titre-marche">
        <h1 id="titre-marche" class="text-[26px]/[1.15] text-balance text-af-encre">Au marché</h1>
        <p class="text-[16px]/[1.5] text-af-corps">{{ plat.accroche }} Mettez dans votre panier les ingrédients du plat, et seulement eux.</p>
        <JeuCuisineEtal :etal="plat.etal" @reussi="marcheReussi" />
      </section>

      <!-- Aux fourneaux -->
      <section v-else-if="temps === 'fourneaux'" class="flex flex-col gap-4" aria-labelledby="titre-fourneaux" aria-live="polite">
        <h1 id="titre-fourneaux" class="text-[26px]/[1.15] text-af-encre">Aux fourneaux</h1>
        <p class="text-[13px] font-semibold text-af-atone tabular-nums">Étape {{ etape + 1 }} sur {{ plat.etapes.length }}</p>
        <ol class="flex flex-col gap-2" role="list">
          <li
            v-for="(texte, i) in plat.etapes.slice(0, etape + 1)"
            :key="i"
            class="flex gap-3 rounded-lg border bg-af-surface p-4 text-[16px]/[1.5]"
            :class="i === etape ? 'border-af-chocolat text-af-encre' : 'border-af-bordure text-af-corps'"
          >
            <span class="grid size-7 shrink-0 place-items-center rounded-full border border-af-encre text-[13px] font-semibold tabular-nums">{{ i + 1 }}</span>
            {{ texte }}
          </li>
        </ol>
        <div>
          <button
            type="button"
            class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-tampon"
            @click="etapeSuivante"
          >
            {{ etape < plat.etapes.length - 1 ? 'Étape suivante' : 'Passer à table' }}
          </button>
        </div>
      </section>

      <!-- À table -->
      <section v-else class="flex flex-col gap-4" aria-labelledby="titre-table">
        <h1 id="titre-table" class="text-[26px]/[1.15] text-af-encre">À table : {{ plat.titre }}</h1>
        <figure v-if="plat.photo" class="rounded-lg border border-af-bordure bg-af-surface p-2 shadow-sm">
          <img :src="urlMedia(plat.photo) ?? ''" :alt="plat.titre" class="aspect-[16/10] w-full rounded-sm object-cover">
          <figcaption v-if="plat.credit_photo" class="mt-1.5 text-[12px] text-af-atone">
            Photo : {{ plat.credit_photo }}
            <template v-if="plat.source_photo">
              · <a :href="plat.source_photo" target="_blank" rel="noopener noreferrer" class="underline underline-offset-2 hover:text-af-chocolat">source</a>
            </template>
          </figcaption>
        </figure>
        <p v-if="plat.histoire" class="text-[17px]/[1.55] text-af-corps">{{ plat.histoire }}</p>
        <NuxtLink :to="plat.lien_recette" class="text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline">
          La recette complète dans la fiche {{ plat.pays.nom }}
        </NuxtLink>
        <p v-if="erreur" class="text-[14px] text-af-faux" role="alert">{{ erreur }}</p>
        <div class="flex flex-wrap items-center gap-3">
          <button
            v-if="plat.epreuves_jouables >= 2"
            type="button"
            class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-tampon disabled:opacity-60"
            :disabled="lancement"
            @click="lancerEpreuve"
          >
            {{ userStore.isAuthenticated ? 'Passer l\'épreuve' : 'Se connecter pour passer l\'épreuve' }}
          </button>
          <CommonBoutonPartager :texte="`${plat.titre} (${plat.pays.nom}) : au marché et aux fourneaux sur AfricanS`" />
          <NuxtLink to="/activites/cuisine" class="text-[15px] font-semibold text-af-chocolat underline-offset-2 hover:underline">
            Retour aux plats
          </NuxtLink>
        </div>
      </section>
    </div>
  </NuxtLayout>
</template>
