<template>
  <!--
    Bannière de la page Activités : une mosaïque de sites d'Afrique (photos
    libres de `public/medias-jeu/sites`, crédits dans LICENCES.md), le titre à
    gauche sur un voile, et l'état du joueur en pastilles (série, ligue,
    Tour). Elle remplace le bandeau à fond uni du gabarit commun : la page est
    un terrain de jeu, elle doit le montrer avant le premier défilement.

    La mosaïque est décorative (`alt` vide) : le titre porte le sens.
  -->
  <section class="relative isolate w-full overflow-hidden bg-af-encre">
    <div class="absolute inset-0 grid grid-cols-3 grid-rows-2 gap-1 md:grid-cols-5" aria-hidden="true">
      <img
        v-for="(photo, i) in PHOTOS"
        :key="photo"
        :src="`/medias-jeu/sites/${photo}`"
        alt=""
        class="size-full object-cover"
        :class="[i === 0 ? 'col-span-2 row-span-2 md:col-span-2' : '', i > 2 ? 'max-md:hidden' : '']"
        :loading="i === 0 ? 'eager' : 'lazy'"
      >
    </div>
    <!-- Voile : sombre à gauche pour le texte, s'ouvre vers la droite pour
         laisser voir les photos. -->
    <div class="absolute inset-0 bg-linear-to-r from-black/85 via-black/60 to-black/10" aria-hidden="true" />
    <div class="absolute inset-x-0 bottom-0 h-1/3 bg-linear-to-t from-black/50 to-transparent" aria-hidden="true" />

    <div class="relative mx-auto flex min-h-[300px] max-w-af-conteneur flex-col justify-center gap-4 px-6 py-10 sm:min-h-[340px]">
      <p class="text-[12px] font-bold tracking-[0.14em] text-af-orange uppercase">55 pays · un seul terrain de jeu</p>
      <h1 class="text-[38px]/[1.05] font-extrabold text-white sm:text-[52px]/[1.05]">Activités</h1>
      <p class="max-w-md text-[16px]/[1.5] text-white/90">Jouez, apprenez, faites gagner votre pays.</p>

      <ul v-if="pastilles.length" class="flex flex-wrap gap-2" role="list">
        <li
          v-for="p in pastilles"
          :key="p.texte"
          class="inline-flex items-center gap-2 rounded-full bg-white/15 px-3.5 py-1.5 text-[13px] font-bold text-white ring-1 ring-white/25 backdrop-blur-sm"
        >
          <font-awesome-icon :icon="p.icone" :class="p.couleur" />
          {{ p.texte }}
        </li>
      </ul>

      <div class="flex flex-wrap items-center gap-3 pt-1">
        <NuxtLink
          :to="cta.vers"
          class="inline-flex items-center gap-2 rounded-full bg-af-orange px-5 py-2.5 text-[14px] font-extrabold text-af-encre shadow-[0_4px_0_rgb(0_0_0/0.35)] transition hover:brightness-110 active:translate-y-0.5 active:shadow-[0_2px_0_rgb(0_0_0/0.35)]"
        >
          <font-awesome-icon icon="fa-solid fa-play" />
          {{ cta.libelle }}
        </NuxtLink>
        <button
          type="button"
          class="inline-flex items-center gap-2 rounded-full px-3 py-2 text-[14px] font-semibold text-white underline-offset-4 hover:underline"
          @click="$emit('aide')"
        >
          <font-awesome-icon icon="fa-solid fa-circle-question" />
          C'est quoi les Activités ?
        </button>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { TableauJoueurAPI } from '~/composables/useLigue'

const props = defineProps<{
  tableau: TableauJoueurAPI | null
  /** Série des défis du jour, connue même sans ligue. */
  serieDefis?: number
  tour?: { reussis: number, etoiles: number, total: number } | null
  /** Où mène le bouton principal : le défi du jour s'il existe. */
  cta?: { vers: string, libelle: string }
}>()

defineEmits<{ aide: [] }>()

/** Sites choisis pour leur variété : architecture, paysage, faune, côte. */
const PHOTOS = [
  'ma-ait-ben-haddou.jpg',
  'et-lalibela.jpg',
  'mg-allee-baobabs.jpg',
  'tz-kilimandjaro.jpg',
  'zw-grand-zimbabwe.jpg',
  'sn-ile-de-goree.jpg',
  'eg-abou-simbel.jpg',
]

const cta = computed(() => props.cta ?? { vers: '/activites/tour-afrique', libelle: 'Jouer maintenant' })

const pastilles = computed(() => {
  const liste: { icone: string, texte: string, couleur: string }[] = []
  const serie = Math.max(props.tableau?.serie.jours ?? 0, props.serieDefis ?? 0)
  if (serie > 0) liste.push({ icone: 'fa-solid fa-fire', texte: `${serie} jour${serie > 1 ? 's' : ''} de suite`, couleur: 'text-af-orange' })
  const ligue = props.tableau?.ligue
  if (ligue) liste.push({ icone: 'fa-solid fa-shield-halved', texte: `Ligue ${ligue.division.libelle} · ${ligue.rang}ᵉ sur ${ligue.effectif}`, couleur: 'text-sky-300' })
  if (props.tour && props.tour.etoiles > 0) liste.push({ icone: 'fa-solid fa-star', texte: `${props.tour.etoiles} étoile${props.tour.etoiles > 1 ? 's' : ''} au Tour`, couleur: 'text-amber-300' })
  return liste
})
</script>
