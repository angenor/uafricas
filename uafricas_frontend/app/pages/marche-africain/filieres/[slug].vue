<script setup lang="ts">
/** Un produit : qui en achète, qui en a fait sa spécialité, les places à prendre, les membres et les organisations. */
import { photoFiliere } from '~/utils/photosFilieres'
import { CODES, sensible } from '~/marche/calculs'
import type { AnnonceMarche } from '~/composables/useMarche'

definePageMeta({ layout: 'marche' })
const route = useRoute()
const f = String(route.params.slug)
const { x, appel, atlas, nom, nomFiliere, nomFamille, montant } = useMarche()
const { obtenirFiliere } = useZlecaf()
const mien = useMonPays()
const R = '/marche-africain'
const { data: fiche, error } = await useAsyncData(`filiere-${f}`, () => obtenirFiliere(f))
// Une panne du serveur n'est pas un produit inconnu : les moteurs ne doivent pas retirer la page.
if (error.value && error.value.statusCode !== 404) throw createError({ statusCode: 503, statusMessage: 'Service indisponible', fatal: true })
if (!fiche.value) throw createError({ statusCode: 404, statusMessage: 'Produit inconnu', fatal: true })
const photo = photoFiliere(f)
const titre = computed(() => nomFiliere(f, fiche.value!.nom) === f ? fiche.value!.nom : nomFiliere(f))
useHead({ title: () => `${titre.value} | AfroZmarket` })
useApercuSocial(() => ({ titre: titre.value, description: x('filieres.description_une', { produit: titre.value }), image: photo?.url }))

const acheteurs = computed(() => atlas.value?.acheteurs(f) ?? [])
const vendeurs = computed(() => atlas.value?.vendeurs(f) ?? [])
const total = computed(() => acheteurs.value.reduce((s, r) => s + r.x[1], 0))
const tous = ref(false)
const teintes = computed(() => ({ ...Object.fromEntries(CODES.map(c => [c, 't-0'])), ...Object.fromEntries(acheteurs.value.map((r, i) => [r.c, i < 6 ? 't-4' : 't-2'])), ...Object.fromEntries(vendeurs.value.map(c => [c, 't-g'])) }))
const places = computed(() => {
  const at = atlas.value
  if (!at) return []
  const vus = new Set<string>()
  return vendeurs.value.flatMap(a => acheteurs.value.filter(r => r.c !== a && !sensible(a, r.c)).flatMap(r => at.places(a, r.c).filter(p => p.f === f))).filter(p => p.p < 35).sort((p, q) => q.n - p.n)
    .filter((p) => { if (vus.has(p.a) || vus.has(`>${p.b}`)) return false; vus.add(p.a).add(`>${p.b}`); return true }).slice(0, 6)
})
/** Une ligne mène à la route : depuis chez soi si on peut vendre ici, sinon la page du pays. */
const versAcheteur = (c: string) => (mien.value && mien.value !== c ? `${R}/route/${mien.value}-${c}?produit=${f}` : `${R}/zlecaf/${c}?onglet=achats`)
const versVendeur = (c: string) => (mien.value && mien.value !== c ? `${R}/route/${c}-${mien.value}?produit=${f}&sens=acheter` : `${R}/zlecaf/${c}`)
const { data: annonces } = useAsyncData(`azm-filiere-annonces-${f}`, () => appel<{ total: number, annonces: AnnonceMarche[] }>('GET', `/annonces?filiere=${f}&par_page=4`), { server: false })
</script>

