<template>
  <div class="mt-4 border-t border-af-bordure pt-2">
    <!-- Comme la maquette : la ligne ouvre toujours une fenêtre qui offre le
         web, l'iPhone et Android. Un magasin sans lien dit « Bientôt » au lieu
         de simuler une installation. -->
    <button
      type="button"
      class="flex w-full items-center gap-3 px-4 py-2 text-start text-[14px]/[1.4] text-af-corps transition-colors duration-150 ease-out hover:text-af-chocolat"
      @click="ouvrir"
    >
      <AfricansIconeMenu nom="device-mobile" class="size-[18px]" />
      <span class="font-semibold">{{ t('menu.nav.telecharger') }}</span>
    </button>

    <Teleport to="body">
      <dialog
        ref="fenetre"
        class="fixed inset-0 m-auto w-[min(460px,calc(100vw-24px))] max-h-[calc(100vh-32px)] overflow-y-auto rounded-lg bg-af-surface p-0 text-af-corps shadow-md backdrop:bg-af-encre/45"
        aria-labelledby="titre-appli"
        @click.self="fermer"
        @close="ouvert = false"
      >
        <template v-if="ouvert">
          <button
            type="button"
            class="absolute end-3 top-3 z-10 grid size-9 place-items-center rounded-full bg-af-surface text-af-encre transition-colors duration-150 ease-out hover:bg-af-fond"
            :aria-label="t('commun.actions.fermer')"
            @click="fermer"
          >
            <AfricansIconeMenu nom="x" class="size-5" />
          </button>

          <!-- Scène de la maquette : un ordinateur, un iPhone, un Android, le logo sur chacun. -->
          <div class="bg-[#F8EBCB] px-5 pb-2 pt-6">
            <svg class="mx-auto block h-auto w-full max-w-[330px]" viewBox="0 0 320 150" aria-hidden="true">
              <rect x="34" y="18" width="160" height="100" rx="7" fill="#2A251E" />
              <rect x="42" y="26" width="144" height="84" rx="3" fill="#F1EADC" />
              <rect x="50" y="34" width="58" height="6" rx="3" fill="#DDD1BB" />
              <rect x="50" y="46" width="40" height="40" rx="3" fill="#FFFDF8" />
              <rect x="96" y="46" width="82" height="56" rx="3" fill="#FFFDF8" />
              <rect x="50" y="92" width="40" height="10" rx="3" fill="#FFFDF8" />
              <image href="/logos/logo-africans.png" x="104" y="58" width="66" height="30" preserveAspectRatio="xMidYMid meet" />
              <path d="M20 118h188l-10 12H30z" fill="#4A4238" />
              <rect x="206" y="36" width="52" height="104" rx="10" fill="#2B2D6E" />
              <rect x="211" y="44" width="42" height="88" rx="5" fill="#F1EADC" />
              <rect x="225" y="39" width="14" height="3" rx="1.5" fill="#F1EADC" />
              <image href="/logos/logo-africans.png" x="213" y="76" width="38" height="20" preserveAspectRatio="xMidYMid meet" />
              <rect x="266" y="46" width="48" height="96" rx="7" fill="#1C8C1C" />
              <rect x="270" y="52" width="40" height="80" rx="3" fill="#F1EADC" />
              <rect x="284" y="136" width="12" height="2.5" rx="1.2" fill="#F1EADC" />
              <image href="/logos/logo-africans.png" x="272" y="80" width="36" height="20" preserveAspectRatio="xMidYMid meet" />
            </svg>
          </div>

          <div class="px-6 pb-6 pt-5">
            <p class="text-[12px] font-bold uppercase tracking-[.08em] text-af-chocolat">{{ t('menu.appli.sur') }}</p>
            <h2 id="titre-appli" class="mb-1 mt-1 text-[28px]/[1.15] text-af-encre">{{ t('menu.appli.titre') }}</h2>
            <p class="mb-4 text-[15px]/[1.45]">{{ t('menu.appli.chapeau') }}</p>

            <ul class="grid gap-2">
              <li v-for="c in choix" :key="c.id" class="flex items-center gap-3 rounded-lg border border-af-bordure py-2.5 pe-2.5 ps-3">
                <span class="grid size-10 shrink-0 place-items-center rounded-full" :style="{ background: c.clair, color: c.fonce }">
                  <AfricansIconeMenu :nom="c.dessin" class="size-[22px]" />
                </span>
                <span class="grid min-w-0 flex-1">
                  <b class="text-[16px] font-bold text-af-encre">{{ t(`menu.appli.${c.id}`) }}</b>
                  <small class="truncate text-[13px] text-af-atone">{{ c.detail }}</small>
                </span>
                <a
                  v-if="c.url"
                  :href="c.url"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="grid min-h-[38px] shrink-0 place-items-center rounded px-4 text-[14px] font-bold transition-colors duration-150 ease-out"
                  :class="c.id === 'web'
                    ? 'border border-af-encre text-af-encre hover:bg-af-fond'
                    : 'bg-af-chocolat text-af-surface hover:bg-af-chocolat-fonce'"
                >
                  {{ t(c.id === 'web' ? 'menu.appli.ouvrir' : 'menu.appli.installer') }}
                </a>
                <span v-else class="shrink-0 rounded-full bg-af-fond px-3 py-1 text-[13px] font-semibold text-af-atone">
                  {{ t('menu.nav.bientot') }}
                </span>
              </li>
            </ul>

            <p class="mt-3.5 text-center text-[14px]/[1.45] text-af-atone">{{ t('menu.appli.pied') }}</p>
          </div>
        </template>
      </dialog>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
const { t } = useI18n()
const { appStoreUrl, playStoreUrl, siteUrl } = useRuntimeConfig().public

const fenetre = ref<HTMLDialogElement | null>(null)
const ouvert = ref(false)

const site = String(siteUrl || 'https://www.africans-world.org')
const choix = computed(() => [
  { id: 'web', dessin: 'world', clair: '#F8EBCB', fonce: '#A74916', url: site, detail: site.replace(/^https?:\/\//, '') },
  { id: 'iphone', dessin: 'device-mobile', clair: '#DFE0EE', fonce: '#2B2D6E', url: appStoreUrl as string, detail: t('menu.appli.iphone_detail') },
  { id: 'android', dessin: 'device-mobile', clair: '#DDEBDA', fonce: '#187A18', url: playStoreUrl as string, detail: t('menu.appli.android_detail') },
])

const ouvrir = async () => {
  ouvert.value = true
  await nextTick()
  fenetre.value?.showModal()
}
const fermer = () => fenetre.value?.close()
</script>
