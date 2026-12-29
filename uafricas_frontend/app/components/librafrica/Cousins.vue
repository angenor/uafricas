<script setup lang="ts">
/** « Les travaux cousins » : un même sujet étudié ailleurs, relié sur la carte. La liste dit la même chose que la carte. */
const { t } = useI18n()
const route = useRoute()
const { classement, nommer, nomType, nomLieu, lien, lienPays, chargerTitres } = useLibrafrica()
const demande = computed(() => (typeof route.query.domaine === 'string' ? route.query.domaine : ''))
/** Les deux lectures ensemble : sans domaine choisi, le plus fourni s'ouvre, dès le rendu du serveur. */
const { data, status } = useAsyncData('librafrica-cousins', async () => {
  const tous = await chargerTitres({})
  const domaine = demande.value || (Object.entries(tous.comptes.domaines).sort((a, b) => b[1] - a[1])[0]?.[0] ?? '')
  const eux = domaine ? await chargerTitres({ domaine }) : null
  return { total: tous.total, domaines: tous.comptes.domaines, domaine, titres: eux?.titres ?? [], pays: eux?.comptes.pays ?? {} }
}, { watch: [demande] })
const comptes = computed<Record<string, number>>(() => data.value?.domaines ?? {})
const domaine = computed(() => demande.value || data.value?.domaine)
const titres = computed(() => data.value?.titres ?? [])
const nombres = computed(() => data.value?.pays ?? {})
/** Un trait par paire de pays : deux travaux de Kinshasa n'en font qu'un. */
const liens = computed(() => {
  const pays = [...new Set(titres.value.flatMap(c => c.territoires.slice(0, 1)))]
  return pays.flatMap((a, i) => pays.slice(i + 1).map(b => [a, b] as const)).slice(0, 60)
})
useHead({ title: () => `${t('librafrica.activites.nom.cousins')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.texte.cousins') })
</script>

<template>
  <LibrafricaEnTete cle="cousins" etapes :titre="t('librafrica.activites.nom.cousins')" :texte="t('librafrica.cousins.texte')">
    <LibrafricaRienEncore v-if="data && !data.total" />
    <template v-else>
      <div class="-mt-2 flex flex-wrap gap-2" role="group" :aria-label="t('librafrica.filtres.domaine')">
        <NuxtLink v-for="d in classement?.domaines ?? []" :key="d.cle" replace :to="{ path: route.path, query: { vue: 'cousins', domaine: d.cle } }" :aria-current="domaine === d.cle ? 'true' : undefined" :aria-disabled="!comptes[d.cle] || undefined" :tabindex="comptes[d.cle] ? undefined : -1" class="flex min-h-11 items-center gap-2.5 rounded border border-af-bordure bg-af-surface px-3.5 py-1.5 hover:border-af-chocolat aria-disabled:pointer-events-none aria-disabled:opacity-45 aria-[current=true]:border-af-chocolat aria-[current=true]:bg-af-chocolat aria-[current=true]:text-af-surface"><LibrafricaIcone :nom="d.cle" />{{ nommer('domaines', d.cle) }}<small class="font-semibold">{{ comptes[d.cle] ?? 0 }}</small></NuxtLink>
      </div>
      <div class="mt-[30px] grid items-start gap-[26px] lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
        <div class="overflow-hidden rounded-lg border border-af-bordure p-1.5"><LibrafricaCarte cadre="338 350 312 258" haiti clair :nombres="nombres" :liens="liens" @pays="navigateTo(lienPays($event))" /></div>
        <ul class="grid content-start gap-2.5" :aria-busy="status === 'pending'" aria-live="polite">
          <li v-for="c in titres" :key="c.ref"><NuxtLink :to="lien(c)" class="group grid grid-cols-[58px_minmax(0,1fr)] items-center gap-[18px] rounded-lg bg-af-sable p-3 pe-[18px]"><LibrafricaCouverture :titre="c" /><span class="min-w-0 wrap-anywhere"><b class="block text-[18px] leading-snug group-hover:text-af-chocolat">{{ c.titre_court ?? c.titre }}</b><small class="text-base text-af-atone">{{ [nomType(c), nomLieu(c)].filter(Boolean).join(', ') }}</small></span></NuxtLink></li>
        </ul>
      </div>
      <p v-if="titres.length === 1" class="mt-5 text-[18px]">{{ t('librafrica.cousins.seul') }}</p>
    </template>
  </LibrafricaEnTete>
</template>
