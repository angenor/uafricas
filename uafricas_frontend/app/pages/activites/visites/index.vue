<script setup lang="ts">
/**
 * Les visites guidées (feature 023, US2) : une carte d'Afrique colorée par
 * pays qui ont une visite, et la liste filtrable. Page publique : un visiteur
 * voit tout, et ne doit se connecter qu'au moment de commencer.
 */
import type { ListeVisitesAPI } from '~/composables/useVisites'

definePageMeta({ layout: false })
useHead({ title: 'Visites guidées | Activités | AfricanS' })
useSeoMeta({
  ogTitle: 'Visites guidées de sites africains',
  ogDescription: 'Visitez des sites d\'Afrique arrêt par arrêt, en 360° ou en photo, avec le griot : retrouvez les détails et répondez à ses questions.',
})

const { lister } = useVisites()
const userStore = useUserStore()

const REGIONS = [
  { code: 'ouest', libelle: 'Ouest' },
  { code: 'centre', libelle: 'Centre' },
  { code: 'est', libelle: 'Est' },
  { code: 'australe', libelle: 'Australe' },
  { code: 'nord', libelle: 'Nord' },
]
const DIFFICULTES = ['Découverte', 'Curieux', 'Expert']
const MODE_EMPLOI = [
  { titre: 'Regardez autour de vous', texte: 'Chaque arrêt est un panorama à 360° ou une photo à explorer.' },
  { titre: 'Retrouvez les détails', texte: 'Le griot vous indique un détail : touchez-le dans l\'image.' },
  { titre: 'Répondez au griot', texte: 'Une question à certains arrêts, en temps limité.' },
  { titre: 'Tamponnez le carnet', texte: 'Jusqu\'à trois étoiles par visite, et une prime à la première.' },
]

const pays = ref<string | null>(null)
const region = ref<string | null>(null)

const { data, status, refresh } = await useAsyncData('visites-liste', () => lister())
// Relue une fois la session restaurée : les étoiles du membre n'existent pas
// côté serveur (le jeton ne vit que dans le navigateur).
onMounted(() => {
  watch(() => userStore.accessToken, (jeton) => { if (jeton) refresh() }, { immediate: true })
})

const liste = computed<ListeVisitesAPI>(() => data.value ?? { par_pays: {}, visites: [] })

/** La carte attend des codes ISO2 en minuscules. */
const comptes = computed(() =>
  Object.fromEntries(Object.entries(liste.value.par_pays).map(([iso, n]) => [iso.toLowerCase(), n])),
)

const visibles = computed(() =>
  liste.value.visites
    .filter(v => !pays.value || v.pays.iso.toLowerCase() === pays.value)
    .filter(v => !region.value || v.region === region.value),
)

/** Carnet de voyage : un tampon par visite terminée, tiré de la liste. */
const tamponnees = computed(() => liste.value.visites.filter(v => v.mes_etoiles != null))
const etoilesCarnet = computed(() => tamponnees.value.reduce((n, v) => n + (v.mes_etoiles ?? 0), 0))
const { redirigerVersConnexion } = useAuth()

const nomPays = (iso: string) => liste.value.visites.find(v => v.pays.iso.toLowerCase() === iso)?.pays.nom ?? iso.toUpperCase()

