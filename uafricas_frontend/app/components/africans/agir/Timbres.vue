<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import { PHOTOS_AGIR } from '~/utils/photosAgir'

/**
 * La page `/agir`, « Planche de timbres » : une couverture de passeport,
 * puis chaque catégorie comme une planche — un grand timbre illustré et un timbre
 * dentelé par application, imprimés à l'encre de la catégorie.
 */
const { t } = useI18n()

/**
 * Encre de chaque catégorie. `teinte` colore le cadre du timbre, `texte` les
 * icônes et le nom au survol : l'orange ne se lit pas sur le papier, il imprime
 * donc son texte à l'encre.
 */
const ENCRES: Record<string, { teinte: string, texte: string }> = {
  africarise: { teinte: 'var(--color-af-chocolat)', texte: 'var(--color-af-chocolat)' },
  opafrica: { teinte: 'var(--color-af-vert)', texte: 'var(--color-af-vert)' },
  novagouv: { teinte: 'var(--color-af-indigo)', texte: 'var(--color-af-indigo)' },
  mindshiftlab: { teinte: 'var(--color-af-tampon)', texte: 'var(--color-af-tampon)' },
  africanphonie: { teinte: 'var(--color-af-orange)', texte: 'var(--color-af-encre)' },
  africamood: { teinte: 'var(--color-af-encre)', texte: 'var(--color-af-encre)' },
}

const encre = (id: string) => ({
  '--encre': ENCRES[id]?.teinte ?? 'var(--color-af-chocolat)',
  '--encre-texte': ENCRES[id]?.texte ?? 'var(--color-af-chocolat)',
})

const total = MODULES_AFRICANS.reduce((n, c) => n + c.items.length, 0)
</script>

<template>
  <div>
    <!-- Couverture : le seul aplat sombre de la page. -->
    <header class="grid gap-8 overflow-hidden rounded-lg bg-af-encre p-6 sm:p-10 lg:grid-cols-[minmax(0,1fr)_minmax(0,20rem)] lg:items-center">
      <div>
        <h1 class="text-[44px]/[1.02] text-af-surface sm:text-[68px]/[1]">{{ t('menu.agir.titre') }}</h1>
        <p class="mt-4 max-w-xl text-[18px]/[1.45] text-af-bordure sm:text-[21px]/[1.4]">{{ t('menu.agir.slogan') }}</p>

        <nav class="mt-8" :aria-label="t('menu.agir.sommaire')">
          <ul class="flex flex-wrap gap-2">
            <li v-for="categorie in MODULES_AFRICANS" :key="categorie.id">
              <a
                :href="`#${categorie.id}`"
                class="inline-flex items-center gap-2 rounded border border-af-surface/30 px-3 py-1.5 text-[14px]/[1.4] text-af-surface transition-colors duration-150 ease-out hover:bg-af-surface hover:text-af-encre"
              >
                {{ t(`${categorie.cle}.label`) }}
                <span class="text-af-atone-2 tabular-nums">{{ categorie.items.length }}</span>
              </a>
            </li>
          </ul>
        </nav>
      </div>

      <figure class="relative hidden lg:block">
        <div class="rotate-1 bg-af-surface p-2">
          <img src="/images/africans/heros/hero-accueil.jpg" alt="" class="aspect-[4/5] w-full object-cover" />
        </div>
        <span class="tampon absolute -bottom-3 -start-6 grid size-28 place-items-center rounded-full border-2 border-af-or bg-af-encre p-1.5 text-af-or" aria-hidden="true">
          <span class="grid size-full place-items-center rounded-full border border-dashed border-af-or text-center">
            <span>
              <span class="block text-[13px]/[1.1] font-bold tracking-wide uppercase">AfricanS</span>
              <span class="mt-1 block text-[11px]/[1.1] tabular-nums">{{ t('menu.agir.nb_applications', total) }}</span>
            </span>
          </span>
        </span>
      </figure>
    </header>

    <section
      v-for="(categorie, i) in MODULES_AFRICANS"
      :id="categorie.id"
      :key="categorie.id"
      class="scroll-mt-24 pt-12 sm:pt-16"
      :style="encre(categorie.id)"
      :aria-labelledby="`agir-${categorie.id}`"
    >
      <header class="flex flex-wrap items-baseline gap-x-3 gap-y-1 border-b border-af-encre pb-3">
        <h2 :id="`agir-${categorie.id}`" class="text-[26px]/[1.15] sm:text-[32px]/[1.1]">{{ t(`${categorie.cle}.label`) }}</h2>
        <span class="text-[15px]/[1.4] text-af-atone">{{ categorie.module }}</span>
        <NuxtLink
          :to="categorie.to"
          class="ms-auto inline-flex items-center gap-1.5 text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
          :aria-label="t('menu.panneau.voir_tout', { categorie: t(`${categorie.cle}.label`) })"
        >
          {{ t('menu.agir.voir_tout') }}
          <AfricansIconeMenu nom="arrow-right" class="size-4 rtl:-scale-x-100" />
        </NuxtLink>
      </header>

      <div class="mt-6 grid gap-4 md:grid-cols-[minmax(0,16rem)_minmax(0,1fr)] xl:grid-cols-[minmax(0,19rem)_minmax(0,1fr)]">
        <!-- Le grand timbre : la photo de la catégorie et ce qu'elle couvre. -->
        <div class="timbre timbre--grand">
          <div class="timbre-cadre flex h-full flex-col">
            <img
              :src="PHOTOS_AGIR[categorie.id]"
              alt=""
              class="aspect-[4/3] w-full object-cover md:aspect-auto md:min-h-40 md:flex-1"
              :loading="i < 2 ? 'eager' : 'lazy'"
            />
            <p class="px-3 py-3 text-[14px]/[1.45] text-af-corps">{{ t(`${categorie.cle}.description`) }}</p>
          </div>
        </div>

        <ul class="grid content-start grid-cols-2 gap-2 sm:gap-4 xl:grid-cols-3">
          <li v-for="app in categorie.items" :key="app.id" class="timbre">
            <NuxtLink :to="app.to" class="timbre-cadre group flex h-full flex-col p-3 sm:p-4">
              <AfricansIconeMenu :nom="app.icone" class="timbre-icone size-7 sm:size-8" />
              <h3 class="timbre-nom mt-3 text-[17px]/[1.2] sm:mt-4 sm:text-[20px]/[1.2]">{{ t(`${app.cle}.label`) }}</h3>
              <span class="mt-1.5 block text-[13px]/[1.4] text-af-corps sm:text-[14px]/[1.45]">{{ t(`${app.cle}.description`) }}</span>
            </NuxtLink>
          </li>
        </ul>
      </div>
    </section>
  </div>
