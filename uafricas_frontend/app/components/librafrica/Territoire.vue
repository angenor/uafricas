<script setup lang="ts">
/** La page d'un pays : ses titres, où ils sont gardés, et ce qu'on ne sait pas encore ici. */
const props = defineProps<{ code: string }>()
defineEmits<{ partager: [] }>()
const { t, locale } = useI18n()
const { classement, nomPays, nommer, lien, chargerTitres } = useLibrafrica()
const { chargerQuestions } = useQuestionsLibrafrica()
const userStore = useUserStore()
const { initAuth, redirigerVersConnexion } = useAuth()
const code = computed(() => props.code.toUpperCase())
const connu = computed(() => classement.value?.territoires.some(x => x.code === code.value))
const { data, error, refresh } = useAsyncData(`librafrica-pays-${props.code}`, () => chargerTitres({ pays: props.code, rang: 'domaine' }))
const { data: posees, refresh: relire } = useAsyncData(`librafrica-questions-${props.code}`, () => chargerQuestions({ pays: props.code }))
onMounted(async () => { await initAuth(); if (userStore.isAuthenticated) await relire() })
const demande = ref(false)
const sujet = ref('')
/** Un silence se change en question. */
function demander(domaine: string) {
  if (!userStore.isAuthenticated) { redirigerVersConnexion(); return }
  sujet.value = domaine
  demande.value = true
}

const nom = computed(() => nomPays(code.value))
const titres = computed(() => data.value?.titres ?? [])
const total = computed(() => data.value?.total ?? 0)
const villes = computed(() => new Intl.ListFormat(locale.value === 'en' ? 'en' : 'fr').format([...new Set(titres.value.flatMap(c => (c.garde_a ? [c.garde_a] : [])))].map(v => (/^Le /.test(v) ? t('librafrica.territoire.au', { ville: v.slice(3) }) : t('librafrica.territoire.a', { ville: v })))))
const cadre = computed(() => CADRES_LIBRAFRICA[props.code.toLowerCase()])
/** Les repères sont ceux de la carte d'Afrique : ailleurs, ils tomberaient à côté. */
const points = computed(() => {
  const c = cadre.value
  return c ? titres.value.filter(x => x.territoires[0] === code.value && x.carte_x != null && x.carte_y != null && x.carte_x >= c[0] && x.carte_x <= c[0] + c[2] && x.carte_y >= c[1] && x.carte_y <= c[1] + c[3]) : []
})
const domaines = computed(() => (classement.value?.domaines ?? []).map(d => ({ cle: d.cle, n: data.value?.comptes.domaines[d.cle] ?? 0 })).filter(d => d.cle !== 'autre' || d.n))
const CASE = 'flex h-full min-h-[78px] w-full items-center gap-3 rounded-lg border px-4 py-3.5 text-start font-semibold hover:border-af-chocolat'
useHead({ title: () => `${nom.value} | Librafrica` })
useSeoMeta({ description: () => t('librafrica.territoire.meta', { pays: nom.value }) })
</script>

