<script setup lang="ts">
/**
 * L'accueil : partager d'abord, chercher juste après, puis ce que l'on peut
 * faire d'un travail, et la porte des projets.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

const emit = defineEmits<{ partager: [], grandPartage: [visible: boolean] }>()
const { t } = useI18n()
const { classement, nommer, nomPays, nomType, nomLieu, lieuCourt, lien, lienPays, chargerTitres } = useLibrafrica()
const { data } = useAsyncData('librafrica-tous', () => chargerTitres({}))
const { lireDevinettes, lireConcours } = useJeuxLibrafrica()
const { data: devinettes } = useAsyncData('librafrica-deviner', lireDevinettes)
const { chargerQuestions } = useQuestionsLibrafrica()
const { data: questions, refresh: relireQuestions } = useAsyncData('librafrica-accueil-questions', async () => (await chargerQuestions({})).questions.slice(0, 3))
const toutes = ACTIVITES_LIBRAFRICA.flatMap(g => g.activites)
const nombreActivites = toutes.length
const activites = zigzagLibrafrica(['seconde', 'adopter', 'langue', 'deviner', 'clair', 'cousins'].flatMap(c => toutes.filter(a => a.cle === c)))
/** Le titre le mieux compris le mois dernier, s'il y a eu assez de votes. */
const { data: concours } = useAsyncData('librafrica-gagnant', async () => ({ gagnant: (await lireConcours()).gagnant }))
const titres = computed(() => data.value?.titres ?? [])
/** Deux études commandées, l'une après l'autre. */
const voisines = computed(() => titres.value.filter(c => c.famille === 'commande').slice(0, 2).reverse())
const bibliotheque = (query: Record<string, string> = {}) => ({ path: '/bibliotheque/numerique', query: { ...query, vue: 'etageres' } })

/** Les pays qui ont des titres d'abord, puis ceux de la maquette. */
const pays = computed(() => {
  const avec = [...(classement.value?.territoires ?? [])].filter(x => x.titres).sort((a, b) => b.titres - a.titres).map(x => x.code)
  return [...new Set([...avec, 'SN', 'CD', 'HT', 'ML'])].slice(0, 4).map(code => ({ code, n: data.value?.comptes.pays[code] ?? 0 }))
})

// ─── Les voyages de la carte ────────────────────────────────────────────────
/** Les titres gardés ailleurs, dans une ville que la carte connaît. */
const voyageurs = computed(() => titres.value.filter(c => c.garde_a && c.garde_a !== c.lieu && VILLES_LIBRAFRICA[c.garde_a] && c.territoires[0]
  && (c.territoires[0].toLowerCase() in AFRIQUE_LIBRAFRICA || c.territoires[0] === 'HT')))
const voyages = computed(() => voyageurs.value.map(c => ({
  cle: c.ref, de: c.garde_a!, pays: c.territoires[0]!,
  vers: c.carte_x != null && c.carte_y != null ? [c.carte_x, c.carte_y] as const : undefined,
})))
const tournee = computed(() => [...new Map(voyageurs.value.map(c => [c.territoires[0], c])).values()].slice(0, 8))
const rang = ref(0)
const montre = computed<CarteLibrafrica | undefined>(() => tournee.value[rang.value % (tournee.value.length || 1)])
const pause = ref(false)
let horloge: ReturnType<typeof setInterval> | undefined

// ─── Un seul « Partager » à la fois ─────────────────────────────────────────
const grand = ref<HTMLElement>()
let guetteur: IntersectionObserver | undefined
onMounted(() => {
  if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) horloge = setInterval(() => { if (!pause.value && !document.hidden) rang.value++ }, 4600)
  guetteur = new IntersectionObserver(([e]) => emit('grandPartage', !!e?.isIntersecting), { rootMargin: '-140px 0px 0px' })
  if (grand.value) guetteur.observe(grand.value)
})
onBeforeUnmount(() => { clearInterval(horloge); guetteur?.disconnect(); emit('grandPartage', false) })

