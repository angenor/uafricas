<script setup lang="ts">
/**
 * La bibliothèque : rayons, recherche, filtres, cinq vues et six décors.
 * Tout ce qui se choisit est dans l'adresse, sauf le décor, gardé ici.
 */
import type { FiltreLibrafrica, CarteLibrafrica } from '~/composables/useLibrafrica'

defineEmits<{ partager: [] }>()
const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const { classement, nommer, nomType, nomLieu, lieuCourt, lien, chargerTitres } = useLibrafrica()

const lu = (cle: string) => (typeof route.query[cle] === 'string' ? route.query[cle] as string : '')
const filtres = computed(() => Object.fromEntries(FILTRES_LIBRAFRICA.map(c => [c, lu(c)])) as Record<FiltreLibrafrica, string>)
const parmi = <T extends string>(liste: readonly T[], v: string) => (liste.includes(v as T) ? v as T : liste[0]!)
const vue = computed(() => parmi(VUES_LIBRAFRICA, lu('vue')))
const rang = computed(() => parmi(RANGS_LIBRAFRICA, lu('rang')))
const tri = computed(() => parmi(TRIS_LIBRAFRICA, lu('tri')))

const poser = (v: Record<string, string>) => router.replace({
  path: route.path,
  // `vue` reste toujours : sans elle, l'adresse serait celle de l'accueil.
  query: Object.fromEntries(Object.entries({ vue: vue.value, ...route.query, ...v }).filter(([, x]) => x)),
})
/** Un filtre de type n'a de sens que dans son rayon. */
const poserFiltres = (v: Partial<Record<FiltreLibrafrica, string>>) => poser(v as Record<string, string>)
const effacer = () => { saisie.value = ''; poser(Object.fromEntries(FILTRES_LIBRAFRICA.filter(c => c !== 'rayon').map(c => [c, '']))) }

const annee = (v: string) => (/^\d{4}$/.test(v) ? v : undefined)
const demande = computed(() => ({
  ...Object.fromEntries(Object.entries(filtres.value).filter(([, v]) => v)),
  de: annee(filtres.value.de),
  a: annee(filtres.value.a),
  tri: tri.value,
  rang: ({ frise: 'annee', liste: 'titre' } as Record<string, string>)[vue.value] ?? rang.value,
}))
const { data, error, refresh } = useAsyncData('librafrica-titres', () => chargerTitres(demande.value), { watch: [demande] })

// La suite, pour une bibliothèque plus grande qu'une page.
const suite = ref<CarteLibrafrica[]>([])
const page = ref(1)
const enSuite = ref(false)
watch(data, () => { suite.value = []; page.value = 1 })
const titres = computed(() => [...(data.value?.titres ?? []), ...suite.value])
async function charger() {
  enSuite.value = true
  const d = demande.value
  try {
    const r = await chargerTitres({ ...d, page: page.value + 1 })
    if (d === demande.value) { page.value++; suite.value.push(...r.titres) }
  }
  catch { /* le bouton reste, on peut recommencer */ }
  finally { enSuite.value = false }
}

const saisie = ref(filtres.value.q)
let attente: ReturnType<typeof setTimeout> | undefined
watch(saisie, (v) => { clearTimeout(attente); attente = setTimeout(() => { if (v.trim() !== filtres.value.q) poser({ q: v.trim() }) }, 300) })
watch(() => filtres.value.q, (v) => { if (v !== saisie.value.trim()) saisie.value = v })
onBeforeUnmount(() => clearTimeout(attente))
const essayer = (mot: string) => { clearTimeout(attente); saisie.value = saisie.value === mot ? '' : mot; poser({ q: saisie.value }) }
/** Des mots trop courts ne cherchent rien : le serveur ne renvoie alors aucune trouvaille. */
const cherche = computed(() => !!filtres.value.q && !!data.value?.titres[0]?.trouvaille)
const actifs = computed(() => FILTRES_LIBRAFRICA.some(c => c !== 'rayon' && filtres.value[c]))
const vide = computed(() => data.value && data.value.en_ligne === 0)

