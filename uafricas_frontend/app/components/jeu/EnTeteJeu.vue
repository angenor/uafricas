<template>
  <!--
    En-tête commun des pages de jeu, « l'arène » (maquette
    `specs/maquettes-activites/defis-et-pages-de-jeu.html`) : une image de fond
    sous un voile de nuit, le titre, les règles en trois pastilles numérotées,
    les chiffres du joueur et un appel. Le slot `scene` occupe la moitié droite
    (face-à-face de photos, carte VS…) ; sans lui, le texte prend la largeur.

    Une page qui passe dans ce gabarit garde le même plan : en-tête, ce qui se
    joue maintenant, les champions, l'historique.
  -->
  <header class="relative isolate grid gap-6 overflow-hidden rounded-[22px] bg-[#14131C] p-6 text-white sm:p-7" :class="$slots.scene ? 'lg:grid-cols-[1.15fr_1fr]' : ''">
    <div v-if="images.length" class="absolute inset-0 -z-20 grid" :class="images.length > 1 ? 'grid-cols-2' : ''" aria-hidden="true">
      <img v-for="src in images" :key="src" :src="src" alt="" class="size-full object-cover">
    </div>
    <div class="absolute inset-0 -z-10 bg-linear-to-r from-[#14131C]/95 via-[#14131C]/80 to-[#14131C]/35" aria-hidden="true" />

    <div class="flex min-w-0 flex-col justify-center gap-3.5">
      <p v-if="surTitre" class="text-[12px] font-bold tracking-[0.14em] text-af-orange uppercase">{{ surTitre }}</p>
      <h1 class="text-[32px]/[1.05] font-extrabold text-balance sm:text-[40px]/[1.05]">{{ titre }}</h1>
      <p v-if="accroche" class="max-w-xl text-[15px]/[1.5] text-white/90">{{ accroche }}</p>

      <ol v-if="regles.length" class="flex flex-wrap gap-2" aria-label="Règles">
        <li v-for="(r, i) in regles" :key="r" class="inline-flex items-center gap-2 rounded-full bg-white/12 px-3 py-1.5 text-[12.5px] font-semibold">
          <span class="grid size-5 place-items-center rounded-full bg-af-orange text-[11px] font-extrabold text-af-encre" aria-hidden="true">{{ i + 1 }}</span>
          {{ r }}
        </li>
      </ol>

      <dl v-if="stats.length" class="flex flex-wrap gap-2.5">
        <div v-for="st in stats" :key="st.libelle" class="flex flex-col rounded-xl bg-white/12 px-3.5 py-2">
          <dt class="order-2 text-[10.5px] tracking-[0.06em] uppercase opacity-75">{{ st.libelle }}</dt>
          <dd class="order-1 text-[20px]/[1.15] font-extrabold tabular-nums">{{ st.valeur }}</dd>
        </div>
      </dl>

      <div v-if="$slots.action" class="flex flex-wrap items-center gap-3 pt-1"><slot name="action" /></div>
    </div>

    <div v-if="$slots.scene" class="flex min-w-0 items-center"><slot name="scene" /></div>
  </header>
</template>

<script setup lang="ts">
withDefaults(defineProps<{
  titre: string
  surTitre?: string
  accroche?: string
  /** Une ou deux images de fond (chemins publics ou URL résolues). */
  images?: string[]
  /** Trois règles courtes, numérotées. */
  regles?: string[]
  /** Les chiffres du joueur : « 12 · mes votes ». */
  stats?: { valeur: string | number, libelle: string }[]
}>(), { surTitre: undefined, accroche: undefined, images: () => [], regles: () => [], stats: () => [] })
</script>
