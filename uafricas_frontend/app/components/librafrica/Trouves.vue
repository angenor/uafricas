<script setup lang="ts">
/** Résultats d'une recherche : où le mot apparaît, la phrase, la forme, l'accès. */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

defineProps<{ titres: CarteLibrafrica[], racines: string[] }>()
const { t } = useI18n()
const { nomType, nomLieu, lien } = useLibrafrica()
</script>

<template>
  <div class="grid gap-3.5">
    <article v-for="c in titres" :key="c.ref" class="grid grid-cols-[72px_minmax(0,1fr)] items-start gap-3.5 rounded-lg bg-af-surface p-3.5 text-af-encre md:grid-cols-[104px_minmax(0,1fr)_auto] md:gap-[22px] md:px-5 md:py-[18px]">
      <NuxtLink :to="lien(c)" tabindex="-1" aria-hidden="true"><LibrafricaCouverture :titre="c" /></NuxtLink>
      <div class="min-w-0">
        <p class="flex flex-wrap gap-x-3 text-af-atone">{{ [nomType(c), c.annee].filter(Boolean).join(', ') }}<span v-if="c.cote" class="font-mono text-[14px] font-semibold text-af-chocolat" dir="ltr">{{ c.cote }}</span></p>
        <h3 class="mt-0.5 mb-1 font-(family-name:--font-af-titre) text-[21px] leading-tight md:text-[25px]"><NuxtLink :to="lien(c)" class="text-af-chocolat-fonce hover:underline"><LibrafricaSurligne :texte="c.titre_court ?? c.titre" :racines="racines" /></NuxtLink></h3>
        <p class="mb-2"><b v-if="c.auteurs"><LibrafricaSurligne :texte="c.auteurs" :racines="racines" /></b><template v-if="c.auteurs && nomLieu(c)"> · </template><LibrafricaSurligne :texte="nomLieu(c)" :racines="racines" /></p>
        <p v-if="c.trouvaille?.passage" class="line-clamp-3"><LibrafricaSurligne :texte="c.trouvaille.passage" :racines="racines" /></p>
        <p v-if="c.trouvaille" class="mt-2 text-af-atone">
          {{ c.trouvaille.voisin || !c.trouvaille.ou.length ? t('librafrica.recherche.voisin') : t('librafrica.recherche.trouve_dans', { ou: c.trouvaille.ou.slice(0, 3).map(o => t(`librafrica.recherche.ou.${o}`)).join(', ') }) }}
        </p>
      </div>
      <div class="col-start-2 flex flex-wrap gap-2 text-[15px] font-semibold md:col-start-3 md:grid md:justify-items-end">
        <span class="inline-flex items-center gap-2 rounded-full bg-af-fond px-3 py-1"><LibrafricaIcone :nom="`forme-${c.forme}`" class="size-[18px]" />{{ t(`librafrica.formes.${c.forme}`) }}</span>
        <span class="rounded-full px-3 py-1" :class="c.acces === 'bibliotheque' ? 'bg-af-sable text-af-chocolat-fonce' : 'bg-af-vert/10 text-af-encre'">{{ t(`librafrica.acces.court.${c.acces}`) }}</span>
      </div>
    </article>
  </div>
</template>