const decor = ref<typeof DECORS_LIBRAFRICA[number]>('banco')
const CLE_DECOR = 'librafrica-decor'
onMounted(() => { try { decor.value = parmi(DECORS_LIBRAFRICA, localStorage.getItem(CLE_DECOR) ?? '') } catch { /* stockage fermé */ } })
const poserDecor = (d: typeof decor.value) => { decor.value = d; try { localStorage.setItem(CLE_DECOR, d) } catch { /* stockage fermé */ } }

const filtresOuverts = ref(false)
const rayons = computed(() => [
  { cle: '', nom: t('librafrica.rayons.tout'), n: data.value?.en_ligne ?? 0 },
  ...(classement.value?.rayons ?? []).map(r => ({ cle: r.cle, nom: nommer('rayons', r.cle), n: data.value?.rayons[r.cle] ?? 0 })),
])
const PERIODES = [['avant_2000', 0, 1999], ['de_2000', 2000, 2009], ['de_2010', 2010, 2014], ['de_2015', 2015, 2019], ['depuis_2020', 2020, 9999]] as const
const frise = computed(() => [
  ...PERIODES.map(([cle, de, a]) => ({ cle, liste: titres.value.filter(c => c.annee != null && c.annee >= de && c.annee <= a) })),
  ...(titres.value.some(c => c.annee == null) ? [{ cle: 'sans_date', liste: titres.value.filter(c => c.annee == null) }] : []),
])
async function surLaCarte() {
  await poser({ vue: 'carte' })
  salle.value?.scrollIntoView({ behavior: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })
}
const salle = ref<HTMLElement>()
const joindre = (...x: (string | number | null | undefined)[]) => x.filter(Boolean).join(', ')
defineExpose({ refresh })
</script>

