<script setup lang="ts">
/** L'accord signé, mot pour mot, à imprimer. */
import type { DepotLibrafrica } from '~/composables/useDepotLibrafrica'

const props = defineProps<{ numero: string }>()
const { t } = useI18n()
const { formaterDateHeure } = useFormatLocale()
const userStore = useUserStore()
const { redirigerVersConnexion, initAuth } = useAuth()
const { lireDepot } = useDepotLibrafrica()
const depot = shallowRef<DepotLibrafrica | null>()
onMounted(async () => {
  await initAuth()
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  depot.value = await lireDepot(props.numero).catch(() => null)
})
const imprimer = () => window.print()
</script>

<template>
  <div class="mx-auto w-full max-w-[860px] px-4 py-7 md:px-6 print:max-w-none print:p-0">
    <h1 v-if="depot === null" class="font-(family-name:--font-af-titre) text-[32px] text-af-chocolat-fonce">{{ t('librafrica.depot.absent') }}</h1>
    <template v-else-if="depot">
      <div class="mb-5 flex flex-wrap items-center justify-between gap-3 print:hidden">
        <p class="[overflow-wrap:anywhere]">{{ t('librafrica.depot.gardez_copie', { courriel: depot.courriel }) }}</p>
        <div class="flex flex-wrap gap-3"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { depot: depot.numero } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.depot.mon_depot') }}</NuxtLink><button type="button" :class="BOUTON_PLEIN_LIBRAFRICA" @click="imprimer">{{ t('librafrica.depot.imprimer') }}</button></div>
      </div>
      <article class="rounded-lg border border-af-bordure bg-af-surface px-5 py-8 md:px-14 md:py-12 print:border-0 print:p-0">
        <LibrafricaDepotTexte :accord="depot.accord" />
        <div class="mt-[30px] flex flex-wrap gap-x-[50px] gap-y-4 border-t-2 border-af-chocolat pt-4"><div><small class="block text-af-atone">{{ t('librafrica.depot.signe_par') }}</small><b class="font-(family-name:--font-af-titre) text-[30px] leading-tight font-normal text-af-chocolat-fonce">{{ depot.nom }}</b></div><div><small class="block text-af-atone">{{ t('librafrica.depot.le') }}</small>{{ formaterDateHeure(depot.signe_le) }}</div></div>
        <footer class="mt-6 border-t border-af-bordure pt-3.5 text-[15px] text-af-atone [overflow-wrap:anywhere]">{{ t('librafrica.depot.depot_no', { numero: depot.numero }) }}<br>{{ t('librafrica.depot.empreinte') }} {{ depot.empreinte }}</footer>
      </article>
    </template>
  </div>
</template>