const choisirPays = (iso: string) => {
  pays.value = pays.value === iso ? null : iso
  region.value = null
}
const choisirRegion = (code: string | null) => {
  region.value = region.value === code ? null : code
  pays.value = null
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Visites guidées' }]" />
    </template>

    <!-- Rail : le carnet du joueur et le mode d'emploi. Sans lui, le gabarit
         gardait la colonne de droite vide sur grand écran. -->
    <template #rail>
      <section class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-carnet">
        <h2 id="titre-carnet" class="flex items-center justify-between gap-2 text-[15px]/[1.4] font-bold text-af-encre">
          <span class="flex items-center gap-2">
            <font-awesome-icon icon="fa-solid fa-passport" class="text-af-chocolat" />
            Mon carnet de voyage
          </span>
          <span v-if="userStore.isAuthenticated" class="text-[12px] font-semibold text-af-atone">{{ tamponnees.length }}/{{ liste.visites.length }}</span>
        </h2>
        <template v-if="userStore.isAuthenticated">
          <ul class="grid grid-cols-3 gap-3" role="list">
            <li v-for="v in liste.visites" :key="v.id">
              <NuxtLink
                :to="`/activites/visites/${v.slug}`"
                class="group flex flex-col items-center gap-1 text-center"
                :aria-label="`${v.site.nom} : ${v.mes_etoiles != null ? `${v.mes_etoiles} étoile${v.mes_etoiles > 1 ? 's' : ''}` : 'pas encore visitée'}`"
              >
                <span
                  class="relative grid size-16 place-items-center overflow-hidden rounded-full border-[3px] border-dashed transition group-hover:scale-105"
                  :class="v.mes_etoiles != null ? 'rotate-[-8deg] border-af-chocolat' : 'border-af-bordure'"
                >
                  <img
                    v-if="v.vignette_url"
                    :src="urlMedia(v.vignette_url) ?? ''"
                    alt=""
                    class="size-full object-cover"
                    :class="v.mes_etoiles != null ? 'sepia-[0.35]' : 'opacity-40 grayscale'"
                    loading="lazy"
                  >
                  <font-awesome-icon v-if="v.mes_etoiles == null" icon="fa-solid fa-lock" class="absolute text-[14px] text-af-atone" />
                </span>
                <span class="line-clamp-1 text-[11px] font-semibold text-af-corps">{{ v.pays.nom }}</span>
                <span v-if="v.mes_etoiles != null" class="flex gap-px text-[9px] text-amber-400" aria-hidden="true">
                  <font-awesome-icon v-for="k in 3" :key="k" icon="fa-solid fa-star" :class="k <= v.mes_etoiles ? '' : 'opacity-25'" />
                </span>
              </NuxtLink>
            </li>
          </ul>
          <p class="border-t border-af-bordure pt-2 text-[13px] text-af-corps">
            <template v-if="tamponnees.length">
              {{ tamponnees.length }} tampon{{ tamponnees.length > 1 ? 's' : '' }} · <font-awesome-icon icon="fa-solid fa-star" class="text-amber-400" /> {{ etoilesCarnet }} étoile{{ etoilesCarnet > 1 ? 's' : '' }}
            </template>
            <template v-else>Terminez une visite pour poser votre premier tampon.</template>
          </p>
        </template>
        <template v-else>
          <p class="text-[13px]/[1.5] text-af-corps">Connectez-vous pour tamponner votre carnet à chaque visite terminée.</p>
          <AfricansBouton variante="secondaire" @click="redirigerVersConnexion">Se connecter</AfricansBouton>
        </template>
      </section>

      <section class="flex flex-col gap-3 rounded-[14px] border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-mode-emploi">
        <h2 id="titre-mode-emploi" class="text-[15px]/[1.4] font-bold text-af-encre">Comment ça marche</h2>
        <ol class="flex flex-col gap-3" role="list">
          <li v-for="(etape, i) in MODE_EMPLOI" :key="etape.titre" class="flex gap-3">
            <span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-[13px] font-extrabold text-af-chocolat">{{ i + 1 }}</span>
            <span class="flex flex-col">
              <span class="text-[13.5px] font-bold text-af-encre">{{ etape.titre }}</span>
              <span class="text-[12.5px]/[1.45] text-af-corps">{{ etape.texte }}</span>
            </span>
          </li>
        </ol>
      </section>
    </template>

    <div class="flex flex-col gap-8 pb-16">
      <!-- En-tête et carte côte à côte : la carte sert à choisir, pas à remplir
           la page ; la liste prend toute la largeur en dessous. -->
      <section class="grid items-center gap-6 md:grid-cols-[minmax(0,1fr)_280px]">
        <header class="flex flex-col gap-3">
          <p class="text-[12px] font-bold tracking-[0.12em] text-af-chocolat uppercase">Activités · Nouveau</p>
          <h1 class="text-[30px]/[1.1] font-extrabold text-balance text-af-encre sm:text-[36px]/[1.1]">Visites guidées</h1>
          <p class="max-w-xl text-[16px]/[1.55] text-af-corps">
            Le griot vous fait visiter un site d'Afrique, arrêt par arrêt. Regardez autour de vous, retrouvez les détails qu'il vous indique, répondez à ses questions : chaque visite terminée tamponne votre carnet de voyage.
          </p>
          <p class="flex flex-wrap gap-x-5 gap-y-1 text-[14px] font-semibold text-af-atone">
            <span><font-awesome-icon icon="fa-solid fa-compass" class="mr-1.5 text-af-chocolat" />{{ liste.visites.length }} visite{{ liste.visites.length > 1 ? 's' : '' }}</span>
            <span><font-awesome-icon icon="fa-solid fa-earth-africa" class="mr-1.5 text-af-chocolat" />{{ Object.keys(comptes).length }} pays</span>
          </p>
        </header>
        <div class="rounded-[14px] border border-af-bordure bg-af-surface p-3">
          <ClientOnly>
            <CommonCarteAfriqueValeurs
              :comptes="comptes"
              :selected-iso="pays"
              :couleur="(n: number) => (n > 0 ? 'var(--color-af-chocolat)' : 'var(--color-af-bordure)')"
              :libelle-bulle="(n: number) => `${n} visite${n > 1 ? 's' : ''} · toucher pour filtrer`"
              bulle-vide="Pas encore de visite"
              @select="choisirPays"
            />
          </ClientOnly>
          <p class="mt-1 text-center text-[12px] text-af-atone">Touchez un pays coloré pour filtrer.</p>
        </div>
      </section>

      <section class="flex flex-col gap-5">
        <div class="flex flex-wrap items-center gap-2" role="group" aria-label="Filtrer par région">
          <button
            type="button"
            class="rounded-full border px-4 py-1.5 text-[13px] font-bold transition"
            :class="!region && !pays ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
            :aria-pressed="!region && !pays"
            @click="choisirRegion(null)"
          >
            Toute l'Afrique
          </button>
          <button
            v-for="r in REGIONS"
            :key="r.code"
            type="button"
            class="rounded-full border px-4 py-1.5 text-[13px] font-bold transition"
            :class="region === r.code ? 'border-af-encre bg-af-encre text-af-surface' : 'border-af-bordure bg-af-surface text-af-corps hover:border-af-chocolat'"
            :aria-pressed="region === r.code"
            @click="choisirRegion(r.code)"
          >
            {{ r.libelle }}
          </button>
          <button
            v-if="pays"
            type="button"
            class="inline-flex items-center gap-2 rounded-full border border-af-chocolat bg-af-chocolat/10 px-4 py-1.5 text-[13px] font-bold text-af-chocolat"
            @click="pays = null"
          >
            {{ nomPays(pays) }}
            <font-awesome-icon icon="fa-solid fa-xmark" aria-label="Retirer le filtre" />
          </button>
        </div>

        <div v-if="status === 'pending' && !data" class="grid gap-5 sm:grid-cols-2">
          <div v-for="n in 6" :key="n" class="h-80 animate-pulse rounded-[14px] bg-af-bordure" />
        </div>

        <p v-else-if="visibles.length === 0" class="rounded-[14px] border border-dashed border-af-bordure p-8 text-center text-[15px] text-af-corps">
          {{ liste.visites.length === 0 ? 'Les premières visites arrivent bientôt.' : 'Aucune visite pour ce choix. Essayez une autre région.' }}
        </p>

        <ul v-else class="grid gap-5 sm:grid-cols-2" role="list">
          <li v-for="v in visibles" :key="v.id">
            <NuxtLink
              :to="`/activites/visites/${v.slug}`"
              class="group flex h-full flex-col overflow-hidden rounded-[14px] border border-af-bordure bg-af-surface transition hover:-translate-y-0.5 hover:border-af-chocolat/60 hover:shadow-md motion-reduce:hover:translate-y-0"
            >
              <div class="relative aspect-[4/3] overflow-hidden bg-af-encre">
                <img
                  v-if="v.vignette_url"
                  :src="urlMedia(v.vignette_url) ?? ''"
                  alt=""
                  class="size-full object-cover transition duration-500 motion-safe:group-hover:scale-105"
                  loading="lazy"
                >
                <div class="absolute inset-x-0 bottom-0 h-1/2 bg-gradient-to-t from-black/60 to-transparent" aria-hidden="true" />
                <span class="absolute top-3 left-3 rounded-full bg-white/90 px-2.5 py-1 text-[12px] font-bold text-af-encre">{{ v.pays.nom }}</span>
                <span
                  v-if="v.mes_etoiles != null"
                  class="absolute top-3 right-3 inline-flex items-center gap-0.5 rounded-full bg-black/60 px-2.5 py-1 text-[12px] text-amber-300"
                  :aria-label="`${v.mes_etoiles} étoile${v.mes_etoiles > 1 ? 's' : ''} obtenue${v.mes_etoiles > 1 ? 's' : ''}`"
                >
                  <font-awesome-icon v-for="k in 3" :key="k" icon="fa-solid fa-star" :class="k <= v.mes_etoiles ? '' : 'opacity-30'" />
                </span>
                <span class="absolute bottom-3 left-3 text-[12px] font-bold tracking-[0.06em] text-white uppercase">{{ v.site.nom }}</span>
              </div>
              <div class="flex flex-1 flex-col gap-2 p-4">
                <span class="text-[17px]/[1.25] font-bold text-balance text-af-encre">{{ v.titre }}</span>
                <span v-if="v.accroche" class="line-clamp-2 text-[14px]/[1.45] text-af-corps">{{ v.accroche }}</span>
                <span class="mt-auto flex flex-wrap items-center gap-x-4 gap-y-1 border-t border-af-bordure pt-3 text-[13px] text-af-atone">
                  <span><font-awesome-icon icon="fa-solid fa-route" class="mr-1" />{{ v.nombre_arrets }} arrêts</span>
                  <span><font-awesome-icon icon="fa-solid fa-hourglass-half" class="mr-1" />{{ v.duree_minutes }} min</span>
                  <span>{{ DIFFICULTES[v.difficulte - 1] }}</span>
                  <span class="ml-auto font-bold text-af-chocolat transition group-hover:translate-x-0.5">{{ v.mes_etoiles != null ? 'Refaire' : 'Visiter' }} →</span>
                </span>
              </div>
            </NuxtLink>
          </li>
        </ul>
      </section>
    </div>
  </NuxtLayout>
</template>
