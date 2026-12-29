<script setup lang="ts">
/**
 * Les annonces : cinq verbes, un pays regardé, des filtres repliés tenus par
 * l'adresse. Les catégories et la fourchette de prix d'avant restent dans « Filtrer ».
 */
import { estPays } from '~/marche/calculs'
import type { AnnonceMarche } from '~/composables/useMarche'
import { CATEGORIES } from '~/composables/useMarcheAfricain'

definePageMeta({ layout: 'marche' })
const R = '/marche-africain'
const { t } = useI18n()
const { x, appel, nom, nomFiliere, atlas, charger } = useMarche()
const route = useRoute()
const router = useRouter()
useHead({ title: () => `${x('annonces.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('annonces.texte') }] })
const GENRES = ['vend', 'cherche', 'investit', 'troc', 'don']
const q = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
/* Les anciennes adresses : ?sens=demande, ?recherche=, ?publier=1. */
if (q('publier') === '1') await navigateTo(`${R}/publier`, { replace: true })
const lire = () => ({ genre: GENRES.includes(q('genre')) ? q('genre') : q('sens') === 'demande' ? 'cherche' : q('sens') === 'offre' ? 'vend' : '', pays: estPays(q('pays').toLowerCase()) ? q('pays').toLowerCase() : '', de: estPays(q('de')) ? q('de') : '', vers: estPays(q('vers')) ? q('vers') : '', filiere: q('filiere'), ville: q('ville'), q: q('q') || q('recherche'), confiance: ['1', '2'].includes(q('confiance')) ? q('confiance') : '', categorie: q('categorie'), prix_min: q('prix_min'), prix_max: q('prix_max'), tri: q('tri') })
const f = reactive(lire())
const page = ref(1)
const annonces = ref<AnnonceMarche[]>([])
const total = ref<number | null>(null)
const attente = ref(false)
const panne = ref(false)
const ouvert = ref(false)
const interdits = ref(false)
let n = 0
const chercher = async (suite = false) => {
  const moi = ++n
  page.value = suite ? page.value + 1 : 1
  attente.value = true
  try {
    const p = new URLSearchParams({ page: String(page.value), par_page: '24' })
    for (const [k, v] of Object.entries(f)) if (v !== '') p.set(k, String(v))
    const r = await appel<{ total: number, annonces: AnnonceMarche[] }>('GET', `/annonces?${p}`)
    if (moi !== n) return
    annonces.value = suite ? [...annonces.value, ...r.annonces] : r.annonces
    total.value = r.total
    panne.value = false
  }
  catch { if (moi === n) panne.value = true }
  finally { if (moi === n) attente.value = false }
}
let delai: ReturnType<typeof setTimeout> | undefined
watch(f, () => {
  clearTimeout(delai)
  delai = setTimeout(() => {
    router.replace({ query: Object.fromEntries(Object.entries(f).filter(([, v]) => v !== '')) })
    chercher()
  }, 250)
})
onMounted(() => { charger(); chercher() })
onBeforeUnmount(() => clearTimeout(delai))
const actifs = computed(() => [f.de, f.vers, f.filiere, f.ville, f.confiance, f.categorie, f.prix_min, f.prix_max, f.q].filter(Boolean).length)
const effacer = () => Object.assign(f, { genre: '', pays: '', de: '', vers: '', filiere: '', ville: '', q: '', confiance: '', categorie: '', prix_min: '', prix_max: '', tri: '' })
const LIBRE = [['plant', 'recolte', 'produit='], ['star', 'artisanat', 'produit=artisanat'], ['package', 'materiel', 'quoi='], ['truck', 'camion', 'produit=transport-logistique'], ['plus', 'autre', '']]
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('annonces.titre')" :texte="x('annonces.texte')"><NuxtLink class="b p" :to="`${R}/publier`"><MarcheAzmIcone nom="plus" />{{ x('annonces.publier') }}</NuxtLink></MarcheAzmBandeau>
    <div class="w s2">
      <MarcheAzmRegarde v-model="f.pays" /><MarcheAzmPrudence />
      <div class="c s2 form"><div class="rang" style="justify-content: space-between"><div class="puces" role="group" :aria-label="x('annonces.type')"><button type="button" :aria-pressed="!f.genre" @click="f.genre = ''">{{ x('annonces.toutes') }}</button><button v-for="g in GENRES" :key="g" type="button" :aria-pressed="f.genre === g" @click="f.genre = g">{{ x(`sens.${g}`) }}</button></div><button type="button" class="b" :aria-expanded="ouvert" aria-controls="azm-filtres" @click="ouvert = !ouvert"><MarcheAzmIcone nom="adjustments" />{{ x('annonces.filtrer') }}{{ actifs ? ` (${actifs})` : '' }}</button></div>
        <div v-show="ouvert" id="azm-filtres" class="form"><label class="ch">{{ x('annonces.mot') }}<input v-model="f.q" type="search" maxlength="60" :placeholder="x('commun.ex_produit')"></label>
          <div class="g g3"><MarcheAzmChoixProduit v-model="f.filiere" sans-autre :libelle="x('guichet.produit')" :vide="x('donnee.tous_produits')" /><MarcheAzmChoixPays v-model="f.de" :libelle="x('donnee.de')" :vide="x('commun.toute_afrique')" /><MarcheAzmChoixPays v-model="f.vers" :libelle="x('donnee.vers')" :vide="x('commun.toute_afrique')" /></div>
          <div class="g g3"><label class="ch">{{ x('annonces.ville') }}<input v-model="f.ville" maxlength="60" placeholder="Korhogo"></label><label class="ch">{{ x('annonces.categorie') }}<select v-model="f.categorie"><option value="">{{ x('annonces.toutes') }}</option><option v-for="c in CATEGORIES.slice(1)" :key="c.key" :value="c.key">{{ t(c.label) }}</option></select></label><label class="ch">{{ x('annonces.tri') }}<select v-model="f.tri"><option value="">{{ x('annonces.recentes') }}</option><option value="price-asc">{{ t('marche.filtres.tri_prix_asc') }}</option><option value="price-desc">{{ t('marche.filtres.tri_prix_desc') }}</option></select></label></div>
          <div class="g g3"><label class="ch">{{ x('annonces.prix_min') }}<input v-model="f.prix_min" type="number" min="0"></label><label class="ch">{{ x('annonces.prix_max') }}<input v-model="f.prix_max" type="number" min="0"></label></div>
          <div><b>{{ x('annonces.confiance') }}</b><div class="puces" role="group" style="margin-top: .5rem"><button v-for="[v, k] in [['', 'tous'], ['1', 'contact'], ['2', 'verifies']]" :key="k" type="button" :aria-pressed="f.confiance === v" @click="f.confiance = v!">{{ x(`annonces.${k}`) }}</button></div></div>
          <button v-if="actifs" type="button" class="l" style="justify-self: start" @click="effacer">{{ x('annonces.effacer') }}</button></div></div>
      <section class="s2" aria-live="polite"><p v-if="total !== null"><b>{{ x('annonces.n', { n: total }, total) }}</b><template v-if="f.filiere && atlas"> · {{ nomFiliere(f.filiere) }}</template><template v-if="f.de || f.vers"> · {{ [f.de, f.vers].filter(Boolean).map(nom).join(' → ') }}</template></p>
        <div v-if="panne" class="vide">{{ x('commun.panne') }}<br><button type="button" class="b" @click="chercher()">{{ x('commun.reessayer') }}</button></div>
        <template v-else><p v-if="total === 0" class="vide s2">{{ x('annonces.rien') }}</p><div class="g g4 s2"><MarcheAzmAnnonce v-for="a in annonces" :key="a.id" :annonce="a" /><NuxtLink v-if="total !== null" class="vide" style="display: grid; place-content: center; justify-items: center; min-height: 220px" :to="`${R}/publier${f.genre ? `?genre=${f.genre}` : ''}`"><MarcheAzmIcone class="gd" nom="plus" /><h3>{{ x('annonces.et_vous') }}</h3><span>{{ x('annonces.et_vous_t') }}</span></NuxtLink></div>
          <p v-if="total && annonces.length < total" class="s2" style="text-align: center"><button type="button" class="b" :disabled="attente" @click="chercher(true)">{{ x('annonces.plus') }}</button></p></template></section>
      <section class="c pale g avous s"><div><h2>{{ x('annonces.a_vous') }}</h2><p>{{ x('annonces.a_vous_t') }}</p><button type="button" class="l" @click="interdits = true">{{ x('annonces.interdits') }}</button></div><div class="libre"><NuxtLink v-for="[i, k, p] in LIBRE" :key="k" class="outil centre" :to="`${R}/publier?genre=vend&${p}`"><MarcheAzmIcone class="gd" :nom="i!" /><b>{{ x(`annonces.l_${k}`) }}</b></NuxtLink></div></section>
    </div>
    <MarcheAzmFenetre v-model="interdits" :titre="x('annonces.interdits')"><ul class="gar"><li v-for="i in 5" :key="i" class="no"><MarcheAzmIcone nom="x" />{{ x(`annonces.non_${i}`) }}</li></ul><p class="s2">{{ x('annonces.loi') }}</p></MarcheAzmFenetre>
  </div>
</template>
