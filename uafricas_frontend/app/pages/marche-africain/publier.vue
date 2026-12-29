<script setup lang="ts">
/** Publier en trois gestes : quoi, où, qui. Rien de ce qui est tapé ne se perd (brouillon gardé sur l'appareil). */
import { estPays, FICHE } from '~/marche/calculs'
import type { Sens } from '~/marche/comprendre'
import type { AnnonceMarche } from '~/composables/useMarche'

definePageMeta({ layout: 'marche' })
const R = '/marche-africain'
const { x, appel, atlas, nomFiliere, nom, dire, rater, compte, chargerCompte, reponse } = useMarche()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const mien = useMonPays()
const route = useRoute()
useHead({ title: () => `${x('publier.titre_page')} | AfroZmarket` })
const GENRES: Array<[Sens, string]> = [['vend', 'building-store'], ['cherche', 'search'], ['investit', 'trending-up'], ['troc', 'arrows-exchange'], ['don', 'gift']]
const UNITES = ['kg', 'sacs', 'cartons', 'tonnes', 'conteneurs']
const IDEES: Record<Sens, number> = { vend: 5, cherche: 4, investit: 3, troc: 3, don: 3 }
const q = (k: string) => (typeof route.query[k] === 'string' ? (route.query[k] as string).slice(0, 200) : '')
const pas = ref(1)
const d = reactive({ genre: (GENRES.some(g => g[0] === q('genre')) ? q('genre') : 'vend') as Sens, filiere: /^[a-z-]*$/.test(q('produit')) ? q('produit') : '', produit: q('autre'), titre: '', quantite: q('quantite'), prix: '', texte: '', de: estPays(q('de')) ? q('de') : '', vers: estPays(q('vers')) ? q('vers') : '', ville: q('ville'), organisation: false, nom: '' })
const photo = ref<File | null>(null)
const vue = ref('')
const publiee = ref<AnnonceMarche | null>(null)
const envoi = ref(false)
const CLE = 'azm_brouillon'
onMounted(async () => {
  useMarche().charger()
  if (!Object.keys(route.query).length) try { Object.assign(d, JSON.parse(localStorage.getItem(CLE) ?? '{}')) } catch { /* brouillon illisible */ }
  if (q('piste')) { d.genre = 'investit'; d.titre ||= x(`investir.pistes.${q('piste')}.titre`); d.texte ||= q('apport') ? x(`publier.apport_${q('apport')}`) : '' }
  const c = await chargerCompte()
  d.nom ||= c?.nom_affiche ?? ''
  if (!d.de && !d.vers && mien.value) d[d.genre === 'cherche' ? 'vers' : 'de'] = mien.value
  watch(d, v => { if (!publiee.value) try { localStorage.setItem(CLE, JSON.stringify(v)) } catch { /* stockage fermé */ } })
})
onBeforeUnmount(() => { if (vue.value) URL.revokeObjectURL(vue.value) })
const cherche = computed(() => d.genre === 'cherche')
const chezSoi = computed(() => (cherche.value ? d.vers : d.de) || mien.value)
const propres = computed(() => (!atlas.value || !chezSoi.value ? [] : (cherche.value ? (atlas.value.achats[chezSoi.value] ?? []).map(a => a[0]) : atlas.value.ventes[chezSoi.value] ?? []).filter(f => f !== 'petrole').slice(0, 5)))
const ideeTexte = (i: number) => x(`publier.idees.${d.genre}_${i}`)
const basculerIdee = (i: number) => {
  const t = ideeTexte(i)
  d.texte = d.texte.includes(t) ? d.texte.replace(`${t}.`, '').replace(t, '').replace(/\s{2,}/g, ' ').trim() : `${d.texte.trim()}${d.texte.trim() && !/[.!?]$/.test(d.texte.trim()) ? '.' : ''} ${t}.`.trim()
}
const unite = (u: string) => { d.quantite = `${d.quantite.match(/^[\d\s.,]+/)?.[0]?.trim() || '10'} ${x(`publier.unites.${u}`)}` }
const choisirPhoto = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0]
  if (!f) return
  if (f.size > 10 * 1024 * 1024) return dire(x('publier.photo_lourde'), true)
  if (vue.value) URL.revokeObjectURL(vue.value)
  photo.value = f
  vue.value = URL.createObjectURL(f)
}
const apercu = computed<AnnonceMarche>(() => ({ id: '', titre: d.titre || (d.filiere || d.produit ? nomFiliere(d.filiere, d.produit) : x('publier.votre_titre')), genre: d.genre, filiere: d.filiere || null, filiere_nom: null, produit: d.produit, texte: d.texte, de: d.de || null, vers: d.vers || null, ville: d.ville || null, pays: [], quantite: d.quantite || null, prix: d.prix || null, photo: vue.value || null, date: '', etat: 'publiee', auteur: { id: '', nom: d.nom || compte.value?.nom || x('jeux.vous'), niveau: compte.value?.niveau ?? 0, type: compte.value?.type ?? null, photo: null } }) as AnnonceMarche)
const suivant = () => {
  if (pas.value === 1) {
    if (!d.filiere && !d.produit.trim()) {
      if (!d.titre.trim()) return dire(x('publier.manque_produit'), true)
      d.produit = d.titre.trim().slice(0, 40)
    }
    if (d.genre === 'investit' && d.texte.trim().length < 10) return dire(x('publier.manque_projet'), true)
  }
  if (pas.value === 2 && !d.de && !d.vers) return dire(x('publier.manque_pays'), true)
  pas.value++
  scrollTo({ top: 0 })
}
const publier = async () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  const c = await chargerCompte(true)
  if ((c?.niveau ?? 0) < 1) { dire(x('publier.confirmez'), true); return navigateTo(`${R}/compte?retour=publier`) }
  envoi.value = true
  try {
    const f = new FormData()
    for (const k of ['genre', 'filiere', 'produit', 'titre', 'quantite', 'prix', 'texte', 'de', 'vers', 'ville'] as const) f.append(k, d[k])
    if (d.nom.trim()) f.append('nom', d.nom)
    if (photo.value) f.append('photo', photo.value)
    publiee.value = await appel<AnnonceMarche>('POST', '/annonces', f)
    try { localStorage.removeItem(CLE) } catch { /* stockage fermé */ }
    scrollTo({ top: 0 })
  }
  catch (e) { rater(e) }
  finally { envoi.value = false }
}
const r = computed(() => (d.de && d.vers && d.de !== d.vers && d.filiere ? reponse(d.de, d.vers, d.filiere) : null))
const surCarte = (c: string) => { const a = cherche.value ? 'vers' : 'de', b = cherche.value ? 'de' : 'vers'; if (!d[a]) d[a] = c; else d[b] = c }
const teintes = computed(() => ({ ...(d.de ? { [d.de]: 't-4' } : {}), ...(d.vers ? { [d.vers]: 't-o' } : {}) }))
/** Après publication : les cinq pays qui en achètent (ou en vendent) le plus. */
const pistes = computed(() => {
  const at = atlas.value, a = publiee.value
  if (!at || !a?.filiere) return []
  const l = a.genre === 'cherche' ? at.vendeurs(a.filiere) : at.acheteurs(a.filiere).map(y => y.c)
  return l.filter(c => c !== chezSoi.value).slice(0, 5)
})
</script>

