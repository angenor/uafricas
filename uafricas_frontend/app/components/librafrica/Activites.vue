<script setup lang="ts">
/** « Faire vivre un travail » : les activités, toutes ou celles d'un profil. Une activité paraît quand son écran existe. */
const { t, te } = useI18n()
const route = useRoute()
const avec = computed(() => (PROFILS_LIBRAFRICA.find(p => p === route.query.avec) ?? ''))
const groupes = computed(() => ACTIVITES_LIBRAFRICA.map(g => ({
  cle: g.cle,
  liste: zigzagLibrafrica(g.activites),
})))
const choisies = computed(() => ACTIVITES_LIBRAFRICA.flatMap(g => g.activites).filter(a => (a.profils as readonly string[]).includes(avec.value)))
const vers = (vue: string) => ({ path: route.path, query: { vue } })
const nomProfil = (p: string) => t(`librafrica.activites.profil.${p || 'tout'}`)
useHead({ title: () => `${t('librafrica.activites.titre')} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.activites.meta') })
const H2 = 'mb-[18px] font-(family-name:--font-af-titre) text-[27px] leading-tight md:text-[30px]'
const GRILLE = 'grid gap-5 sm:grid-cols-2 lg:grid-cols-3'
</script>

<template>
  <div class="pb-[70px]">
    <header class="bg-af-chocolat pt-[30px] pb-[84px] text-af-surface md:pt-[46px] md:pb-[92px]">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <h1 class="font-(family-name:--font-af-titre) text-[clamp(38px,5vw,62px)] leading-[1.06]">{{ t('librafrica.activites.titre') }}</h1>
        <p id="lib-vous" class="mt-3 mb-[18px] text-[21px]">{{ t('librafrica.activites.vous') }}</p>
        <div class="-mx-4 flex gap-2 overflow-x-auto px-4 pb-1 md:mx-0 md:flex-wrap md:overflow-visible md:px-0" role="group" aria-labelledby="lib-vous">
          <NuxtLink v-for="p in ['', ...PROFILS_LIBRAFRICA]" :key="p" replace :to="{ path: route.path, query: { vue: 'activites', ...(p ? { avec: p } : {}) } }" :aria-current="avec === p ? 'true' : undefined" class="group flex shrink-0 items-center gap-2.5 rounded-full bg-af-chocolat-fonce py-1.5 ps-1.5 pe-5 font-(family-name:--font-af-titre) text-[19px] hover:bg-af-encre aria-[current=true]:bg-af-or aria-[current=true]:text-af-chocolat-fonce">
            <LibrafricaIcone :nom="p || 'vue-couvertures'" class="box-content size-6 rounded-full bg-af-or p-2.5 text-af-chocolat-fonce group-aria-[current=true]:bg-af-surface" />{{ nomProfil(p) }}
          </NuxtLink>
        </div>
      </div>
    </header>
    <div class="relative mx-auto -mt-[62px] max-w-[1160px] px-4 md:px-6">
      <template v-if="avec">
        <h2 :class="H2" class="text-af-surface" aria-live="polite">{{ t('librafrica.activites.pour', { n: choisies.length, qui: t(`librafrica.activites.pour_qui.${avec}`) }, choisies.length) }}</h2>
        <div :class="GRILLE"><LibrafricaCarteActivite v-for="a in choisies" :key="a.cle" :activite="a" :to="vers(a.vue)" /></div>
      </template>
      <template v-else>
        <section v-for="(g, i) in groupes" :key="g.cle" :class="i ? 'pt-[46px]' : ''">
          <h2 :class="[H2, i ? 'text-af-chocolat-fonce' : 'text-af-surface']">{{ t(`librafrica.activites.groupe.${g.cle}`) }}</h2>
          <div :class="GRILLE"><LibrafricaCarteActivite v-for="a in g.liste" :key="a.cle" :activite="a" :to="vers(a.vue)" :grande="a.grande" /></div>
        </section>
      </template>
      <LibrafricaBandeAfricalive />
    </div>
  </div>
</template>