</template>

<style scoped>
/* Bord dentelé d'un timbre : un masque de demi-cercles répétés (`round` garde
   des dents égales quelle que soit la taille), le centre restant plein. C'est
   une découpe, pas un dégradé décoratif. */
.timbre {
  --dent: 4px;
  padding: calc(2 * var(--dent));
  background: var(--color-af-surface);
  mask:
    radial-gradient(var(--dent), #0000 98%, #000) round calc(-1.5 * var(--dent)) calc(-1.5 * var(--dent)) / calc(3 * var(--dent)) calc(3 * var(--dent)),
    linear-gradient(#000 0 0) no-repeat 50% / calc(100% - 3 * var(--dent)) calc(100% - 3 * var(--dent));
}

.timbre--grand { --dent: 6px; }

@media (min-width: 40rem) {
  .timbre { --dent: 5px; }
  .timbre--grand { --dent: 6px; }
}

.timbre-cadre {
  border: 1px solid color-mix(in srgb, var(--encre) 35%, transparent);
  background: color-mix(in srgb, var(--encre) 6%, var(--color-af-surface));
  transition: border-color 200ms ease-out, background-color 200ms ease-out;
}

.timbre-icone { color: var(--encre-texte); }

a.timbre-cadre:hover {
  border-color: var(--encre);
  background: color-mix(in srgb, var(--encre) 12%, var(--color-af-surface));
}

a.timbre-cadre:hover .timbre-nom { color: var(--encre-texte); }

a.timbre-cadre:focus-visible {
  outline: 2px solid var(--color-af-chocolat);
  outline-offset: 2px;
}

/* Le masque rognerait le contour de focus : il passe dans le cadre. */
.timbre:has(a:focus-visible) { mask: none; }

.tampon {
  transform: rotate(-10deg);
  animation: tampon-pose 300ms ease-out both;
}

@media (prefers-reduced-motion: reduce) {
  .tampon { animation: none; }
  .timbre-cadre { transition: none; }
}
</style>