<template>
  <div class="w s2">
    <template v-if="publiee"><section class="c pale" role="status"><h1 class="rang serre"><MarcheAzmIcone class="gd vert" nom="check" />{{ x('publier.en_ligne') }}</h1><p class="s2">{{ x('publier.en_ligne_t') }}</p><div class="rang s2"><NuxtLink class="b p" :to="`${R}/${publiee.id}`">{{ x('publier.voir') }}</NuxtLink><NuxtLink class="b" :to="`${R}/mes-annonces`">{{ x('publier.gerer') }}</NuxtLink></div></section>
      <section v-if="pistes.length" class="s"><div class="tt"><h2>{{ x(publiee.genre === 'cherche' ? 'publier.ou_chercher' : 'publier.ou_vendre') }}</h2></div><div class="g g3"><NuxtLink v-for="c in pistes" :key="c" class="voisin" :to="`${R}/route/${publiee.genre === 'cherche' ? `${c}-${chezSoi}` : `${chezSoi}-${c}`}?produit=${publiee.filiere}`"><MarcheAzmDrapeau :pays="c" grand /><span style="flex: 1"><b>{{ nom(c) }}</b><small>{{ x('commun.voir_route') }}</small></span><MarcheAzmIcone nom="arrow-right" /></NuxtLink></div></section></template>
    <div v-else class="deuxcol apercu">
      <div class="form"><ol class="pas3"><li v-for="(k, i) in ['quoi', 'ou', 'qui']" :key="k" :class="{ fini: i + 1 < pas, ici: i + 1 === pas }" :aria-current="i + 1 === pas ? 'step' : undefined"><i><MarcheAzmIcone v-if="i + 1 < pas" nom="check" /><template v-else>{{ i + 1 }}</template></i>{{ x(`publier.${k}`) }}</li></ol>
        <h1>{{ x(pas === 1 ? `publier.q_${d.genre}` : pas === 2 ? 'publier.q_ou' : 'publier.q_qui') }}</h1>
        <template v-if="pas === 1"><div class="onglets" role="group" :aria-label="x('annonces.type')"><button v-for="[g, i] in GENRES" :key="g" type="button" :aria-pressed="d.genre === g" @click="d.genre = g"><MarcheAzmIcone :nom="i" />{{ x(`sens.${g}`) }}</button></div>
          <div class="g g3"><button v-for="f in propres" :key="f" type="button" class="voisin" :aria-pressed="d.filiere === f" @click="d.filiere = f; d.produit = ''"><MarcheAzmIcone :filiere="f" /><b>{{ nomFiliere(f) }}</b></button></div>
          <MarcheAzmChoixProduit v-model="d.filiere" v-model:autre="d.produit" :libelle="x('guichet.produit')" />
          <section class="c g photo2"><label class="photo-choix"><input type="file" accept="image/jpeg,image/png,image/webp" @change="choisirPhoto"><img v-if="vue" :src="vue" :alt="x('publier.votre_photo')"><span v-else class="rond"><MarcheAzmIcone nom="photo" /></span><b>{{ x(vue ? 'publier.changer_photo' : 'publier.photo') }}</b><small v-if="!vue">{{ x(cherche ? 'publier.photo_modele' : 'publier.photo_vraie') }}</small></label>
            <div class="form"><label class="ch">{{ x('publier.titre') }}<input v-model="d.titre" maxlength="80" :placeholder="x(cherche ? 'publier.ex_cherche' : 'publier.ex_vend')"></label>
              <div class="g g2"><label class="ch">{{ x(d.genre === 'investit' ? 'publier.besoin' : 'publier.quantite') }}<input v-model="d.quantite" maxlength="60" :placeholder="x(d.genre === 'investit' ? 'publier.ex_besoin' : 'publier.ex_quantite')"></label><label v-if="!['don', 'troc'].includes(d.genre)" class="ch">{{ x(cherche ? 'publier.budget' : d.genre === 'investit' ? 'publier.montant' : 'publier.prix') }} <small>{{ x('commun.facultatif') }}</small><input v-model="d.prix" maxlength="40" :placeholder="x('publier.a_discuter', { monnaie: FICHE[chezSoi]?.dev[0]?.[2] ?? 'USD' })"></label></div>
              <div v-if="['vend', 'cherche', 'don'].includes(d.genre)" class="puces" role="group" :aria-label="x('publier.unite')"><button v-for="u in UNITES" :key="u" type="button" :aria-pressed="d.quantite.endsWith(` ${x(`publier.unites.${u}`)}`)" @click="unite(u)">{{ x(`publier.unites.${u}`) }}</button></div>
              <label class="ch">{{ x('publier.mots') }} <small v-if="d.genre !== 'investit'">{{ x('commun.facultatif') }}</small><textarea v-model="d.texte" rows="3" maxlength="2000" :placeholder="x('publier.ex_mots')" /></label>
              <div class="puces" role="group" :aria-label="x('publier.idees_t')"><button v-for="i in IDEES[d.genre]" :key="i" type="button" :aria-pressed="d.texte.includes(ideeTexte(i))" @click="basculerIdee(i)"><MarcheAzmIcone :nom="d.texte.includes(ideeTexte(i)) ? 'check' : 'plus'" />{{ ideeTexte(i) }}</button></div></div></section></template>
        <div v-else-if="pas === 2" class="g g73"><section class="c form"><MarcheAzmChoixPays v-model="d[cherche ? 'vers' : 'de']" :libelle="x(cherche ? 'publier.livre' : 'donnee.de')" :vide="x('commun.toute_afrique')" /><MarcheAzmChoixPays v-model="d[cherche ? 'de' : 'vers']" :libelle="x(cherche ? 'publier.venu' : 'donnee.vers')" :vide="x('commun.toute_afrique')" /><p class="nt">{{ x('publier.pres') }}</p><label class="ch">{{ x('publier.ville') }}<input v-model="d.ville" maxlength="100" placeholder="Korhogo"></label><p v-if="r" class="av"><MarcheAzmIcone nom="bulb" /><span><b>{{ r.titre }}</b> {{ r.texte }}</span></p></section><MarcheAzmCarte :nom="x('publier.touchez')" :teintes="teintes" @choisir="surCarte" /></div>
        <section v-else class="c form"><div class="onglets" role="group"><button type="button" :aria-pressed="!d.organisation" @click="d.organisation = false"><MarcheAzmIcone nom="user" />{{ x('publier.mon_nom') }}</button><button type="button" :aria-pressed="d.organisation" @click="d.organisation = true"><MarcheAzmIcone nom="building-store" />{{ x('publier.une_org') }}</button></div><label class="ch">{{ x(d.organisation ? 'publier.nom_org' : 'publier.votre_nom') }}<input v-model="d.nom" maxlength="80" autocomplete="name"></label><p class="av"><MarcheAzmIcone nom="eye-off" />{{ x('publier.cache') }}</p></section>
        <div class="rang" style="justify-content: space-between"><span>{{ x('publier.etape', { n: pas }) }}</span><span class="rang serre"><button v-if="pas > 1" type="button" class="b" @click="pas--">{{ x('commun.precedent') }}</button><button v-if="pas < 3" type="button" class="b p" @click="suivant">{{ x('commun.suivant') }}<MarcheAzmIcone nom="arrow-right" /></button><button v-else type="button" class="b p" :disabled="envoi" @click="publier">{{ x('publier.publier') }}</button></span></div></div>
      <aside class="colle"><p class="nt" style="margin-bottom: .5rem">{{ x('publier.apercu') }}</p><MarcheAzmAnnonce :annonce="apercu" apercu /></aside>
    </div>
  </div>
</template>
