<script setup lang="ts">
/** Les produits phares : par famille, par pays (ses spécialités ou ses achats), à la carte ou à la frappe. */
import { CODES, estPays } from '~/marche/calculs'
import { filiereRepond } from '~/marche/comprendre'

definePageMeta({ layout: 'marche' })
const { x, atlas, nom, le, nomFiliere, nomFamille, montant } = useMarche()
const route = useRoute()
const router = useRouter()
const R = '/marche-africain'
useHead({ title: () => `${x('filieres.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('filieres.description') }] })
const FAMILLES = ['agriculture', 'peche_elevage', 'mines', 'energie', 'industrie', 'services']
const lire = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
const pays = computed({ get: () => (estPays(lire('pays')) ? lire('pays') : ''), set: v => router.replace({ query: { ...route.query, pays: v || undefined } }) })
const famille = computed({ get: () => (FAMILLES.includes(lire('famille')) ? lire('famille') : ''), set: v => router.replace({ query: { ...route.query, famille: v || undefined } }) })
/** Pour un pays, l'un des deux sens est toujours montré ; pour toute l'Afrique, un second appui rend toute la liste. */
const sens = ref<'' | 'vend' | 'achete'>('')
const achats = computed(() => sens.value === 'achete')
const vend = computed(() => sens.value === 'vend' || (!!pays.value && !achats.value))
const basculer = (s: 'vend' | 'achete') => { sens.value = sens.value === s && !pays.value ? '' : s }
const dansLeSens = (f: string) => !sens.value || !!pays.value || !atlas.value || (achats.value ? atlas.value.acheteurs(f) : atlas.value.vendeurs(f)).length > 0
const q = ref(lire('q').slice(0, 60))
const survol = ref('')
const duPays = computed(() => { const at = atlas.value; return !at || !pays.value ? null : achats.value ? (at.achats[pays.value] ?? []).map(l => l[0]) : at.ventes[pays.value] ?? [] })
const liste = computed(() => {
  const l = (atlas.value?.filieres ?? []).filter(f => (!famille.value || f.famille === famille.value) && dansLeSens(f.slug) && (!duPays.value || duPays.value.includes(f.slug)) && (filiereRepond(f, q.value) || nomFiliere(f.slug).toLowerCase().includes(q.value.trim().toLowerCase())))
  return duPays.value ? l.sort((a, b) => duPays.value!.indexOf(a.slug) - duPays.value!.indexOf(b.slug)) : l.sort((a, b) => nomFiliere(a.slug).localeCompare(nomFiliere(b.slug)))
})
const groupes = computed(() => (duPays.value ? [{ k: '', l: liste.value }] : FAMILLES.map(k => ({ k, l: liste.value.filter(f => f.famille === k) })).filter(g => g.l.length)))
const sous = (f: string) => {
  const at = atlas.value!
  if (pays.value) return achats.value ? x('commun.montant_an', { montant: montant(at.achat(pays.value, f)?.[1]) }) : x('filieres.rang', { n: at.ventes[pays.value]!.indexOf(f) + 1 }, at.ventes[pays.value]!.indexOf(f) + 1)
  const v = at.vendeurs(f).length
  return v && !achats.value ? x('filieres.specialite', { n: v }, v) : x('filieres.achete_par', { n: at.acheteurs(f).length }, at.acheteurs(f).length)
}
const teintes = computed(() => {
  const at = atlas.value
  if (!at) return {}
  if (survol.value) return Object.fromEntries(at.vendeurs(survol.value).map(c => [c, 't-g']))
  if (pays.value) return { [pays.value]: 't-choisi' }
  if (!famille.value) return {}
  return Object.fromEntries(CODES.map((c) => { const n = (at.ventes[c] ?? []).filter(f => at.filiere[f]?.famille === famille.value).length; return [c, `t-${Math.min(4, n)}`] }))
})
const aller = (f: string) => (pays.value ? { path: `${R}/filieres/${f}`, query: { pays: pays.value } } : `${R}/filieres/${f}`)
</script>

<template>
  <div>
    <header class="tete"><div class="w tt cote" style="margin: 0 auto"><div><h1>{{ x('filieres.titre') }}</h1><p>{{ x('filieres.texte') }}</p></div><label class="phr" style="flex: 0 1 400px"><MarcheAzmIcone nom="search" /><input v-model="q" type="search" maxlength="60" :placeholder="x('filieres.exemple')" :aria-label="x('guichet.chercher_produit')"></label></div></header>
    <MarcheAzmPret>
      <div class="w s2 g lateral">
        <aside class="c form colle">
          <MarcheAzmChoixPays v-model="pays" :libelle="x('filieres.pays')" :vide="x('commun.toute_afrique')" />
          <div class="duo" role="group" :aria-label="x('filieres.titre')"><button type="button" :aria-pressed="vend" @click="basculer('vend')"><MarcheAzmIcone nom="building-store" />{{ x('filieres.specialites') }}</button><button type="button" :aria-pressed="achats" @click="basculer('achete')"><MarcheAzmIcone nom="package" />{{ x('filieres.achats') }}</button></div>
          <MarcheAzmCarte :nom="x('filieres.carte')" :teintes="teintes" @choisir="pays = $event" @ouvrir="navigateTo(`${R}/zlecaf/${$event}`)" />
          <p v-if="pays" class="rang"><NuxtLink class="l" :to="`${R}/zlecaf/${pays}`">{{ x('accueil.ouvrir_page', { pays: le(pays) }) }}</NuxtLink><button type="button" class="l" @click="pays = ''">{{ x('commun.toute_afrique') }}</button></p>
          <p v-else class="nt">{{ x(famille ? 'filieres.aide_famille' : 'filieres.aide') }}</p>
        </aside>
        <div>
          <div class="puces"><button type="button" :aria-pressed="!famille" @click="famille = ''">{{ x('filieres.tout') }}</button><button v-for="k in FAMILLES" :key="k" type="button" :aria-pressed="famille === k" @click="famille = k">{{ nomFamille(k) }}</button></div>
          <p class="s2" aria-live="polite"><b>{{ pays ? `${nom(pays)} : ` : '' }}{{ x('filieres.nombre', { n: liste.length }, liste.length) }}</b></p>
          <section v-for="g in groupes" :key="g.k" class="s2"><h2 v-if="g.k" style="margin-bottom: .75rem">{{ nomFamille(g.k) }}</h2><div class="g g4"><MarcheAzmTuile v-for="f in g.l" :key="f.slug" :filiere="f.slug" :sous="sous(f.slug)" :vers="aller(f.slug)" @mouseenter="survol = f.slug" @mouseleave="survol = ''" @focus="survol = f.slug" @blur="survol = ''" /></div></section>
          <div class="g g4 s2"><MarcheAzmTuile icone="plus" plus :titre="x('filieres.autre')" :sous="x('filieres.autre_t')" :vers="`${R}/publier${q ? `?produit=${encodeURIComponent(q)}` : ''}`" /></div>
          <p class="nt s2">{{ x('commun.photos') }}</p><MarcheAzmSource />
        </div>
      </div>
    </MarcheAzmPret>
  </div>
</template>
