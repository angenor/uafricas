<script setup lang="ts">
/**
 * « Je vends / J'achète » : trois questions, la carte à côté. L'adresse tient
 * l'état (`?sens=&filiere=&de=&vers=`), les anciens liens du guichet y mènent.
 */
import { CODES, estPays } from '~/marche/calculs'

definePageMeta({ layout: 'marche' })
const { x, atlas, nom, le, du, nb, nomFiliere, montant, kilometres, reponse, dire, sigle } = useMarche()
const route = useRoute()
const router = useRouter()
const mien = useMonPays()
const R = '/marche-africain'
useHead({ title: () => `${x('guichet.titre')} | AfroZmarket`, meta: [{ name: 'description', content: () => x('guichet.description') }] })

const q = (k: string) => (typeof route.query[k] === 'string' ? route.query[k] as string : '')
const achete = computed(() => ['acheter', 'demande', 'cherche'].includes(q('sens')))
const moi = computed(() => { const c = q(achete.value ? 'vers' : 'de').toLowerCase(); return estPays(c) ? c : mien.value || 'ci' })
const autre = computed(() => { const c = q(achete.value ? 'de' : 'vers').toLowerCase(); return estPays(c) && c !== moi.value ? c : '' })
const f = computed(() => (/^[a-z-]+$/.test(q('filiere')) ? q('filiere') : ''))
const mettre = (n: { sens?: string, f?: string, moi?: string, autre?: string }) => {
  const sens = n.sens ?? (achete.value ? 'acheter' : 'vendre')
  const [m, a] = [n.moi ?? moi.value, n.autre ?? autre.value]
  const [de, vers] = sens === 'acheter' ? [a, m] : [m, a]
  return router.replace({ query: { sens, filiere: (n.f ?? f.value) || undefined, de: de || undefined, vers: vers || undefined } })
}
const choisirMoi = (c: string) => { if (c) { mien.value = c; mettre({ moi: c, autre: autre.value === c ? '' : autre.value }) } }
const choisirAutre = (c: string) => (c === moi.value ? dire(x('guichet.votre_pays_dit'), true) : mettre({ autre: c }))
const pas = computed(() => (!f.value ? 1 : !autre.value ? 2 : 3))
const [a, b] = [computed(() => (achete.value ? autre.value : moi.value)), computed(() => (achete.value ? moi.value : autre.value))]

const produits = computed(() => {
  const at = atlas.value
  if (!at) return []
  const [m, c] = [moi.value, autre.value]
  const l = c
    ? achete.value ? [...at.dejaVendu(c, m).map(z => z.f), ...(at.ventes[c] ?? [])] : [...at.places(m, c).map(z => z.f), ...at.dejaVendu(m, c).map(z => z.f), ...(at.ventes[m] ?? [])]
    : achete.value ? (at.achats[m] ?? []).map(z => z[0]) : at.ventes[m] ?? []
  return [...new Set(l)].filter(z => z !== 'petrole').slice(0, 8)
})
const candidats = computed(() => (atlas.value && f.value ? atlas.value.conseil(achete.value ? 'acheter' : 'vendre', f.value, moi.value) : []))
const dit = computed(() => (pas.value === 3 ? reponse(a.value, b.value, f.value) : null))
const teintes = computed(() => ({ ...Object.fromEntries(candidats.value.map(r => [r.o, 't-3'])), [moi.value]: achete.value ? 't-vers' : 't-de', ...(autre.value ? { [autre.value]: achete.value ? 't-de' : 't-vers' } : {}) }))
const etapes = computed(() => [
  { k: 'produit', v: f.value ? nomFiliere(f.value) : '', effacer: () => mettre({ f: '' }) },
  { k: achete.value ? 'depuis' : 'vers', v: autre.value ? nom(autre.value) : '', effacer: () => mettre({ autre: '' }) },
  { k: 'route', v: '', effacer: () => undefined },
])
const autreProduit = ref('')
watch(autreProduit, (p) => { if (p) navigateTo({ path: `${R}/publier`, query: { genre: achete.value ? 'cherche' : 'vend', produit: p, de: a.value || undefined, vers: b.value || undefined } }) })
</script>

