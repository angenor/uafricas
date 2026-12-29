<script setup lang="ts">
/** Les étagères : un groupe, une niche, la planche sous chaque rangée. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ titres: CarteLibrafrica[], rang: string }>()
const { t } = useI18n()
const { nommer, nomPays, lien } = useLibrafrica()

const cleDe = (c: CarteLibrafrica) => ({ rayon: c.rayon, famille: c.famille, pays: c.territoires[0], garde: c.garde_a, forme: c.forme }[props.rang] ?? (props.rang === 'domaine' ? c.domaine : null)) ?? ''
const nomDe = (cle: string) => {
  if (!cle) return t('librafrica.rangs.a_classer')
  if (props.rang === 'pays') return nomPays(cle)
  if (props.rang === 'garde') return cle
  if (props.rang === 'forme') return t(`librafrica.formes.${cle}`)
  return nommer(({ rayon: 'rayons', famille: 'familles' } as const)[props.rang as 'rayon'] ?? 'domaines', cle)
}
/** Le serveur donne les groupes dans l'ordre : ils se suivent. */
const groupes = computed(() => {
  const g = new Map<string, CarteLibrafrica[]>()
  for (const c of props.titres) g.set(cleDe(c), [...(g.get(cleDe(c)) ?? []), c])
  return [...g].map(([cle, liste]) => ({ cle, liste }))
})
</script>

<template>
  <section v-for="g in groupes" :key="g.cle" class="lib-niche mt-[18px] overflow-hidden rounded-lg px-3 pt-5 pb-1.5 md:px-5">
    <h2 v-if="rang" class="mb-3.5 flex items-center gap-2.5 font-(family-name:--font-af-titre) text-[23px] leading-tight">
      <LibrafricaIcone v-if="rang === 'domaine' && g.cle" :nom="g.cle" />{{ nomDe(g.cle) }}
    </h2>
    <div class="lib-planches -mx-3 grid px-3 md:-mx-5 md:px-5">
      <NuxtLink v-for="c in g.liste" :key="c.ref" :to="lien(c)" class="group flex min-w-0 flex-col items-start px-2 pt-3">
        <span class="flex h-[199px] w-[136px] max-w-full items-end md:w-[151px]"><LibrafricaCouverture :titre="c" class="origin-bottom transition-transform duration-200 group-hover:-translate-y-2 group-hover:-rotate-1 motion-reduce:transform-none" /></span>
        <b class="mt-4 line-clamp-2 leading-[1.2] font-semibold group-hover:underline">{{ c.titre_court ?? c.titre }}</b>
        <small v-if="c.cote" class="mt-1 font-mono text-[13px] leading-tight font-semibold" dir="ltr">{{ c.cote }}</small>
      </NuxtLink>
    </div>
  </section>
</template>

<style scoped>
.lib-niche { background: color-mix(in srgb, var(--n) 82%, transparent); }
/* Chaque rangée fait 316 px ; la planche passe juste sous les livres. */
.lib-planches {
  grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
  grid-auto-rows: 316px;
  background: repeating-linear-gradient(transparent 0 211px, var(--p) 211px 221px, transparent 221px 316px);
}
@media (min-width: 768px) { .lib-planches { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); } }
</style>