// ─── À qui cela sert ────────────────────────────────────────────────────────
const metier = ref('')
const { data: pour, execute } = useAsyncData('librafrica-metier', () => chargerTitres({ metier: metier.value }), { immediate: false })
const choisirMetier = (m: string) => { metier.value = metier.value === m ? '' : m; if (metier.value) { pour.value = undefined as never; execute() } }
const phrases = computed(() => (pour.value?.titres ?? []).filter(c => c.ligne).slice(0, 3))
const general = computed(() => classement.value?.metiers.find(m => m.cle === metier.value)?.ligne_par_defaut)

/** L'étagère : un titre par pays, les couvertures les plus variées. */
const etagere = computed(() => {
  const type = (c: CarteLibrafrica) => classement.value?.types.find(x => x.cle === c.type)
  const pris: CarteLibrafrica[] = []
  const neuf = (c: CarteLibrafrica, cle: (x: CarteLibrafrica) => string | undefined) => !pris.some(x => cle(x) === cle(c))
  const prendre = (garder: (c: CarteLibrafrica) => boolean) => { for (const c of titres.value) if (pris.length < 6 && c.type && !pris.includes(c) && garder(c)) pris.push(c) }
  prendre(c => neuf(c, x => type(x)?.famille) && neuf(c, x => x.territoires[0]))
  prendre(c => neuf(c, x => x.territoires[0]))
  prendre(() => true)
  return pris
})
const HISTOIRE = ['1', '2', '3'] as const
const TITRE = 'font-(family-name:--font-af-titre) text-[30px] leading-tight text-af-chocolat-fonce md:text-[40px]'
</script>

