<script setup lang="ts">
import { PROJETS_AFRICANS } from '~/utils/projetsAfricans'

/** Un des dix projets d'Africans World : problèmes, objectifs, solutions, initiatives. */
definePageMeta({ layout: false })

const route = useRoute()
const { t, locale } = useI18n()
const { langueTextes, chargerTextes } = useProjetsAfricans()

const rang = PROJETS_AFRICANS.findIndex(p => p.slug === route.params.projet)
const projet = PROJETS_AFRICANS[rang]
if (!projet) throw createError({ statusCode: 404, statusMessage: 'Projet introuvable', fatal: true })

const { data: texte } = await useAsyncData(
  `projet-africans-${projet.slug}`,
  async () => (await chargerTextes()).projets[rang],
  { watch: [locale] },
)

const nomCourt = computed(() => t(`menu.projets.p${projet.numero}`))

const sections = computed(() => texte.value
  ? (['problemes', 'objectifs', 'solutions'] as const).map(id => ({ id, groupes: texte.value![id] }))
  : [])

useHead({
  title: () => `${nomCourt.value} : AfricanS`,
  meta: [{ name: 'description', content: () => texte.value?.objectifs[0]?.points[0] ?? '' }],
})
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: t('menu.apps.dix_projets.label'), vers: '/africanphonie' }, { libelle: nomCourt }]" />
    </template>

    <article v-if="texte">
      <header class="border-b border-af-bordure pb-6">
        <p class="text-[14px]/[1.4] text-af-atone tabular-nums">{{ t('menu.projets.rang', { numero: projet.numero, total: PROJETS_AFRICANS.length }) }}</p>
        <h1 class="mt-1 text-[24px]/[1.25] sm:text-[32px]/[1.25]" :lang="langueTextes" dir="auto">{{ texte.titre }}</h1>
      </header>

      <section v-for="section in sections" :key="section.id" class="mt-8">
        <h2 class="text-[20px]/[1.3] sm:text-[24px]/[1.3]">{{ t(`menu.projets.${section.id}`) }}</h2>
        <div :lang="langueTextes" dir="auto">
          <template v-for="(groupe, i) in section.groupes" :key="i">
            <h3 v-if="groupe.titre" class="mt-5 text-[17px]/[1.4]">{{ groupe.titre }}</h3>
            <ul class="mt-3 list-disc space-y-2 ps-5 text-[16px]/[1.6] text-af-corps marker:text-af-chocolat">
              <li v-for="point in groupe.points" :key="point">{{ point }}</li>
            </ul>
          </template>
        </div>
      </section>

      <section v-if="texte.initiatives.length" class="mt-8">
        <h2 class="text-[20px]/[1.3] sm:text-[24px]/[1.3]">{{ t('menu.projets.initiatives') }}</h2>
        <ul class="mt-3 divide-y divide-af-bordure rounded-lg border border-af-bordure bg-af-surface" :lang="langueTextes" dir="auto">
          <li v-for="initiative in texte.initiatives" :key="initiative.texte" class="px-4 py-3.5">
            <p v-if="initiative.nom" class="flex flex-wrap items-baseline gap-x-2">
              <NuxtLink v-if="initiative.vers" :to="initiative.vers" class="text-[16px]/[1.4] font-semibold text-af-chocolat hover:underline">{{ initiative.nom }}</NuxtLink>
              <span v-else class="text-[16px]/[1.4] font-semibold text-af-encre">{{ initiative.nom }}</span>
              <span v-if="initiative.annee" class="text-[13px]/[1.4] text-af-atone tabular-nums">Africans World ® {{ initiative.annee }}</span>
            </p>
            <p class="text-[15px]/[1.5] text-af-corps">{{ initiative.texte }}</p>
          </li>
        </ul>
      </section>
    </article>

    <template #rail>
      <AfricansPanneau :titre="t('menu.projets.servi_par')">
        <AfricansApplicationsProjet :ids="projet.applications" />
      </AfricansPanneau>
      <AfricansPanneau :titre="t('menu.apps.dix_projets.label')">
        <ol class="space-y-2.5">
          <li v-for="p in PROJETS_AFRICANS" :key="p.numero" class="flex gap-2 text-[14px]/[1.4]">
            <span class="w-5 shrink-0 text-af-atone tabular-nums">{{ p.numero }}</span>
            <NuxtLink
              :to="`/africanphonie/${p.slug}`"
              class="hover:text-af-chocolat hover:underline"
              :class="p.numero === projet.numero ? 'font-bold text-af-chocolat' : 'text-af-encre'"
            >{{ t(`menu.projets.p${p.numero}`) }}</NuxtLink>
          </li>
        </ol>
      </AfricansPanneau>
    </template>
  </NuxtLayout>
</template>