<template>
  <div v-if="classement && !connu" class="mx-auto max-w-[1160px] px-4 py-14 md:px-6">
    <h1 class="font-(family-name:--font-af-titre) text-[32px] text-af-chocolat-fonce">{{ t('librafrica.pays.aucun') }}</h1>
    <NuxtLink :to="{ path: '/bibliotheque/numerique', query: { vue: 'pays' } }" class="mt-5 inline-flex min-h-[46px] items-center rounded bg-af-chocolat px-[18px] font-semibold text-af-surface">{{ t('librafrica.carte.titre') }}</NuxtLink>
  </div>
  <div v-else>
    <header class="border-b border-af-bordure bg-af-sable">
      <div class="mx-auto grid max-w-[1160px] items-center gap-[30px] px-4 py-[34px] md:grid-cols-[minmax(0,1fr)_260px] md:px-6">
        <div>
          <h1 class="font-(family-name:--font-af-titre) text-[clamp(38px,5vw,58px)] leading-tight text-af-chocolat-fonce">{{ nom }}</h1>
          <p v-if="data" class="mt-2.5 text-[20px]">{{ total ? (villes ? t('librafrica.territoire.gardes', { titres: t('librafrica.titres', { n: total }, total), villes }, total) : `${t('librafrica.titres', { n: total }, total)}.`) : t('librafrica.territoire.aucun') }}</p>
          <div class="mt-5 flex flex-wrap items-start gap-3"><button type="button" class="min-h-[46px] rounded bg-af-chocolat px-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce" @click="$emit('partager')">{{ t('librafrica.territoire.jen_ai') }}</button><LibrafricaMePrevenir genre="pays" :valeur="code" /></div>
        </div>
        <svg v-if="cadre" :viewBox="[cadre[0] - cadre[2] * .06, cadre[1] - cadre[3] * .06, cadre[2] * 1.12, cadre[3] * 1.12].join(' ')" class="h-[130px] w-full fill-af-chocolat md:h-[220px]" aria-hidden="true">
          <use :href="`/librafrica/pays/${props.code.toLowerCase()}.svg#p`" />
          <circle v-for="p in points" :key="p.ref" :cx="p.carte_x!" :cy="p.carte_y!" :r="cadre[2] * .035" :stroke-width="cadre[2] * .01" class="fill-af-or stroke-af-surface" />
        </svg>
      </div>
    </header>

    <p v-if="error" role="alert" class="mx-auto max-w-[1160px] px-4 py-8 font-semibold text-af-faux md:px-6">{{ t('librafrica.erreur') }} <button type="button" class="ms-2 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></p>
    <section v-if="titres.length" class="mx-auto max-w-[1160px] px-4 pt-10 md:px-6 md:pt-[58px]" :aria-label="t('librafrica.titres', { n: total }, total)">
      <div class="grid grid-cols-2 gap-x-3.5 gap-y-6 md:grid-cols-4 md:gap-6">
        <NuxtLink v-for="c in titres" :key="c.ref" :to="lien(c)" class="group"><LibrafricaCouverture :titre="c" /><h2 class="mt-3.5 font-(family-name:--font-af-titre) text-[19px] leading-tight text-af-chocolat-fonce group-hover:text-af-chocolat md:text-[21px]">{{ c.titre_court ?? c.titre }}</h2><p class="mt-1 text-af-atone">{{ c.auteurs }}</p></NuxtLink>
      </div>
      <NuxtLink v-if="total > titres.length" :to="{ path: '/bibliotheque/numerique', query: { pays: code, vue: 'etageres' } }" class="mt-6 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.suite') }}</NuxtLink>
    </section>

    <section class="mx-auto max-w-[1160px] px-4 py-10 md:px-6 md:py-[58px]">
      <h2 class="font-(family-name:--font-af-titre) text-[30px] leading-tight text-af-chocolat-fonce md:text-[40px]">{{ t('librafrica.territoire.silences') }}</h2>
      <p class="mt-2 mb-6 max-w-[38em] text-af-atone">{{ t('librafrica.territoire.silences_texte') }}</p>
      <ul class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
        <li v-for="d in domaines" :key="d.cle">
          <NuxtLink v-if="d.n" :to="{ path: '/bibliotheque/numerique', query: { pays: code, domaine: d.cle, vue: 'etageres' } }" :class="CASE" class="border-af-bordure bg-af-surface"><LibrafricaIcone :nom="d.cle" class="text-af-chocolat" /><span>{{ nommer('domaines', d.cle) }}<small class="block text-base font-normal text-af-atone">{{ t('librafrica.titres', { n: d.n }, d.n) }}</small></span></NuxtLink>
          <button v-else type="button" :class="CASE" class="border-dashed border-af-atone-2" @click="demander(d.cle)"><LibrafricaIcone :nom="d.cle" class="text-af-chocolat" /><span>{{ nommer('domaines', d.cle) }}<small class="block text-base font-normal text-af-atone">{{ t('librafrica.frise.rien') }}</small></span></button>
        </li>
      </ul>
      <template v-if="posees?.questions.length">
        <ul class="mt-9 grid grid-cols-[minmax(0,1fr)] gap-x-[22px] gap-y-[26px] md:grid-cols-2"><LibrafricaQuestion v-for="(q, i) in posees.questions" :key="q.id" :question="q" :fonce="i % 4 === 1 || i % 4 === 2" @change="relire()" /></ul>
        <NuxtLink v-if="posees.pages > 1" :to="{ path: '/bibliotheque/numerique', query: { vue: 'demandes' } }" class="mt-6 inline-flex min-h-11 items-center font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.questions.voir_toutes') }}</NuxtLink>
      </template>
      <LibrafricaPoserQuestion v-model="demande" :pays="code" :domaine="sujet" @posee="relire()" />
    </section>
  </div>
</template>
