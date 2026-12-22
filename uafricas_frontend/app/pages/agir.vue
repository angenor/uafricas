<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'

/**
 * Porte d'entrée vers toutes les applications, comme la page « Agir » de la
 * maquette du fil v2 : une carte par famille, filet de couleur en tête, disque
 * dessiné, applications en tuiles teintées. Sans titre visible ni devise
 * (demande du 22/12) : le titre reste pour les lecteurs d'écran.
 */
definePageMeta({ layout: false })

const { t } = useI18n()
const { ouvrirEngager } = useEngager()

/** Teintes et dessins des familles, repris de la maquette (FAMILLES_AGIR). */
const FAMILLES: Record<string, { clair: string, fonce: string, icone: string }> = {
  africarise: { clair: '#F3E1D3', fonce: '#A74916', icone: 'nid' },
  opafrica: { clair: '#F8EBCB', fonce: '#8A6200', icone: 'decouvrir' },
  novagouv: { clair: '#DDEBDA', fonce: '#187A18', icone: 'loupe' },
  mindshiftlab: { clair: '#DFE0EE', fonce: '#2B2D6E', icone: 'academie' },
  africanphonie: { clair: '#FBE3D5', fonce: '#B5481F', icone: 'atelier' },
  africamood: { clair: '#EAD3BF', fonce: '#6B4226', icone: 'micro' },
}

/** Dessin de chaque application, celui de la maquette. */
const ICONES_APPS: Record<string, string> = {
  afrolang: 'langues', codimoi: 'bulles', rootstree: 'transmettre', africonnect: 'salut', afroculture: 'accueil',
  afripulse: 'decouvrir', afrozmarket: 'nid', sabbafrica: 'cercle', diapertise: 'mentor',
  factcheck: 'loupe', ideaforces: 'apprendre', goodways: 'alliances',
  africalive: 'rencontrer', humantech: 'parler', librafrica: 'livre', muniversa: 'academie',
  africans_international: 'atelier', dix_projets: 'apprendre',
  vidafrica: 'veiller', tele: 'decouvrir', radio: 'micro',
}

const famille = (id: string) => FAMILLES[id] ?? FAMILLES.africarise!
const teinte = (id: string) => ({ '--clair': famille(id).clair, '--fonce': famille(id).fonce })

function aller(id: string) {
  const reduit = window.matchMedia('(prefers-reduced-motion: reduce)').matches
  document.getElementById(`fa-${id}`)?.scrollIntoView({ behavior: reduit ? 'auto' : 'smooth', block: 'start' })
}

useHead({
  title: () => `${t('menu.agir.titre')} : AfricanS`,
  meta: [{ name: 'description', content: () => t('menu.agir.meta_description') }],
})
</script>

<template>
  <NuxtLayout name="africans" pleine-largeur>
    <h1 class="sr-only">{{ t('menu.agir.titre') }}</h1>

    <nav class="flex flex-wrap gap-2" :aria-label="t('menu.agir.aller')">
      <button
        v-for="c in MODULES_AFRICANS"
        :key="c.id"
        type="button"
        class="inline-flex min-h-10 items-center gap-2 rounded-full border border-af-bordure bg-af-surface pe-3.5 ps-1 text-[14px] font-semibold text-af-encre transition-colors duration-150 ease-out hover:border-[var(--fonce)]"
        :style="teinte(c.id)"
        @click="aller(c.id)"
      >
        <span class="grid size-[30px] place-items-center rounded-full bg-[var(--clair)]"><FilIcone :nom="famille(c.id).icone" class="size-5" /></span>
        {{ t(`${c.cle}.label`) }}
      </button>
    </nav>

    <div class="mt-6 grid gap-[18px] md:grid-cols-2 xl:grid-cols-3">
      <article
        v-for="c in MODULES_AFRICANS"
        :id="`fa-${c.id}`"
        :key="c.id"
        class="flex min-w-0 scroll-mt-20 flex-col overflow-hidden rounded-lg border border-af-bordure bg-af-surface"
        :style="teinte(c.id)"
        :aria-labelledby="`agir-${c.id}`"
      >
        <header class="flex items-start gap-3.5 border-t-4 border-[var(--fonce)] px-5 pb-4 pt-5">
          <span class="grid size-14 shrink-0 place-items-center rounded-full bg-[var(--clair)]"><FilIcone :nom="famille(c.id).icone" class="size-[38px]" /></span>
          <div class="min-w-0 flex-1">
            <p class="mt-0.5 text-[12px] font-bold uppercase tracking-[.08em] text-[var(--fonce)]">{{ c.module }}</p>
            <h2 :id="`agir-${c.id}`" class="mb-1 mt-0.5 text-[22px]/[1.2] text-af-encre sm:text-[24px]/[1.2]">{{ t(`${c.cle}.label`) }}</h2>
            <p class="text-[14px]/[1.4] text-af-atone">{{ t(`menu.agir.mot.${c.id}`) }}</p>
          </div>
          <span class="grid size-7 shrink-0 place-items-center rounded-full bg-[var(--clair)] text-[13px] font-bold tabular-nums text-[var(--fonce)]" :aria-label="t('menu.agir.nb', { n: c.items.length })">{{ c.items.length }}</span>
        </header>

        <ul class="grid gap-0.5 px-2.5 pb-3.5">
          <li v-for="app in c.items" :key="app.id">
            <NuxtLink :to="app.to" class="group flex items-start gap-3 rounded-lg px-3 py-2.5 transition-colors duration-150 ease-out hover:bg-af-fond focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-[var(--fonce)]">
              <span class="grid size-[42px] shrink-0 place-items-center rounded-lg bg-[var(--clair)]"><FilIcone :nom="ICONES_APPS[app.id] ?? famille(c.id).icone" class="size-[30px]" /></span>
              <span class="grid min-w-0 flex-1 gap-0.5">
                <span class="text-[16px]/[1.3] font-bold text-af-encre">{{ t(`${app.cle}.label`) }}</span>
                <span class="text-[13px]/[1.4] text-af-corps">{{ t(`${app.cle}.description`) }}</span>
              </span>
              <AfricansIconeMenu nom="arrow-right" class="mt-1 size-[18px] shrink-0 text-[var(--fonce)] opacity-0 transition-opacity duration-150 ease-out group-hover:opacity-100 group-focus-visible:opacity-100 rtl:-scale-x-100" />
            </NuxtLink>
          </li>
        </ul>
      </article>
    </div>

    <!-- Note, partie 4 : « Agir » mène aussi à « S'engager ». -->
    <footer class="mt-6 flex flex-wrap items-center justify-between gap-4 rounded-lg border border-af-bordure bg-af-surface p-5">
      <div class="min-w-0">
        <h2 class="text-[20px]/[1.25]">{{ t('menu.agir.commencer_titre') }}</h2>
        <p class="mt-1 text-[14px]/[1.5] text-af-corps">{{ t('menu.agir.commencer_texte') }}</p>
      </div>
      <button type="button" class="rounded bg-af-chocolat px-5 py-2.5 text-[15px] font-semibold text-af-surface hover:bg-af-encre" aria-haspopup="dialog" @click="ouvrirEngager">
        {{ t('menu.nav.engager') }}
      </button>
    </footer>
  </NuxtLayout>
</template>
