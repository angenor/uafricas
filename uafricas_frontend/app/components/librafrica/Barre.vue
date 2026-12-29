<script setup lang="ts">
/** Nom de l'application, ses entrées, « Partager ». Une entrée paraît quand son écran existe. */
defineProps<{ ecran: 'accueil' | 'bibliotheque' | 'pays' | 'fiche' | 'depot' | 'contributions' | 'copies', sansPartage?: boolean }>()
defineEmits<{ partager: [], quoi: [] }>()
const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const sousEcran = computed(() => Object.keys(route.query).length > 0)
const BIBLIOTHEQUE = { path: '/bibliotheque/numerique', query: { vue: 'etageres' } }
const revenir = () => (window.history.state?.back ? router.back() : navigateTo(sousEcran.value ? { path: route.path } : '/bibliotheques'))
</script>

<template>
  <div class="sticky top-(--spacing-af-barre) z-20 border-b border-af-bordure bg-af-surface print:hidden">
    <div class="mx-auto flex min-h-[70px] max-w-[1160px] items-center gap-2 px-4 md:min-h-[78px] md:gap-[18px] md:px-6">
      <button type="button" class="grid size-[42px] shrink-0 place-items-center rounded-full border border-af-atone-2 text-af-chocolat-fonce hover:border-af-chocolat md:size-[46px] rtl:-scale-x-100" :aria-label="t('commun.actions.retour')" @click="revenir">
        <LibrafricaIcone nom="retour" class="size-5" />
      </button>
      <div class="flex shrink-0 flex-col items-start">
        <NuxtLink :to="{ path: '/bibliotheque/numerique' }" class="font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce md:text-[26px]" translate="no">Librafrica</NuxtLink>
        <button type="button" class="-my-1 py-1 text-[15px] leading-tight text-af-atone hover:text-af-chocolat hover:underline" @click="$emit('quoi')">{{ t('librafrica.barre.quoi') }}</button>
      </div>
      <nav class="hidden flex-1 md:flex md:ps-6" :aria-label="t('librafrica.barre.menu')">
        <NuxtLink :to="BIBLIOTHEQUE" :aria-current="ecran === 'bibliotheque' ? 'page' : undefined" class="group flex items-center gap-2.5 rounded-lg hover:bg-af-sable aria-[current=page]:bg-af-sable py-1.5 ps-1.5 pe-4 font-(family-name:--font-af-titre) text-[18px] text-af-chocolat-fonce">
          <LibrafricaIcone nom="ntrav" class="box-content size-6 rounded-full p-2" :class="ecran === 'bibliotheque' ? 'bg-af-chocolat text-af-surface' : 'bg-af-or text-af-encre'" />{{ t('librafrica.barre.bibliotheque') }}
        </NuxtLink>
      </nav>
      <NuxtLink v-if="ecran !== 'bibliotheque'" :to="BIBLIOTHEQUE" class="ms-auto grid size-[42px] shrink-0 place-items-center rounded-full bg-af-or text-af-encre md:hidden" :aria-label="t('librafrica.barre.bibliotheque')"><LibrafricaIcone nom="ntrav" /></NuxtLink>
      <button v-if="!sansPartage" type="button" class="inline-flex min-h-[46px] items-center gap-2 rounded bg-af-chocolat px-3 font-semibold text-af-surface hover:bg-af-chocolat-fonce md:px-[18px]" @click="$emit('partager')" :class="{ 'ms-auto': ecran === 'bibliotheque', 'md:ms-auto': true }">
        <LibrafricaIcone nom="npart" class="size-[22px] max-[380px]:hidden" />{{ t('librafrica.barre.partager') }}
      </button>
    </div>
  </div>
</template>
