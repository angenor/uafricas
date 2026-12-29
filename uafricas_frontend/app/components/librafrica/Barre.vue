<script setup lang="ts">
/** Nom de l'application, ses entrées, « Partager ». Une entrée paraît quand son écran existe. */
const props = defineProps<{ ecran: 'accueil' | 'bibliotheque' | 'pays' | 'fiche' | 'depot' | 'contributions' | 'copies' | 'demandes' | 'sujet' | 'adopter' | 'reprendre' | 'activites' | 'deviner' | 'clair' | 'cousins' | 'vrai' | 'concours' | 'partage' | 'langue' | 'cherche' | 'perdu' | 'seconde', sansPartage?: boolean }>()
/** « Que cherchez-vous ? » a deux écrans sous une seule entrée. */
const actif = computed(() => (props.ecran === 'cherche' || props.ecran === 'perdu' ? 'demandes' : props.ecran === 'cahier' ? 'projets' : props.ecran))
defineEmits<{ partager: [], quoi: [] }>()
const { t } = useI18n()
const router = useRouter()
const route = useRoute()
const sousEcran = computed(() => Object.keys(route.query).length > 0)
const ENTREES = [['bibliotheque', 'ntrav', 'etageres'], ['activites', 'nact', 'activites'], ['demandes', 'nques', 'demandes'], ['projets', 'nproj', 'projets']] as const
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
      <nav class="hidden flex-1 gap-1.5 md:flex md:ps-6" :aria-label="t('librafrica.barre.menu')">
        <NuxtLink v-for="[cle, icone, vue] in ENTREES" :key="cle" :to="{ path: '/bibliotheque/numerique', query: { vue } }" :aria-current="actif === cle ? 'page' : undefined" class="flex items-center gap-2.5 rounded-lg py-1.5 ps-1.5 pe-4 font-(family-name:--font-af-titre) text-[18px] text-af-chocolat-fonce hover:bg-af-sable aria-[current=page]:bg-af-sable">
          <LibrafricaIcone :nom="icone" class="box-content size-6 rounded-full p-2" :class="actif === cle ? 'bg-af-chocolat text-af-surface' : 'bg-af-or text-af-encre'" />{{ t(`librafrica.barre.${cle}`) }}
        </NuxtLink>
      </nav>
      <button v-if="!sansPartage" type="button" class="ms-auto inline-flex min-h-[46px] items-center gap-2 rounded bg-af-chocolat px-3 font-semibold text-af-surface hover:bg-af-chocolat-fonce md:px-[18px]" @click="$emit('partager')">
        <LibrafricaIcone nom="npart" class="size-[22px] max-[380px]:hidden" />{{ t('librafrica.barre.partager') }}
      </button>
    </div>
    <nav class="fixed inset-x-0 bottom-0 z-[940] grid auto-cols-fr grid-flow-col border-t border-af-bordure bg-af-surface pb-[env(safe-area-inset-bottom)] md:hidden" :aria-label="t('librafrica.barre.menu')">
      <NuxtLink v-for="[cle, icone, vue] in ENTREES" :key="cle" :to="{ path: '/bibliotheque/numerique', query: { vue } }" :aria-current="actif === cle ? 'page' : undefined" class="grid h-[68px] content-center justify-items-center gap-0.5 text-[14px] font-semibold text-af-chocolat-fonce">
        <LibrafricaIcone :nom="icone" class="box-content size-5 rounded-full p-1.5" :class="actif === cle ? 'bg-af-chocolat text-af-surface' : 'bg-af-or text-af-encre'" />{{ t(`librafrica.barre.${cle}`) }}
      </NuxtLink>
    </nav>
  </div>
</template>