<template>
  <div>
    <section class="relative z-10 bg-af-chocolat text-af-surface">
      <div class="mx-auto grid max-w-[1160px] grid-cols-[minmax(0,1fr)] items-center gap-[22px] px-4 pt-[34px] md:px-6 lg:min-h-[690px] lg:grid-cols-[minmax(0,1fr)_minmax(0,1.12fr)] lg:gap-[30px] lg:pt-0">
        <div class="lg:py-10">
          <h1 class="font-(family-name:--font-af-titre) text-[clamp(31px,8.8vw,42px)] leading-[1.14] md:text-[clamp(34px,3.6vw,47px)]">{{ t('librafrica.accueil.titre') }} <em class="block text-af-or not-italic">{{ t('librafrica.accueil.titre_2') }}</em></h1>
          <p class="mt-[18px] mb-[22px] max-w-[25em] text-[19px] leading-[1.5] md:my-6 md:text-[21px]">{{ t('librafrica.accueil.texte') }}</p>
          <div ref="grand" class="w-fit"><button type="button" class="lib-halo inline-flex min-h-[58px] items-center gap-[11px] rounded-lg bg-af-or px-[26px] text-[20px] font-semibold text-af-encre hover:bg-af-sable" @click="emit('partager')"><LibrafricaIcone nom="npart" class="size-[25px]" />{{ t('librafrica.barre.partager') }}</button></div>
          <p class="mt-8 mb-3 text-[18px] font-semibold">{{ t('librafrica.accueil.ou') }}</p>
          <LibrafricaChercher :titres="titres" @partager="emit('partager')" />
          <ul class="mt-[18px] grid max-w-[560px] grid-cols-6 gap-[9px] md:grid-cols-5">
            <li v-for="(p, i) in pays" :key="p.code" :class="i === 3 ? 'col-span-2 md:col-span-1' : 'col-span-2 md:col-span-1'"><NuxtLink :to="lienPays(p.code)" class="group grid h-full content-start justify-items-center gap-[3px] rounded-lg bg-af-chocolat-fonce px-1 pt-3 pb-[11px] text-center leading-tight hover:bg-af-sable hover:text-af-chocolat-fonce"><LibrafricaSilhouette :code="p.code" class="mb-1 size-11 text-af-or group-hover:text-af-chocolat" /><b class="font-semibold">{{ nomPays(p.code) }}</b><small class="text-[14px]">{{ p.n ? t('librafrica.titres', { n: p.n }, p.n) : t('librafrica.frise.rien') }}</small></NuxtLink></li>
            <li class="col-span-4 md:col-span-1"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'pays' } }" class="group grid h-full content-start justify-items-center gap-[3px] rounded-lg bg-af-chocolat-fonce px-1 pt-3 pb-[11px] text-center leading-tight hover:bg-af-sable hover:text-af-chocolat-fonce"><LibrafricaIcone nom="globe" class="mb-1 size-11 p-1.5 text-af-or group-hover:text-af-chocolat" /><b class="font-semibold">{{ t('librafrica.pays.tous') }}</b><small class="text-[14px]">{{ t('librafrica.accueil.sur_la_carte') }}</small></NuxtLink></li>
          </ul>
        </div>

        <div class="min-w-0" @pointerenter="pause = true" @pointerleave="pause = false" @focusin="pause = true" @focusout="pause = false">
          <div class="relative [&_.lib-carte]:[--mer:var(--color-af-chocolat)] [&_.lib-carte]:[--vide:color-mix(in_srgb,var(--color-af-or)_22%,var(--color-af-chocolat))]">
            <LibrafricaCarte cadre="338 262 312 346" :nombres="data?.comptes.pays" haiti :voyages="voyages" :actif="montre?.ref ?? '-'" @pays="navigateTo(lienPays($event))" />
            <Transition name="lib-arrive" mode="out-in">
              <NuxtLink v-if="montre" :key="montre.ref" :to="lien(montre)" tabindex="-1" aria-hidden="true" class="absolute left-[1%] bottom-[2%] block w-[31%] -rotate-3"><LibrafricaCouverture :titre="montre" class="outline-3 outline-af-surface" /></NuxtLink>
            </Transition>
          </div>
          <div v-if="montre" class="mb-[26px] flex min-h-[66px] items-start justify-between gap-4 border-t border-af-surface/30 pt-3.5">
            <p><b class="block font-(family-name:--font-af-titre) text-[23px] leading-tight font-normal">{{ montre.titre_court ?? montre.titre }}</b><small class="text-base">{{ nomType(montre) }}, {{ montre.garde_a }} <span class="inline-block rtl:-scale-x-100" aria-hidden="true">→</span> {{ lieuCourt(montre) }}</small></p>
            <NuxtLink :to="lien(montre)" class="inline-flex min-h-[46px] shrink-0 items-center rounded border border-af-surface px-6 font-semibold hover:bg-af-surface hover:text-af-chocolat-fonce" :aria-label="t('librafrica.accueil.lire_titre', { titre: montre.titre_court ?? montre.titre })">{{ t('librafrica.accueil.lire') }}</NuxtLink>
          </div>
        </div>
      </div>
    </section>

    <section v-if="concours?.gagnant" class="mx-auto max-w-[1160px] px-4 pt-10 md:px-6 md:pt-[58px]">
      <NuxtLink :to="lien(concours.gagnant.titre)" class="group grid items-center gap-5 rounded-lg border border-af-bordure bg-af-surface p-5 md:grid-cols-[150px_minmax(0,1fr)] md:gap-8 md:p-7">
        <LibrafricaCouverture :titre="concours.gagnant.titre" class="max-w-[150px]" />
        <span><span class="font-semibold text-af-chocolat">{{ t('librafrica.concours.gagnant') }}</span><b class="mt-1 mb-2 block font-(family-name:--font-af-titre) text-[27px] leading-tight font-normal text-af-chocolat-fonce group-hover:text-af-chocolat">{{ concours.gagnant.titre.titre_court ?? concours.gagnant.titre.titre }}</b><span class="block text-[18px] leading-[1.45]">{{ concours.gagnant.probleme }} {{ concours.gagnant.trouve }}</span><small v-if="concours.gagnant.titre.auteurs" class="mt-3 block text-[17px] font-semibold">{{ concours.gagnant.titre.auteurs }}</small></span>
      </NuxtLink>
    </section>

    <section class="mx-auto max-w-[1160px] px-4 pt-10 md:px-6 md:pt-[58px]">
      <h2 :class="TITRE">{{ t('librafrica.accueil.pourquoi') }}</h2>
      <ol class="mt-6 grid overflow-hidden rounded-lg border border-af-bordure bg-af-surface lg:grid-cols-3">
        <li v-for="n in HISTOIRE" :key="n" class="border-af-bordure lg:not-first:border-s">
          <img :src="`/librafrica/scenes/histoire-${n}.svg`" :alt="t(`librafrica.accueil.histoire.${n}.image`)" width="360" height="248" loading="lazy" class="block w-full">
          <div class="px-5 pt-[18px] pb-[26px] md:px-7 md:pt-6 md:pb-8"><h3 class="font-(family-name:--font-af-titre) text-[24px] leading-tight text-af-chocolat-fonce">{{ t(`librafrica.accueil.histoire.${n}.titre`) }}</h3><p class="mt-2.5 text-[18px] leading-[1.45]">{{ t(`librafrica.accueil.histoire.${n}.texte`) }}</p></div>
        </li>
      </ol>
    </section>

    <section class="mx-auto max-w-[1160px] px-4 pt-10 md:px-6 md:pt-[58px]">
      <h2 :class="TITRE">{{ t('librafrica.accueil.deux_rayons') }}</h2>
      <div class="mt-6 grid gap-[22px] md:grid-cols-2">
        <NuxtLink v-for="r in classement?.rayons ?? []" :key="r.cle" :to="bibliotheque({ rayon: r.cle })" class="group flex flex-col overflow-hidden rounded-lg text-af-surface" :class="r.cle === 'oeuvre' ? 'bg-af-indigo' : 'bg-[#126412]'">
          <img :src="`/librafrica/scenes/rayon-${r.cle}.svg`" alt="" width="640" height="360" loading="lazy" class="block aspect-video w-full object-cover object-bottom">
          <span class="flex flex-1 flex-col items-start px-[22px] pt-[18px] pb-[26px] md:px-8 md:pt-[22px] md:pb-8">
            <b class="font-(family-name:--font-af-titre) text-[31px] leading-tight font-normal md:text-[39px]">{{ nommer('rayons', r.cle) }}</b>
            <span class="mt-2 text-[18px] leading-[1.45] md:text-[20px]">{{ t(`librafrica.accueil.rayon_${r.cle}`) }}</span>
            <span class="mt-5 inline-flex items-center gap-3 rounded-full bg-af-or px-5 py-[11px] text-[18px] font-semibold text-af-encre">{{ t('librafrica.accueil.ouvrir') }}<span v-if="data?.rayons[r.cle]" class="font-normal">{{ t('librafrica.titres', { n: data.rayons[r.cle]! }, data.rayons[r.cle]!) }}</span><LibrafricaIcone nom="aller" class="size-[21px] transition-transform group-hover:translate-x-1 motion-reduce:transition-none rtl:-scale-x-100" /></span>
          </span>
        </NuxtLink>
      </div>
    </section>

    <section class="mx-auto max-w-[1160px] px-4 py-10 md:px-6 md:py-[58px]">
      <h2 :class="TITRE">{{ t('librafrica.accueil.a_qui') }}</h2>
      <p class="mt-2 text-af-atone">{{ t('librafrica.accueil.a_qui_texte') }}</p>
      <div class="mt-6 grid grid-cols-2 gap-3 lg:grid-cols-4" role="group" :aria-label="t('librafrica.filtres.metier')">
        <button v-for="m in classement?.metiers ?? []" :key="m.cle" type="button" class="flex min-h-[78px] items-center gap-3 rounded-lg border border-af-bordure bg-af-surface px-3 py-3 text-start leading-tight hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-chocolat aria-pressed:text-af-surface md:px-4" :aria-pressed="metier === m.cle" @click="choisirMetier(m.cle)">
          <LibrafricaIcone :nom="m.cle" /><span><b class="block font-semibold">{{ nommer('metiers', m.cle) }}</b><small class="mt-1 block text-[15px]">{{ t(`librafrica.accueil.metier.${m.cle}`) }}</small></span>
        </button>
      </div>
      <div v-if="metier" class="mt-3 grid gap-3 rounded-lg bg-af-sable p-4 md:p-5" aria-live="polite">
        <template v-if="phrases.length">
          <NuxtLink v-for="c in phrases" :key="c.ref" :to="lien(c)" class="group grid grid-cols-[72px_minmax(0,1fr)] items-center gap-4 rounded-lg bg-af-surface p-3"><LibrafricaCouverture :titre="c" /><span><b class="block font-(family-name:--font-af-titre) text-[20px] leading-snug font-normal text-af-chocolat-fonce group-hover:text-af-chocolat">{{ c.ligne }}</b><small class="mt-1 block text-base text-af-atone">{{ [c.titre_court ?? c.titre, nomLieu(c)].filter(Boolean).join(', ') }}</small></span></NuxtLink>
        </template>
        <p v-else-if="pour" class="text-[20px]">{{ general ? t(`librafrica.accueil.phrase.${metier}`) : t('librafrica.vide.rien_ici') }}</p>
      </div>
    </section>

    <section v-if="etagere.length" class="lib-salle border-y border-af-bordure py-9 md:py-12" data-decor="banco">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <div class="lib-encre flex flex-wrap items-end justify-between gap-4">
          <div><h2 class="font-(family-name:--font-af-titre) text-[28px] leading-tight">{{ t('librafrica.accueil.revenus') }}</h2><p class="mt-1 max-w-[38em]">{{ t('librafrica.accueil.revenus_texte') }}</p></div>
          <NuxtLink :to="bibliotheque()" class="inline-flex min-h-[46px] items-center rounded bg-af-surface px-[18px] font-semibold text-af-encre hover:text-af-chocolat">{{ t('librafrica.accueil.toute') }}</NuxtLink>
        </div>
        <div class="lib-encre"><LibrafricaEtageres :titres="etagere" rang="" /></div>
      </div>
    </section>

    <section class="border-b border-af-bordure bg-af-surface py-10 md:py-[58px]">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <h2 :class="TITRE">{{ t('librafrica.accueil.et_apres') }}</h2>
        <p class="mt-2 text-af-atone">{{ t('librafrica.accueil.facons', { n: nombreActivites }) }}</p>
        <div class="mt-6 grid gap-5 sm:grid-cols-2 lg:grid-cols-3"><LibrafricaCarteActivite v-for="a in activites" :key="a.cle" :activite="a" :to="{ path: '/bibliotheque/numerique', query: { vue: a.vue } }" :grande="a.grande" /></div>
        <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'activites' } }" class="mt-6" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.accueil.toutes_activites', { n: nombreActivites }) }}</NuxtLink>
      </div>
    </section>

    <section class="bg-af-chocolat-fonce py-9 text-af-surface md:py-[52px]">
      <div class="mx-auto grid max-w-[1160px] items-center gap-[30px] px-4 md:px-6 lg:gap-[50px]" :class="{ 'lg:grid-cols-[minmax(0,1.15fr)_minmax(0,1fr)]': voisines.length === 2 }">
        <div>
          <h2 class="font-(family-name:--font-af-titre) text-[clamp(29px,3.4vw,43px)] leading-[1.14]">{{ t('librafrica.accueil.voisin') }}</h2>
          <p class="mt-4 max-w-[32em] text-[19px] leading-[1.5] text-af-sable">{{ t('librafrica.accueil.voisin_texte') }}</p>
          <div class="mt-5 flex flex-wrap gap-3"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'projets' } }" class="inline-flex min-h-[46px] items-center rounded bg-af-or px-[18px] font-semibold text-af-encre hover:bg-af-sable">{{ t('librafrica.accueil.je_prepare') }}</NuxtLink><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'partager', type: 'faisabilite' } }" :class="BOUTON_LIBRAFRICA" class="text-af-encre">{{ t('librafrica.accueil.une_etude') }}</NuxtLink></div>
        </div>
        <div v-if="voisines.length === 2" class="grid max-w-[340px] grid-cols-[1fr_56px_1fr] items-center gap-3 lg:max-w-none lg:grid-cols-[1fr_74px_1fr]">
          <NuxtLink :to="lien(voisines[0]!)" :aria-label="voisines[0]!.titre_court ?? voisines[0]!.titre"><LibrafricaCouverture :titre="voisines[0]!" /></NuxtLink>
          <svg viewBox="0 0 90 50" aria-hidden="true" class="w-full fill-none stroke-af-or rtl:-scale-x-100" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"><path d="M4 34Q44 2 82 28M70 27l13 2 1-13" /></svg>
          <NuxtLink :to="lien(voisines[1]!)" :aria-label="voisines[1]!.titre_court ?? voisines[1]!.titre"><LibrafricaCouverture :titre="voisines[1]!" /></NuxtLink>
        </div>
      </div>
    </section>

    <section v-if="devinettes?.length" class="mx-auto max-w-[1160px] px-4 pt-10 md:px-6 md:pt-[58px]">
      <h2 class="mb-6" :class="TITRE">{{ t('librafrica.activites.nom.deviner') }}</h2>
      <LibrafricaBoiteDeviner :questions="devinettes" />
    </section>

    <section v-if="questions?.length" class="mx-auto max-w-[1160px] px-4 pt-10 md:px-6 md:pt-[58px]">
      <div class="flex flex-wrap items-end justify-between gap-4"><div><h2 :class="TITRE">{{ t('librafrica.activites.nom.demandes') }}</h2><p class="mt-2 text-af-atone">{{ t('librafrica.accueil.repond_deja') }}</p></div><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'demandes' } }" :class="BOUTON_LIBRAFRICA">{{ t('librafrica.accueil.toutes_questions') }}</NuxtLink></div>
      <ul class="mt-6 grid grid-cols-[minmax(0,1fr)] gap-x-[22px] gap-y-[26px] md:grid-cols-2"><LibrafricaQuestion v-for="(q, i) in questions" :key="q.id" :question="q" :fonce="i === 2" @change="relireQuestions()" /></ul>
    </section>
    <div class="h-10 md:h-[58px]" />
  </div>
</template>

<style>
@import '~/assets/css/librafrica-decors.css';
.lib-salle { background-color: var(--f); background-image: var(--m); }
.lib-encre { color: var(--e); }
.lib-arrive-enter-active { transition: opacity .35s .9s, transform .6s .9s; }
.lib-arrive-leave-active { transition: opacity .2s; }
.lib-arrive-enter-from { opacity: 0; transform: translateY(26px) rotate(-7deg); }
.lib-arrive-leave-to { opacity: 0; }
/* Un halo lent ; il s'arrête au survol, au clavier et si l'on préfère moins de mouvement. */
.lib-halo { animation: lib-halo 2.6s ease-out infinite; }
.lib-halo:is(:hover, :focus-visible) { animation: none; }
@keyframes lib-halo { 0% { box-shadow: 0 0 0 0 color-mix(in srgb, var(--color-af-or) 70%, transparent); } 70%, 100% { box-shadow: 0 0 0 14px transparent; } }
@media (prefers-reduced-motion: reduce) { .lib-halo { animation: none; } .lib-arrive-enter-active, .lib-arrive-leave-active { transition: none; } }
</style>
