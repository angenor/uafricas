<template>
  <!--
    La tuile d'un jeu sur la page Activités, en trois formes, une par famille
    (maquette `specs/maquettes-activites/cartes-de-jeu.html`) :

    - `affiche` : la photo occupe la carte, le texte se pose dessus. Pour ce
      qui se VOIT (visites, Tour d'Afrique) : l'image est la promesse du jeu.
    - `boite` : un bandeau de couleur à motif, une grosse icône qui le
      chevauche, une ombre de jouet qui s'enfonce au clic. Pour les jeux de
      carte et les affrontements.
    - `medaille` : une icône cerclée d'un anneau de progression, centrée. Pour
      les quiz par thème, qui se collectionnent.

    Toutes gardent la même structure (titre, phrase, information d'état,
    appel à jouer) : seule la mise en scène change d'une famille à l'autre.
  -->
  <NuxtLink
    :to="vers"
    class="group relative flex h-full flex-col overflow-hidden rounded-[18px] transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat motion-reduce:transition-none"
    :class="[CADRES[forme], vedette ? 'sm:col-span-2' : '', attenue ? 'opacity-80' : '']"
  >
    <!-- A. Affiche -->
    <template v-if="forme === 'affiche'">
      <div class="relative flex min-h-[260px] flex-1 flex-col justify-end bg-af-encre" :class="vedette ? 'sm:min-h-[320px]' : ''">
        <img
          v-if="image"
          :src="image"
          alt=""
          class="absolute inset-0 size-full object-cover transition duration-700 motion-safe:group-hover:scale-105"
          loading="lazy"
        >
        <div class="absolute inset-0 bg-linear-to-t from-black/90 via-black/40 to-black/5" aria-hidden="true" />
        <span
          v-if="badge"
          class="absolute top-4 left-4 rounded-full bg-af-orange px-3 py-1 text-[11px] font-extrabold tracking-[0.08em] text-af-encre uppercase shadow"
        >{{ badge }}</span>
        <span
          class="absolute top-4 right-4 grid size-10 place-items-center rounded-full bg-white/15 text-[16px] text-white ring-1 ring-white/30 backdrop-blur-sm"
          aria-hidden="true"
        >
          <font-awesome-icon :icon="icone" />
        </span>
        <div class="relative flex flex-col gap-2 p-5">
          <span class="text-[22px]/[1.15] font-extrabold text-white" :class="vedette ? 'sm:text-[28px]/[1.1]' : ''">{{ titre }}</span>
          <span class="max-w-lg text-[14px]/[1.45] text-white/85">{{ texte }}</span>
          <div v-if="progression != null" class="mt-1 h-1.5 w-full max-w-xs overflow-hidden rounded-full bg-white/20" aria-hidden="true">
            <div class="h-full rounded-full bg-af-orange" :style="{ width: `${Math.round(progression * 100)}%` }" />
          </div>
          <span class="mt-1 flex flex-wrap items-center gap-2">
            <span v-if="$slots.meta || meta" class="rounded-full bg-white/15 px-3 py-1 text-[12.5px] font-semibold text-white ring-1 ring-white/20 backdrop-blur-sm">
              <slot name="meta">{{ meta }}</slot>
            </span>
            <span class="ml-auto inline-flex items-center gap-2 rounded-full bg-af-orange px-4 py-2 text-[13px] font-extrabold text-af-encre transition group-hover:brightness-110">
              {{ cta }} <font-awesome-icon icon="fa-solid fa-arrow-right" class="transition group-hover:translate-x-0.5" />
            </span>
          </span>
        </div>
      </div>
    </template>

    <!-- B. Boîte -->
    <template v-else-if="forme === 'boite'">
      <div class="relative h-20 shrink-0" :class="FONDS[ton]" :style="{ backgroundImage: MOTIFS[ton], backgroundSize: TAILLES_MOTIF[ton] }" aria-hidden="true">
        <span
          v-if="badge"
          class="absolute top-3 right-3 rounded-full bg-white px-2.5 py-0.5 text-[10.5px] font-extrabold tracking-[0.06em] text-af-encre uppercase"
        >{{ badge }}</span>
      </div>
      <span
        class="absolute top-10 left-5 grid size-16 place-items-center rounded-2xl border-4 border-af-surface bg-af-surface text-[26px] shadow-md motion-safe:transition motion-safe:group-hover:-rotate-6 motion-safe:group-hover:scale-110"
        :class="ICONES[ton]"
        aria-hidden="true"
      >
        <font-awesome-icon :icon="icone" />
      </span>
      <div class="flex flex-1 flex-col gap-1.5 px-5 pt-10 pb-5">
        <span class="text-[18px]/[1.2] font-extrabold text-af-encre">{{ titre }}</span>
        <span class="text-[13.5px]/[1.45] text-af-corps">{{ texte }}</span>
        <span class="mt-auto flex items-center gap-2 pt-3">
          <span v-if="$slots.meta || meta" class="min-w-0 truncate text-[12.5px] font-semibold text-af-atone">
            <slot name="meta">{{ meta }}</slot>
          </span>
          <span class="ml-auto inline-flex shrink-0 items-center gap-1.5 text-[13px] font-extrabold transition group-hover:translate-x-0.5" :class="ICONES[ton]">
            {{ cta }} <font-awesome-icon icon="fa-solid fa-arrow-right" />
          </span>
        </span>
      </div>
    </template>

    <!-- C. Médaille -->
    <template v-else>
      <div class="flex flex-1 flex-col items-center gap-2 px-4 pt-6 pb-5 text-center">
        <span class="relative grid size-24 place-items-center" aria-hidden="true">
          <span
            class="absolute inset-0 rounded-full"
            :style="{ background: `conic-gradient(${COULEURS[ton]} ${anneau}turn, var(--color-af-bordure) 0)` }"
          />
          <span class="absolute inset-[5px] rounded-full bg-af-surface" />
          <span
            class="relative grid size-[72px] place-items-center rounded-full text-[28px] motion-safe:transition motion-safe:group-hover:scale-110"
            :class="MEDAILLES[ton]"
          >
            <font-awesome-icon :icon="icone" />
          </span>
        </span>
        <span class="mt-1 text-[17px]/[1.2] font-extrabold text-af-encre">{{ titre }}</span>
        <span class="text-[13px]/[1.45] text-af-corps">{{ texte }}</span>
        <span v-if="$slots.meta || meta" class="mt-auto rounded-full px-3 py-1 text-[12px] font-bold" :class="PASTILLES[ton]">
          <slot name="meta">{{ meta }}</slot>
        </span>
      </div>
    </template>
  </NuxtLink>
</template>

<script setup lang="ts">
type Ton = 'chocolat' | 'vert' | 'orange' | 'encre' | 'atone'

const props = withDefaults(defineProps<{
  vers: string
  icone: string
  titre: string
  texte: string
  meta?: string
  forme?: 'affiche' | 'boite' | 'medaille'
  ton?: Ton
  image?: string | null
  badge?: string
  vedette?: boolean
  /** Part accomplie, de 0 à 1 : barre de l'affiche, anneau de la médaille. */
  progression?: number | null
  /** Libellé de l'appel à jouer. */
  cta?: string
  /** Jeu pas encore jouable (module en préparation). */
  attenue?: boolean
}>(), { forme: 'boite', ton: 'chocolat', meta: undefined, image: null, badge: undefined, progression: null, cta: 'Jouer' })

/** Sans progression, l'anneau reste plein : la médaille est déjà « à gagner ». */
const anneau = computed(() => props.attenue ? 0 : (props.progression ?? 1))

const CADRES = {
  affiche: 'shadow-sm hover:-translate-y-1 hover:shadow-xl motion-reduce:hover:translate-y-0',
  // L'ombre « de jouet » : un bord plein sous la carte, qui s'écrase au clic.
  boite: 'border-2 border-af-encre/10 bg-af-surface shadow-[0_6px_0_rgb(0_0_0/0.08)] hover:-translate-y-1 hover:shadow-[0_10px_0_rgb(0_0_0/0.08)] active:translate-y-1 active:shadow-[0_2px_0_rgb(0_0_0/0.08)] motion-reduce:hover:translate-y-0',
  medaille: 'border border-af-bordure bg-af-surface hover:-translate-y-0.5 hover:border-af-chocolat/50 hover:shadow-md motion-reduce:hover:translate-y-0',
}

const FONDS: Record<Ton, string> = {
  chocolat: 'bg-af-chocolat',
  vert: 'bg-af-vert',
  orange: 'bg-af-orange',
  encre: 'bg-af-encre',
  atone: 'bg-af-atone',
}
/** Un motif par famille de couleur, dessiné en CSS : aucun fichier à servir. */
const MOTIFS: Record<Ton, string> = {
  chocolat: 'repeating-linear-gradient(45deg, rgb(255 255 255 / 0.12) 0 8px, transparent 8px 18px)',
  vert: 'radial-gradient(rgb(255 255 255 / 0.22) 2px, transparent 2.5px)',
  orange: 'repeating-linear-gradient(-45deg, rgb(0 0 0 / 0.08) 0 6px, transparent 6px 16px)',
  encre: 'radial-gradient(circle at 0 0, rgb(255 255 255 / 0.10) 0 30%, transparent 31%), radial-gradient(rgb(255 255 255 / 0.15) 1.5px, transparent 2px)',
  atone: 'repeating-linear-gradient(90deg, rgb(255 255 255 / 0.10) 0 2px, transparent 2px 12px)',
}
const TAILLES_MOTIF: Record<Ton, string> = {
  chocolat: 'auto',
  vert: '14px 14px',
  orange: 'auto',
  encre: '160px 160px, 12px 12px',
  atone: 'auto',
}
const ICONES: Record<Ton, string> = {
  chocolat: 'text-af-chocolat',
  vert: 'text-af-vert',
  orange: 'text-af-chocolat',
  encre: 'text-af-encre',
  atone: 'text-af-atone',
}
const COULEURS: Record<Ton, string> = {
  chocolat: 'var(--color-af-chocolat)',
  vert: 'var(--color-af-vert)',
  orange: 'var(--color-af-orange)',
  encre: 'var(--color-af-encre)',
  atone: 'var(--color-af-atone)',
}
const MEDAILLES: Record<Ton, string> = {
  chocolat: 'bg-af-chocolat text-white',
  vert: 'bg-af-vert text-white',
  orange: 'bg-af-orange text-af-encre',
  encre: 'bg-af-encre text-white',
  atone: 'bg-af-bordure text-af-atone',
}
const PASTILLES: Record<Ton, string> = {
  chocolat: 'bg-af-chocolat/10 text-af-chocolat',
  vert: 'bg-af-vert/10 text-af-vert',
  orange: 'bg-af-orange/20 text-af-chocolat',
  encre: 'bg-af-encre/[0.07] text-af-encre',
  atone: 'bg-af-bordure/60 text-af-atone',
}
</script>