<template>
  <div>
    <div class="mx-auto max-w-[1160px] px-4 pt-7 pb-4 md:px-6 md:pt-10">
      <h1 class="font-(family-name:--font-af-titre) text-[34px] leading-tight text-af-chocolat-fonce md:text-[40px]">{{ t('librafrica.titre') }}</h1>

      <div class="mt-5 flex flex-wrap gap-3" role="group" :aria-label="t('librafrica.rangs.rayon')">
        <button v-for="r in rayons" :key="r.cle" type="button" class="flex flex-[1_1_100%] items-center gap-4 rounded-lg border border-af-bordure bg-af-surface py-3 ps-[18px] pe-6 text-start hover:border-af-chocolat aria-pressed:border-af-or aria-pressed:bg-af-or md:flex-none" :aria-pressed="filtres.rayon === r.cle" @click="poser({ rayon: r.cle, famille: '', type: '' })">
          <LibrafricaDos :rayon="(r.cle || undefined) as 'etude' | 'oeuvre' | undefined" />
          <span><b class="block font-(family-name:--font-af-titre) text-[22px] leading-tight font-normal text-af-chocolat-fonce">{{ r.nom }}</b><small class="text-base text-af-corps">{{ t('librafrica.titres', { n: r.n }, r.n) }}</small></span>
        </button>
      </div>

      <div class="my-[22px] grid gap-2 rounded-lg border border-af-bordure bg-af-surface p-2.5 md:grid-cols-[minmax(0,1fr)_240px] lg:grid-cols-[minmax(0,1fr)_270px_auto]">
        <label class="relative flex items-center">
          <LibrafricaIcone nom="loupe" class="pointer-events-none absolute start-[18px] text-af-chocolat" />
          <input v-model="saisie" type="search" enterkeyhint="search" class="min-h-[58px] w-full rounded bg-transparent ps-14 pe-3 text-[18px] text-ellipsis placeholder:text-af-atone focus:outline-2 focus:outline-af-chocolat md:text-[20px]" :placeholder="t('librafrica.recherche.champ')" :aria-label="t('librafrica.recherche.nom')">
        </label>
        <LibrafricaChoixPays :model-value="filtres.pays" @update:model-value="poser({ pays: $event })" />
        <button type="button" class="inline-flex min-h-[58px] items-center justify-center gap-2.5 rounded-lg bg-af-chocolat-fonce px-5 font-semibold text-af-surface hover:bg-af-chocolat md:col-span-2 lg:col-span-1" @click="surLaCarte"><LibrafricaIcone nom="vue-carte" />{{ t('librafrica.carte.chercher') }}</button>
      </div>

      <div class="-mx-4 mb-[18px] flex gap-2.5 overflow-x-auto px-4 pb-1.5 [scrollbar-width:none] md:mx-0 md:flex-wrap md:px-0" role="group" :aria-label="t('librafrica.recherche.essais')">
        <button v-for="[cle, icone] in ESSAIS_LIBRAFRICA" :key="cle" type="button" class="flex min-h-[46px] shrink-0 items-center gap-2.5 rounded-full py-1 ps-1 pe-[17px] font-(family-name:--font-af-titre) text-[18px] text-af-chocolat-fonce hover:bg-af-surface aria-pressed:bg-af-chocolat aria-pressed:text-af-surface" :aria-pressed="filtres.q === t(`librafrica.recherche.mots.${cle}`)" @click="essayer(t(`librafrica.recherche.mots.${cle}`))">
          <LibrafricaIcone :nom="icone" disque />{{ t(`librafrica.recherche.mots.${cle}`) }}
        </button>
      </div>

      <details class="mb-3" :open="!!(filtres.auteur || filtres.de || filtres.a || filtres.forme)">
        <summary class="inline-block min-h-11 cursor-pointer py-2 font-semibold text-af-chocolat underline underline-offset-4">{{ t('librafrica.recherche.precise') }}</summary>
        <div class="grid grid-cols-2 gap-3 pt-2 lg:grid-cols-4 [&_input]:mt-1 [&_input]:min-h-12 [&_input]:w-full [&_input]:rounded [&_input]:border [&_input]:border-af-atone-2 [&_input]:bg-af-surface [&_input]:px-3 [&_select]:mt-1 [&_select]:min-h-12 [&_select]:w-full [&_select]:rounded [&_select]:border [&_select]:border-af-atone-2 [&_select]:bg-af-surface [&_select]:px-3">
          <label class="font-semibold">{{ t('librafrica.recherche.auteur') }}<input :value="filtres.auteur" @change="poser({ auteur: ($event.target as HTMLInputElement).value.trim() })"></label>
          <label class="font-semibold">{{ t('librafrica.recherche.de') }}<input :value="filtres.de" inputmode="numeric" maxlength="4" @change="poser({ de: ($event.target as HTMLInputElement).value.trim() })"></label>
          <label class="font-semibold">{{ t('librafrica.recherche.a') }}<input :value="filtres.a" inputmode="numeric" maxlength="4" @change="poser({ a: ($event.target as HTMLInputElement).value.trim() })"></label>
          <label class="font-semibold">{{ t('librafrica.recherche.forme') }}
            <select :value="filtres.forme" @change="poser({ forme: ($event.target as HTMLSelectElement).value })"><option value="">{{ t('librafrica.recherche.toutes') }}</option><option v-for="f in FORMES_LIBRAFRICA" :key="f" :value="f">{{ t(`librafrica.formes.${f}`) }}</option></select>
          </label>
        </div>
      </details>
    </div>

    <div ref="salle" class="lib-salle scroll-mt-[calc(var(--spacing-af-barre)+80px)] border-t border-af-bordure pt-[18px] pb-[60px] md:pt-7 md:pb-[70px]" :data-decor="decor">
      <div class="mx-auto max-w-[1160px] px-4 md:px-6">
        <div class="mb-[26px] flex flex-wrap justify-between gap-4">
          <div class="flex w-full justify-between gap-1 rounded-lg bg-af-surface p-1.5 text-af-encre md:w-auto" role="group" :aria-label="t('librafrica.vues.nom')">
            <button v-for="v in VUES_LIBRAFRICA" :key="v" type="button" class="flex min-h-11 flex-col items-center gap-0.5 rounded px-2 py-1.5 text-[14px] font-semibold text-af-chocolat-fonce hover:bg-af-sable aria-pressed:bg-af-chocolat aria-pressed:text-af-surface md:flex-row md:gap-2 md:px-3.5 md:text-base" :aria-pressed="vue === v" @click="poser({ vue: v })"><LibrafricaIcone :nom="`vue-${v}`" class="size-[22px]" />{{ t(`librafrica.vues.${v}`) }}</button>
          </div>
          <div class="flex w-full items-center justify-between gap-2 rounded-lg bg-af-surface px-3.5 py-1.5 md:w-auto" role="group" :aria-label="t('librafrica.decors.nom')">
            <span class="me-1 hidden font-semibold text-af-atone sm:inline">{{ t('librafrica.decors.nom') }}</span>
            <button v-for="d in DECORS_LIBRAFRICA" :key="d" type="button" :data-decor="d" class="lib-pastille size-11 rounded-full border-3 border-af-surface outline outline-af-atone-2 aria-pressed:outline-3 aria-pressed:outline-af-chocolat" :aria-pressed="decor === d" :aria-label="t(`librafrica.decors.${d}`)" :title="t(`librafrica.decors.${d}`)" @click="poserDecor(d)" />
          </div>
        </div>

        <div class="grid grid-cols-[minmax(0,1fr)] items-start gap-6 lg:grid-cols-[290px_minmax(0,1fr)] lg:gap-[30px]">
          <aside>
            <button type="button" class="min-h-[46px] w-full rounded border border-af-atone-2 bg-af-surface px-4 font-semibold text-af-encre lg:hidden" :aria-expanded="filtresOuverts" @click="filtresOuverts = !filtresOuverts">{{ t('librafrica.filtres.ouvrir') }}</button>
            <LibrafricaFiltres class="mt-5 lg:mt-0 lg:block" :class="{ hidden: !filtresOuverts }" :filtres="filtres" @poser="poserFiltres" />
          </aside>

          <div class="lib-encre min-w-0">
            <p v-if="error" role="alert" class="rounded-lg bg-af-surface p-5 font-semibold text-af-faux">{{ t('librafrica.erreur') }} <button type="button" class="ms-2 underline" @click="refresh()">{{ t('commun.actions.reessayer') }}</button></p>
            <div v-else-if="!data" class="grid gap-4" aria-hidden="true"><div v-for="n in 2" :key="n" class="h-[380px] rounded-lg bg-af-surface/40" /></div>

            <template v-else-if="titres.length || (vue === 'carte' && Object.keys(data.comptes.pays).length)">
              <div class="flex flex-wrap items-center gap-x-[18px] gap-y-2">
                <p class="flex min-h-11 items-center gap-4 font-semibold" role="status">{{ t('librafrica.titres', { n: data.total }, data.total) }}<button v-if="actifs" type="button" class="min-h-11 underline underline-offset-4" @click="effacer">{{ t('librafrica.filtres.effacer') }}</button></p>
                <label v-if="cherche && vue !== 'carte'" class="inline-flex items-center gap-2.5 font-semibold">{{ t('commun.actions.trier') }}
                  <select :value="tri" class="min-h-11 rounded bg-af-surface px-3 text-af-encre" @change="poser({ tri: ($event.target as HTMLSelectElement).value })"><option v-for="x in TRIS_LIBRAFRICA" :key="x" :value="x">{{ t(`librafrica.tris.${x}`) }}</option></select>
                </label>
                <label v-else-if="vue === 'etageres'" class="inline-flex items-center gap-2.5 font-semibold">{{ t('librafrica.rangs.nom') }}
                  <select :value="rang" class="min-h-11 rounded bg-af-surface px-3 text-af-encre" @change="poser({ rang: ($event.target as HTMLSelectElement).value })"><option v-for="x in RANGS_LIBRAFRICA" :key="x" :value="x">{{ t(`librafrica.rangs.${x}`) }}</option></select>
                </label>
              </div>

              <template v-if="vue === 'carte'">
                <LibrafricaAtlas class="mt-3.5" :comptes="data.comptes" :choix="filtres.pays" :titres="titres" :total="data.total" @pays="poser({ pays: $event })" />
                <LibrafricaEtageres v-if="titres.length" :titres="titres" rang="" />
              </template>
              <LibrafricaTrouves v-else-if="cherche" class="mt-3" :titres="titres" :racines="data.racines" />
              <LibrafricaEtageres v-else-if="vue === 'etageres'" :titres="titres" :rang="rang" />
              <div v-else-if="vue === 'couvertures'" class="mt-3 grid grid-cols-2 gap-x-3.5 gap-y-6 md:grid-cols-[repeat(auto-fill,minmax(220px,1fr))] md:gap-6">
                <NuxtLink v-for="c in titres" :key="c.ref" :to="lien(c)" class="group rounded-lg bg-af-surface px-3.5 pt-3.5 pb-[18px] text-af-encre">
                  <LibrafricaCouverture :titre="c" />
                  <h2 class="mt-3.5 font-(family-name:--font-af-titre) text-[19px] leading-tight text-af-chocolat-fonce group-hover:text-af-chocolat md:text-[21px]">{{ c.titre_court ?? c.titre }}</h2>
                  <p class="mt-1 text-af-atone">{{ c.auteurs }}</p>
                </NuxtLink>
              </div>
              <ol v-else-if="vue === 'frise'" class="lib-frise ms-2.5 mt-2.5 border-s-5">
                <li v-for="p in frise" :key="p.cle" class="relative ps-[30px] pb-[26px]">
                  <i class="absolute start-[-14px] top-[5px] size-[23px] rounded-full border-4 border-af-chocolat-fonce bg-af-or" />
                  <h2 class="mb-3 font-(family-name:--font-af-titre) text-[26px] leading-tight">{{ t(`librafrica.frise.${p.cle}`) }}</h2>
                  <div v-if="p.liste.length" class="grid gap-2.5 md:grid-cols-[repeat(auto-fill,minmax(260px,1fr))]"><LibrafricaPetit v-for="c in p.liste" :key="c.ref" :titre="c" :texte="joindre(c.annee, lieuCourt(c))" /></div>
                  <p v-else>{{ t('librafrica.frise.rien') }}</p>
                </li>
              </ol>
              <div v-else class="mt-3 grid gap-2.5"><LibrafricaPetit v-for="c in titres" :key="c.ref" :titre="c" :texte="`${joindre(c.auteurs, c.annee)}. ${joindre(nomType(c), nomLieu(c))}`" /></div>

              <button v-if="page < data.pages" type="button" class="mt-6 min-h-[46px] rounded border border-af-atone-2 bg-af-surface px-5 font-semibold text-af-encre disabled:opacity-60" :disabled="enSuite" @click="charger">{{ t('librafrica.suite') }}</button>
            </template>

            <div v-else class="rounded-lg bg-af-surface p-6 text-af-encre md:p-8">
              <h2 class="font-(family-name:--font-af-titre) text-[28px] leading-tight text-af-chocolat-fonce">{{ t(vide ? 'librafrica.vide.titre' : 'librafrica.vide.rien_ici') }}</h2>
              <p v-if="vide" class="mt-2 max-w-[38em] text-[18px]">{{ t('librafrica.vide.texte') }}</p>
              <div class="mt-5 flex flex-wrap gap-3">
                <button type="button" class="min-h-[46px] rounded bg-af-chocolat px-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce" @click="$emit('partager')">{{ t('librafrica.vide.partager') }}</button>
                <button v-if="actifs" type="button" class="min-h-[46px] rounded border border-af-atone-2 px-[18px] font-semibold" @click="effacer">{{ t('librafrica.filtres.effacer') }}</button>
              </div>
            </div>
            <div v-if="data && filtres.q" class="mt-6 flex flex-wrap items-center justify-between gap-4 rounded-lg bg-af-surface p-5 text-af-encre md:px-7">
              <div class="min-w-0 flex-1 basis-[260px]"><h2 class="font-(family-name:--font-af-titre) text-[23px] leading-tight text-af-chocolat-fonce">{{ t('librafrica.alerte.bloc_titre') }}</h2><p class="mt-1 wrap-anywhere">{{ t('librafrica.alerte.bloc_texte', { q: filtres.q }) }}</p></div>
              <LibrafricaMePrevenir :key="filtres.q" genre="recherche" :valeur="filtres.q" />
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style>
@import '~/assets/css/librafrica-decors.css';
.lib-salle, .lib-pastille { background-color: var(--f); background-image: var(--m); }
.lib-pastille { background-size: 110px; }
.lib-encre { color: var(--e); }
.lib-frise { border-color: var(--p); }
</style>
