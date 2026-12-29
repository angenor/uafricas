<script setup lang="ts">
/** Sa place : le titre entre ses vrais voisins de cote, puis sa cote et son code QR. */
import type { CarteLibrafrica, FicheLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ fiche: FicheLibrafrica }>()
const { t } = useI18n()
const { nommer, nomDomaine, couleurs, lien, adresse } = useLibrafrica()

const HAUTEURS = [178, 196, 166, 188, 172]
const dos = (c: CarteLibrafrica, k: number, n: number) => {
  const an = c.annee ?? 0
  return {
    c, n,
    style: { background: couleurs(c)?.fond, color: couleurs(c)?.encre, height: `${HAUTEURS[(an + k) % 5]}px`, width: `${40 + (an % 3) * 5}px` },
    cote: c.cote?.split(' ').slice(0, 3) ?? [],
  }
}
const avant = computed(() => props.fiche.avant.map((c, k, l) => dos(c, k, l.length - k)))
const apres = computed(() => props.fiche.apres.map((c, k) => dos(c, k + 2, k + 1)))
/** Les plus éloignés s'effacent quand l'étagère rétrécit. */
const visible = (n: number) => (n > 4 ? 'hidden' : n > 3 ? 'hidden lg:block' : n > 1 ? 'hidden sm:block' : 'block')

const infos = computed(() => [
  { cle: 'rayon', icone: props.fiche.domaine ?? 'nlib', texte: [props.fiche.rayon && nommer('rayons', props.fiche.rayon), nomDomaine(props.fiche)].filter(Boolean).join(', ') },
  { cle: 'forme', icone: `forme-${props.fiche.forme}`, texte: t(`librafrica.formes.${props.fiche.forme}`) },
  { cle: 'ou', icone: 'dev', texte: props.fiche.document ? t('librafrica.place.sur_librafrica') : (props.fiche.depot ?? t('librafrica.place.en_bibliotheque')) },
].filter(x => x.texte))
</script>

<template>
  <section class="rounded-lg border border-af-bordure bg-af-surface px-4 py-[22px] md:p-7">
    <h2 class="mb-5 text-[25px] md:text-[28px]">{{ t('librafrica.place.titre') }}</h2>
    <div v-if="fiche.cote" class="lib-etagere flex items-end justify-center gap-1 overflow-hidden rounded-t-lg px-[18px] pt-[34px]" dir="ltr">
      <NuxtLink v-for="d in avant" :key="d.c.ref" :to="lien(d.c)" :aria-label="d.c.titre_court ?? d.c.titre" :title="d.c.titre_court ?? d.c.titre" class="lib-dos" :class="visible(d.n)" :style="d.style"><span>{{ d.c.titre_court ?? d.c.titre }}</span><small aria-hidden="true"><template v-for="x in d.cote" :key="x">{{ x }}<br></template></small></NuxtLink>
      <div class="relative mx-3 w-[138px] shrink-0 md:w-[158px]"><LibrafricaCouverture :titre="fiche" class="outline-4 outline-af-or" /><b class="absolute -top-[17px] left-1/2 -translate-x-1/2 rounded-full bg-af-or px-4 py-1 font-(family-name:--font-af-titre) text-[17px] font-normal text-af-encre">{{ t('librafrica.place.ici') }}</b></div>
      <NuxtLink v-for="d in apres" :key="d.c.ref" :to="lien(d.c)" :aria-label="d.c.titre_court ?? d.c.titre" :title="d.c.titre_court ?? d.c.titre" class="lib-dos" :class="visible(d.n)" :style="d.style"><span>{{ d.c.titre_court ?? d.c.titre }}</span><small aria-hidden="true"><template v-for="x in d.cote" :key="x">{{ x }}<br></template></small></NuxtLink>
    </div>
    <div class="grid items-center justify-items-start gap-6 rounded-b-lg bg-af-fond px-[22px] py-5 sm:grid-cols-[120px_minmax(0,1fr)] xl:grid-cols-[132px_minmax(0,1fr)_auto]" :class="{ 'rounded-t-lg': !fiche.cote }">
      <NuxtLink :to="lien(fiche, 'etiquette')" class="w-[140px] sm:w-full" :aria-label="t('librafrica.place.agrandir')"><LibrafricaCodeQr :texte="adresse(fiche)" :marge="2" /></NuxtLink>
      <div>
        <p class="mb-3 font-mono text-[21px] font-semibold text-af-chocolat md:text-[25px]" dir="ltr">{{ fiche.cote ?? t('librafrica.place.sans_cote') }}</p>
        <ul class="grid gap-2">
          <li v-for="i in infos" :key="i.cle" class="flex items-center gap-3 leading-tight font-semibold"><LibrafricaIcone :nom="i.icone" class="text-af-chocolat" /><span><small class="block text-[14px] font-normal text-af-atone">{{ t(`librafrica.place.${i.cle}`) }}</small>{{ i.texte }}</span></li>
        </ul>
      </div>
      <NuxtLink :to="lien(fiche, 'etiquette')" class="inline-flex min-h-[46px] items-center rounded border border-af-atone-2 bg-af-surface px-[18px] font-semibold hover:border-af-chocolat sm:col-span-2 xl:col-span-1">{{ t('librafrica.place.imprimer') }}</NuxtLink>
    </div>
  </section>
</template>

<style scoped>
/* Le mur de banco et sa planche, comme dans la salle. */
.lib-etagere { background: var(--color-af-sable-fonce); border-bottom: 14px solid var(--color-af-chocolat-fonce); }
.lib-dos { position: relative; flex: none; border-radius: 4px 4px 0 0; transition: transform .2s; }
.lib-dos:hover, .lib-dos:focus-visible { transform: translateY(-12px); }
.lib-dos span { position: absolute; inset: 12px 0 56px; margin: auto; writing-mode: vertical-rl; transform: rotate(180deg); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; line-height: 1.1; font-family: var(--font-af-titre); font-size: 15px; width: 1.2em; }
.lib-dos small { position: absolute; inset: auto 3px 7px; padding: 3px 0; border-radius: 4px; background: var(--color-af-surface); color: var(--color-af-encre); text-align: center; font: 600 10.5px/1.2 ui-monospace, Consolas, monospace; }
@media (prefers-reduced-motion: reduce) { .lib-dos { transition: none; } }
</style>