<template>
  <div class="w s2">
    <MarcheAzmPret v-slot="{ at }">
      <div class="g deuxcol">
        <div>
          <div class="g g2">
            <div class="bascule" role="group" :aria-label="x('guichet.je_veux')"><button v-for="[k, i, t] in [['vendre', 'building-store', 'vend'], ['acheter', 'package', 'cherche']]" :key="k" type="button" :aria-pressed="(k === 'acheter') === achete" @click="mettre({ sens: k })"><MarcheAzmIcone :nom="(k === 'acheter') === achete ? 'check' : i" />{{ x(`sens.${t}`) }}</button></div>
            <MarcheAzmChoixPays :model-value="moi" :libelle="x('commun.je_vis')" @update:model-value="choisirMoi" />
          </div>
          <ol class="etapes s2"><li v-for="(e, i) in etapes" :key="e.k" :class="{ ok: e.v }" :aria-current="i + 1 === pas ? 'step' : undefined"><button v-if="e.v" type="button" class="rang serre" :aria-label="x('guichet.changer', { choix: e.v })" @click="e.effacer"><span><small>{{ x(`guichet.${e.k}`) }}</small> <b>{{ e.v }}</b></span><MarcheAzmIcone nom="x" /></button><span v-else>{{ i + 1 }} <b>{{ x(`guichet.${e.k}`) }}</b></span></li></ol>

          <template v-if="pas === 1">
            <h1>{{ x(achete ? 'guichet.que_cherchez' : 'guichet.que_vendez') }}</h1>
            <p class="s-t">{{ autre ? x(achete ? 'guichet.propose' : 'guichet.marche_avec', { pays: le(autre) }, nb(autre)) : x(achete ? 'guichet.achete_deja' : 'guichet.phares_de', { pays: le(moi), du: du(moi) }, nb(moi)) }}</p>
            <div class="s2"><MarcheAzmChoixProduit v-model:autre="autreProduit" :model-value="f" :libelle="x('guichet.produit')" :vide="x('guichet.chercher_produit')" @update:model-value="mettre({ f: $event })" /></div>
            <div class="g g4 s2"><button v-for="p in produits" :key="p" type="button" style="display: block; height: 100%" @click="mettre({ f: p })"><MarcheAzmTuile :filiere="p" inerte /></button></div>
            <p v-if="!autre" class="nt s2">{{ x('guichet.par_carte') }}</p>
          </template>
          <template v-else-if="pas === 2">
            <h1>{{ x(achete ? 'guichet.de_quel' : 'guichet.a_quel') }}</h1>
            <p class="s-t">{{ x(!candidats.length ? 'guichet.sans_donnees' : achete ? 'guichet.en_vendent' : 'guichet.en_achetent') }}</p>
            <ol class="lg s2"><li v-for="r in candidats" :key="r.o"><button type="button" class="tout" @click="choisirAutre(r.o)"><MarcheAzmDrapeau :pays="r.o" grand /><span style="flex: 1"><b>{{ nom(r.o) }}</b><small>{{ [kilometres(r.k), r.u && x('guichet.meme_union', { union: sigle(r.u) }), achete && x('guichet.rang', { n: r.rang }, r.rang)].filter(Boolean).join(' · ') }}</small></span><span v-if="!achete" class="gros vert" style="font-size: 1.2rem">{{ montant(r.v) }}</span><span v-else-if="r.p" class="vert">{{ x('guichet.fournit', { p: r.p }) }}</span><MarcheAzmIcone nom="arrow-right" /></button></li></ol>
            <div class="s2"><MarcheAzmChoixPays model-value="" :libelle="x('accueil.ou')" :vide="x('accueil.autre_pays')" :permis="CODES.filter(c => c !== moi)" @update:model-value="$event && choisirAutre($event)" /></div>
            <MarcheAzmSource />
          </template>
          <template v-else-if="dit">
            <h1>{{ dit.titre }}</h1>
            <div class="c rang s2"><MarcheAzmIcone class="gd" :filiere="f" /><div style="flex: 1 1 12rem"><h3>{{ nomFiliere(f) }}</h3><MarcheAzmPetiteRoute :de="a" :vers="b" /></div><span v-if="dit.achat"><span class="gros vert">{{ montant(dit.deja || dit.achat[1]) }}</span><br><small>{{ x(dit.deja ? 'guichet.deja' : 'guichet.a_prendre') }}</small></span></div>
            <p class="s2">{{ dit.texte }}</p>
            <div class="rang s2"><NuxtLink class="b p" :to="{ path: `${R}/route/${a}-${b}`, query: { produit: f, sens: achete ? 'acheter' : undefined } }"><MarcheAzmIcone nom="route" />{{ x('commun.voir_route') }}</NuxtLink><NuxtLink class="b" :to="{ path: `${R}/publier`, query: { genre: achete ? 'cherche' : 'vend', produit: f, de: a, vers: b } }"><MarcheAzmIcone nom="speakerphone" />{{ x(achete ? 'route.publier_demande' : 'route.publier_offre') }}</NuxtLink></div>
            <p class="nt s2">{{ x('guichet.pied') }}</p>
          </template>
        </div>
        <div class="fond-ocre" style="border-radius: 8px; padding: 1rem"><MarcheAzmCarte :nom="x('guichet.carte')" :teintes="teintes" :routes="autre ? [[a, b]] : []" @choisir="choisirAutre" /><ul class="legende c" style="padding: .6rem .9rem; width: fit-content"><li><i :class="achete ? 't-4' : 't-g'" />{{ x('guichet.votre_pays') }}</li><li v-if="candidats.length"><i class="t-3" />{{ x(achete ? 'filieres.en_vend' : 'filieres.en_achete') }}</li><li v-if="autre"><i :class="achete ? 't-g' : 't-4'" />{{ nom(autre) }}</li></ul><span class="sr-only">{{ at.periode }}</span></div>
      </div>
    </MarcheAzmPret>
  </div>
</template>