<template>
  <div>
    <header class="tete deux"><div class="w">
      <div><p class="rang serre"><MarcheAzmIcone :filiere="f" /><b>{{ nomFamille(fiche!.famille) }}</b></p><h1>{{ titre }}</h1>
        <p v-if="atlas" style="margin-top: .75rem">{{ vendeurs.length ? x('filieres.phare', { n: vendeurs.length }, vendeurs.length) : '' }} {{ acheteurs.length ? x('filieres.acheteurs', { n: acheteurs.length, total: montant(total) }, acheteurs.length) : x('filieres.sans_achat') }}</p>
        <div class="rang" style="margin-top: 1.25rem"><NuxtLink class="b p" :to="`${R}/guichet?sens=vendre&filiere=${f}`">{{ x('filieres.jen_vends') }}</NuxtLink><NuxtLink class="b" :to="`${R}/guichet?sens=acheter&filiere=${f}`">{{ x('filieres.jen_cherche') }}</NuxtLink></div></div>
      <figure v-if="photo" class="photo"><img :src="photo.url" :alt="photo.sujet_fr"><figcaption>{{ photo.auteur }}, {{ photo.licence }}. <a class="l" :href="photo.url_source" target="_blank" rel="noopener">Commons</a></figcaption></figure>
    </div></header>
    <MarcheAzmPret>
      <div class="w s2 g g73">
        <section class="c"><h2>{{ x('filieres.qui_achete') }}</h2>
          <NuxtLink v-for="r in acheteurs.slice(0, tous ? 54 : 10)" :key="r.c" class="ligne cinq" :to="versAcheteur(r.c)"><MarcheAzmDrapeau :pays="r.c" /><b>{{ nom(r.c) }}</b><u><i class="brun" :style="{ width: `${Math.max(3, r.x[1] / acheteurs[0]!.x[1] * 100)}%` }" /></u><em>{{ montant(r.x[1]) }}</em><span class="parts"><span v-for="[p, n] in r.x[2].slice(0, 2)" :key="p" class="jeton" :title="nom(p)"><MarcheAzmDrapeau :pays="p" /><span class="sr-only">{{ nom(p) }}</span>{{ n }} %</span></span></NuxtLink>
          <p v-if="!acheteurs.length" class="nt">{{ x('filieres.sans_achat') }}</p>
          <button v-if="acheteurs.length > 10 && !tous" type="button" class="l" style="margin-top: .75rem" @click="tous = true">{{ x('filieres.voir_n', { n: acheteurs.length }) }}</button></section>
        <section class="c"><MarcheAzmCarte :nom="x('filieres.carte_un', { produit: titre })" :teintes="teintes" @choisir="navigateTo(`${R}/zlecaf/${$event}`)" /><ul class="legende"><li><i class="t-g" />{{ x('filieres.en_vend') }}</li><li><i class="t-4" />{{ x('filieres.en_achete') }}</li></ul></section>
      </div>
      <div class="w">
        <section v-if="vendeurs.length" class="s"><div class="tt"><h2>{{ x('filieres.de_ces_pays') }}</h2></div><div class="g g4"><NuxtLink v-for="c in vendeurs" :key="c" class="voisin" :to="versVendeur(c)"><MarcheAzmDrapeau :pays="c" /><b style="flex: 1">{{ nom(c) }}</b><small>{{ x('filieres.rang', { n: atlas!.ventes[c]!.indexOf(f) + 1 }, atlas!.ventes[c]!.indexOf(f) + 1) }}</small></NuxtLink></div></section>
        <section v-if="places.length" class="s"><div class="tt"><h2>{{ x('accueil.places') }}</h2></div><div class="g g3"><MarcheAzmPlace v-for="p in places" :key="p.a" :place="p" /></div></section>
        <MarcheAzmSource />
        <section class="s"><div class="tt cote"><h2>{{ x('filieres.annonces') }}</h2><NuxtLink v-if="annonces?.total" class="l" :to="`${R}/annonces?filiere=${f}`">{{ x('commun.tout_voir') }}</NuxtLink></div>
          <div v-if="annonces?.annonces.length" class="g g4"><MarcheAzmAnnonce v-for="n in annonces.annonces" :key="n.id" :annonce="n" /></div>
          <div v-else class="vide">{{ x('accueil.aucune_annonce') }}<br><NuxtLink class="b p" :to="`${R}/publier?produit=${f}`">{{ x('accueil.premier') }}</NuxtLink></div></section>
        <section v-if="fiche!.acteurs?.length" class="s c"><h2>{{ x('filieres.organisations') }}</h2><MarcheAzmContacts :acteurs="fiche!.acteurs" /></section>
        <NuxtLink class="bande s" :to="`${R}/activites/prix?filiere=${f}`"><span class="rond"><MarcheAzmIcone nom="tag" /></span><div><h3>{{ x('filieres.prix') }}</h3><p>{{ x('filieres.prix_t') }}</p></div><MarcheAzmIcone nom="arrow-right" /></NuxtLink>
      </div>
    </MarcheAzmPret>
  </div>
</template>
