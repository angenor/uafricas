<script setup lang="ts">
/** L'annuaire : quatre familles, seize métiers. Il s'ouvre sur le pays du membre. AfroZtransit se cherche par trajet. */
import { estPays } from '~/marche/calculs'
import { FAMILLES_ACTEUR, ICONE_ACTEUR, familleDe } from '~/marche/metiers'
import type { ActeurAPI, ActeurListeAPI } from '~/composables/useZlecaf'

definePageMeta({ layout: 'marche' })
const R = '/marche-africain'
const { x, appel, nom, au, fr } = useMarche()
const mien = useMonPays()
const route = useRoute()
const router = useRouter()
const q = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
const metier = q('metier') || q('type_acteur')
const f = reactive({ famille: FAMILLES_ACTEUR.some(y => y.cle === q('famille')) ? q('famille') : metier ? familleDe(metier) : '', metier, pays: estPays(q('pays').toLowerCase()) ? q('pays').toLowerCase() : '', filiere: q('filiere'), de: estPays(q('de')) ? q('de') : '', vers: estPays(q('vers')) ? q('vers') : '', q: q('q') })
useHead({ title: () => `${x('annuaire.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('annuaire.texte') }] })
const liste = ref<ActeurAPI[] | null>(null)
const total = ref(0)
const panne = ref(false)
const vu = ref<ActeurAPI | null>(null)
let n = 0
const chercher = async () => {
  const moi = ++n
  const p = new URLSearchParams({ par_page: '200' })
  const envoyes: Record<string, string> = { type_acteur: f.metier, pays: f.pays, filiere: f.filiere, recherche: f.q.trim(), ...(f.famille === 'transit' ? { de: f.de, vers: f.vers } : {}) }
  for (const [k, v] of Object.entries(envoyes)) if (v) p.set(k, v)
  try { const r = await appel<ActeurListeAPI>('GET', `/acteurs?${p}`); if (moi === n) { liste.value = r.acteurs; total.value = r.total; panne.value = false } }
  catch { if (moi === n) panne.value = true }
}
let delai: ReturnType<typeof setTimeout> | undefined
const changer = () => { clearTimeout(delai); delai = setTimeout(() => { router.replace({ query: Object.fromEntries(Object.entries(f).filter(([, v]) => v)) }); chercher() }, 250) }
onMounted(() => {
  useMarche().charger()
  if (!Object.keys(route.query).length && mien.value) f.pays = mien.value
  chercher()
  watch(f, changer)
})
onBeforeUnmount(() => clearTimeout(delai))
const metiers = computed(() => FAMILLES_ACTEUR.find(y => y.cle === f.famille)?.types ?? [])
const filtree = computed(() => (liste.value ?? []).filter(a => !f.famille || familleDe(a.type_acteur) === f.famille))
const blocs = computed(() => [{ k: 'officiels', l: filtree.value.filter(a => a.origine === 'publique') }, { k: 'membres', l: filtree.value.filter(a => a.origine !== 'publique') }].filter(b => b.l.length))
const max = reactive<Record<string, number>>({ officiels: 24, membres: 24 })
const inscrire = computed(() => `${R}/inscrire?${new URLSearchParams(Object.entries({ metier: f.metier, pays: f.pays, de: f.de, vers: f.vers }).filter(([, v]) => v) as string[][])}`)
const OUTILS = [['coin', 'e-Tariff Book', 'tarif', 'https://etariff.au-afcfta.org'], ['alert-triangle', 'tradebarriers.africa', 'obstacle', 'https://www.tradebarriers.africa'], ['coins', 'PAPSS', 'payer', 'https://papss.com'], ['id-badge-2', 'Visa Openness', 'visa', 'https://www.visaopenness.org']]
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="f.famille === 'transit' ? `AfroZtransit${f.pays ? `, ${nom(f.pays)}` : ''}` : x('annuaire.titre_pays', { ou: f.pays ? (fr ? au(f.pays) : `in ${nom(f.pays)}`) : x('annuaire.en_afrique') })" :texte="x(f.famille === 'transit' ? 'familles_acteur.transit_t' : 'annuaire.texte')"><NuxtLink class="b p" :to="inscrire"><MarcheAzmIcone nom="plus" />{{ x('annuaire.inscrire') }}</NuxtLink></MarcheAzmBandeau>
    <div class="w s2">
      <p style="margin-bottom: 1rem"><NuxtLink class="rang serre" :to="inscrire"><MarcheAzmIcone nom="world" /><span><b>{{ x('annuaire.zones') }}</b> {{ x('annuaire.gratuit') }}</span><MarcheAzmIcone nom="arrow-right" /></NuxtLink></p>
      <MarcheAzmRegarde v-model="f.pays" />
      <div class="c form s2"><div class="familles" role="group" :aria-label="x('annuaire.familles')"><button v-for="k in [{ cle: '', icone: 'users-group' }, ...FAMILLES_ACTEUR]" :key="k.cle" type="button" :aria-pressed="f.famille === k.cle" @click="f.famille = k.cle; f.metier = ''"><MarcheAzmIcone :nom="k.icone" />{{ k.cle ? x(`familles_acteur.${k.cle}`) : x('annuaire.tous') }}</button></div>
        <div v-if="metiers.length" class="puces" role="group"><button type="button" :aria-pressed="!f.metier" @click="f.metier = ''">{{ x('annuaire.tous') }}</button><button v-for="m in metiers" :key="m" type="button" :aria-pressed="f.metier === m" @click="f.metier = m"><MarcheAzmIcone :nom="ICONE_ACTEUR[m]!" />{{ x(`metiers.${m}`) }}</button></div>
        <div v-if="f.famille === 'transit'" class="g g2"><MarcheAzmChoixPays v-model="f.de" :libelle="x('donnee.de')" :vide="x('commun.toute_afrique')" /><MarcheAzmChoixPays v-model="f.vers" :libelle="x('donnee.vers')" :vide="x('commun.toute_afrique')" /></div>
        <div class="g g2"><label class="ch"><span class="sr-only">{{ x('annuaire.chercher') }}</span><input v-model="f.q" type="search" maxlength="60" :placeholder="x('annuaire.chercher')"></label><MarcheAzmChoixProduit v-model="f.filiere" sans-autre :libelle="x('guichet.produit')" :vide="x('donnee.tous_produits')" /></div></div>
      <div v-if="panne" class="vide s2">{{ x('commun.panne') }}<br><button type="button" class="b" @click="chercher">{{ x('commun.reessayer') }}</button></div>
      <template v-else><section v-for="b in blocs" :key="b.k" class="s"><div class="tt"><h2>{{ x(`annuaire.b_${b.k}`) }}</h2><p>{{ x(`annuaire.b_${b.k}_t`, { n: b.l.length }, b.l.length) }}</p></div>
          <div class="g g3"><article v-for="a in b.l.slice(0, max[b.k])" :key="a.id" class="c form fiche-org"><div class="rang serre" style="flex-wrap: nowrap; align-items: start"><span class="rond"><MarcheAzmIcone :nom="ICONE_ACTEUR[a.type_acteur] ?? 'building-bank'" /></span><div style="min-width: 0"><small class="rang serre"><MarcheAzmDrapeau v-if="a.pays" :pays="a.pays.code_iso2.toLowerCase()" />{{ a.pays ? nom(a.pays.code_iso2.toLowerCase()) : x('commun.toute_afrique') }}{{ a.ville ? `, ${a.ville}` : '' }}</small><h3>{{ a.nom }}</h3><MarcheAzmNiveau v-if="a.origine === 'inscription'" :niveau="a.niveau" type="com" /></div></div>
              <p class="coupe" lang="fr">{{ a.description }}</p><MarcheAzmPetiteRoute v-for="(r, i) in (a.routes ?? []).slice(0, 3)" :key="i" :de="r[0]" :vers="r[1]" />
              <div class="rang serre" style="align-self: end"><button type="button" class="b petit" @click="vu = a">{{ x('annuaire.voir') }}</button><a v-if="a.site_web" class="b petit" :href="/^https?:/i.test(a.site_web) ? a.site_web : `https://${a.site_web}`" target="_blank" rel="noopener nofollow" :aria-label="`${x('annuaire.site')} : ${a.nom}`"><MarcheAzmIcone nom="world" />{{ x('annuaire.site') }}</a><a v-if="a.origine === 'publique' && a.source_url && a.source_url !== a.site_web" class="l" :href="a.source_url" target="_blank" rel="noopener">{{ x('commun.source') }}</a></div></article></div>
          <p v-if="b.l.length > max[b.k]!" class="s2" style="text-align: center"><button type="button" class="b" @click="max[b.k]! += 24">{{ x('annonces.plus') }}</button></p></section>
        <p v-if="liste && !blocs.length" class="vide s">{{ x('annuaire.vide') }}<br><button v-if="f.pays" type="button" class="b" @click="f.pays = ''">{{ x('commun.voir_54') }}</button></p></template>
      <NuxtLink class="bande s" :to="inscrire"><span class="rond"><MarcheAzmIcone nom="building-store" /></span><div><h3>{{ x('annuaire.construit') }}</h3><p>{{ x('annuaire.construit_t') }}</p></div><span class="b p">{{ x('annuaire.inscrire') }}</span></NuxtLink>
      <section class="s"><div class="tt"><h2>{{ x('annuaire.pour_afrique') }}</h2></div><div class="g g4"><a v-for="[i, t, k, u] in OUTILS" :key="t" class="voisin" :href="u" target="_blank" rel="noopener"><span class="rond"><MarcheAzmIcone :nom="i!" /></span><span><b>{{ t }}</b><small>{{ x(`annuaire.o_${k}`) }}</small></span></a></div></section>
    </div>
    <MarcheAzmFenetre v-if="vu" :model-value="true" :titre="vu.nom" @update:model-value="vu = null"><MarcheAzmFiche :acteur="vu" /></MarcheAzmFenetre>
  </div>
</template>
