<script setup lang="ts">
/**
 * Les batailles photo « Qui l'emporte ? » (feature 016) : celles en cours,
 * puis celles qui ont sacré leur champion.
 */
import type { BatailleListeeAPI } from '~/composables/useJeuFil'
import { lireErreurJeuFil } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'
import { libelleProjet } from '~/utils/projetsAfricans'

definePageMeta({ layout: false })
useHead({ title: 'Batailles photo | Activités | AfricanS' })

const { listerBatailles } = useJeuFil()

const batailles = ref<BatailleListeeAPI[]>([])
const chargement = ref(true)
const erreur = ref('')

const enCours = computed(() => batailles.value.filter(b => b.etat === 'publiee'))
const terminees = computed(() => batailles.value.filter(b => b.etat === 'terminee'))

onMounted(async () => {
  try {
    batailles.value = await listerBatailles()
  }
  catch (e) {
    erreur.value = lireErreurJeuFil(e).message
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Batailles photo' }]" />
    </template>

    <div class="flex flex-col gap-8 pb-24">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">Qui l'emporte ?</h1>
        <p class="mt-1 max-w-2xl text-[15px]/[1.6] text-af-corps">
          Deux photos, un vote. La gagnante garde sa place et affronte la suivante : c'est la communauté qui
          désigne le champion de chaque thème.
        </p>
      </header>

      <p v-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
      <div v-if="chargement" class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <div v-for="i in 3" :key="i" class="h-64 animate-pulse rounded-[10px] bg-af-bordure" />
      </div>

      <template v-else>
        <section v-for="groupe in [{ titre: 'En cours', liste: enCours }, { titre: 'Terminées', liste: terminees }]" :key="groupe.titre" class="flex flex-col gap-4">
          <template v-if="groupe.liste.length || groupe.titre === 'En cours'">
            <h2 class="text-[18px]/[1.4] font-bold text-af-encre">{{ groupe.titre }}</h2>
            <p v-if="!groupe.liste.length" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
              Aucune bataille en cours pour l'instant. Revenez bientôt !
            </p>
            <div v-else class="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
              <NuxtLink
                v-for="b in groupe.liste"
                :key="b.id"
                :to="`/activites/batailles/${b.id}`"
                class="flex flex-col overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface transition hover:border-af-chocolat focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
              >
                <div class="grid h-36 grid-cols-3 gap-0.5 bg-af-bordure">
                  <img
                    v-for="(v, i) in b.vignettes.slice(0, 3)"
                    :key="i"
                    :src="urlMedia(v) ?? ''"
                    alt=""
                    loading="lazy"
                    class="size-full object-cover"
                    :class="b.vignettes.length === 1 ? 'col-span-3' : b.vignettes.length === 2 && i === 1 ? 'col-span-2' : ''"
                  >
                </div>
                <div class="flex flex-1 flex-col gap-1 p-4">
                  <p class="text-[16px]/[1.4] font-bold text-af-encre">{{ b.titre }}</p>
                  <p class="text-[13px]/[1.4] text-af-corps">{{ b.question }}</p>
                  <p class="mt-auto pt-2 text-[12px]/[1.4] text-af-atone">
                    {{ b.photos }} photos
                    <template v-if="b.manche_numero"> · manche {{ b.manche_numero }}</template>
                    <template v-if="b.projet_servi"> · {{ libelleProjet(b.projet_servi) }}</template>
                  </p>
                </div>
              </NuxtLink>
            </div>
          </template>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
