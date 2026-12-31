<script setup lang="ts">
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'

/** Une fiche du baobab. Une personnalité a ses accomplissements, une pratique ses gestes, un lieu ses souvenirs par époque. */
definePageMeta({ layout: 'afroconnect' })
interface Souvenir { id: string, decennie: number, texte: string, aussi: number, moi_aussi: boolean }
const { x, appel, rater, dire, compteRequis, nomPays, messageErreur, media } = useAfroconnect()
const slug = String(useRoute().params.slug)
const { data, refresh } = await useAsyncData(`afc-arbre-${slug}`, () => appel<{ fiche: FicheBaobab, souvenirs: Souvenir[] }>('GET', `/baobab/${slug}`).catch(() => null))
if (!data.value) { const e = useRequestEvent(); if (e) setResponseStatus(e, 404) }
useRelireConnecte(refresh)
const f = computed(() => data.value?.fiche)
const { deGenre } = useBaobabAfc()
const memes = deGenre(f.value?.genre ?? 'lieu')
const aussi = computed(() => memes.value.filter(y => y.slug !== slug).sort((a, b) => +(b.theme === f.value?.theme) - +(a.theme === f.value?.theme)).slice(0, 4))
const reactions = useReactionsAvis(() => [...(f.value ? [f.value] : []), ...aussi.value].flatMap(y => (y.id ? [{ id: y.id }] : [])), 'baobab_fiche')
const pays = computed(() => nomPays(f.value?.pays_code, f.value?.pays_nom))
const sous = computed(() => [f.value?.sous_titre, pays.value, f.value?.contenu.dates?.replace(/^Vers/, 'vers')].filter(Boolean).join(', '))
const garder = async (s: GardeFiche) => {
  if (!compteRequis() || !f.value) return
  try { await appel('PUT', `/baobab/${slug}/garde`, { sorte: f.value.garde === s ? null : s }); await refresh(); if (f.value.garde) dire(x(`baobab.garde_${f.value.genre}`)) }
  catch (e) { rater(e) }
}
const AFRICAINS = new Set<string>(PAYS_AFRICAINS_ISO2)
const partage = ref(false)
const photo = ref(false)
const onglet = ref<'quoi' | 'bien' | 'apprendre'>('quoi')
const apprend = ref(false)
/* ---- les souvenirs ---- */
const DECENNIES = [1950, 1960, 1970, 1980, 1990, 2000, 2010, 2020]
const souvenirs = computed(() => data.value?.souvenirs ?? [])
const dec = ref(souvenirs.value.at(-1)?.decennie ?? 1990)
const deLa = computed(() => souvenirs.value.filter(s => s.decennie === dec.value))
const texte = ref('')
const erreur = ref('')
const enCours = ref(false)
const deposer = async () => {
  if (!compteRequis() || enCours.value) return
  enCours.value = true; erreur.value = ''
  try { await appel('POST', `/baobab/${slug}/souvenirs`, { decennie: f.value?.genre === 'personnalite' ? Math.floor(new Date().getFullYear() / 10) * 10 : dec.value, texte: texte.value }); texte.value = ''; dire(x('baobab.depose')) }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const moiAussi = async (s: Souvenir) => { if (!compteRequis()) return; try { await appel(s.moi_aussi ? 'DELETE' : 'PUT', `/baobab/souvenirs/${s.id}/moi-aussi`); await refresh() } catch (e) { rater(e) } }
const source = computed(() => (/^https:\/\//.test(f.value?.source ?? '') ? f.value!.source! : ''))
const hote = computed(() => { try { return new URL(source.value).hostname.replace(/^www\./, '') } catch { return '' } })
const ACTION: Record<GenreFiche, GardeFiche> = { lieu: 'cle', personnalite: 'reconnu', pratique: 'apprend' }
useHead({ title: () => `${f.value?.nom ?? x('barre.baobab')} | Afroconnect` })
useApercuSocial(() => (f.value ? { titre: f.value.nom, description: f.value.resume || sous.value, type: 'article' } : null))
</script>

<template>
  <div v-if="!f" class="w s"><div class="vide"><h1>{{ x('baobab.absente') }}</h1><NuxtLink class="b p" to="/retrouve-amis/baobab">{{ x('barre.baobab') }}</NuxtLink></div></div>
  <div v-else>
    <section class="hero brun recit fiche-b"><div class="w"><div><NuxtLink class="l" :to="`/retrouve-amis/baobab?genre=${f.genre}`">{{ x(`baobab.${f.genre}`) }}</NuxtLink><h1>{{ f.nom }}</h1><p class="chapo">{{ sous }}</p><p v-if="f.allie" class="jeton n1">{{ x('baobab.allie') }}</p>
      <div class="rang s1"><AfroconnectEcouter :textes="[f.nom, sous, f.resume, ...(f.contenu.accomplissements ?? []).map(a => [a.quand, a.fait].filter(Boolean).join(' : ')), f.contenu.heritage, f.contenu.nuance, f.contenu.quoi, f.contenu.bien, f.contenu.apprendre]" /></div></div><img v-if="f.photo_url" class="sce photo" :src="media(f.photo_url)" :alt="f.nom"><AfroconnectScene v-else :nom="f.decor || DECOR_GENRE[f.genre]" /></div></section>
    <div class="w s2 g g73">
      <article class="c">
        <p v-if="f.resume" class="resume">{{ f.resume }}</p>
        <template v-if="f.genre === 'personnalite'"><h2>{{ x('baobab.accomplissements') }}</h2><dl class="faits-b"><div v-for="(a, i) in f.contenu.accomplissements" :key="i"><dt>{{ a.quand }}</dt><dd>{{ a.fait }}</dd></div></dl>
          <p v-if="f.contenu.heritage" class="av s1"><MarcheAzmIcone nom="star" /><span><b>{{ x('baobab.heritage') }}</b><br>{{ f.contenu.heritage }}</span></p><p v-if="f.contenu.nuance" class="av s1"><MarcheAzmIcone nom="info-circle" /><span><b>{{ x('baobab.nuance') }}</b><br>{{ f.contenu.nuance }}</span></p></template>
        <template v-else-if="f.genre === 'pratique'"><div class="puces"><template v-for="o in (['quoi', 'bien', 'apprendre'] as const)" :key="o"><button v-if="f.contenu[o]" type="button" :aria-pressed="onglet === o" @click="onglet = o">{{ x(`baobab.o_${o}`) }}</button></template></div><p class="resume s1" aria-live="polite">{{ f.contenu[onglet] }}</p>
          <template v-if="f.contenu.etapes?.length"><h2>{{ x('baobab.comment') }}</h2><ol class="gestes-b"><li v-for="(e, i) in f.contenu.etapes" :key="i"><i>{{ i + 1 }}</i>{{ e }}</li></ol><button type="button" class="b or s1" @click="apprend = true">{{ x('baobab.jouant') }}</button></template></template>
        <template v-else><h2>{{ x('baobab.souvenirs') }}</h2></template>

        <template v-if="f.genre !== 'personnalite'"><h3 v-if="f.genre === 'pratique'" class="s2">{{ x('baobab.vivre') }}</h3><div class="puces s1" role="group" :aria-label="x('baobab.epoque')"><button v-for="d in DECENNIES" :key="d" type="button" :aria-pressed="dec === d" @click="dec = d">{{ d }}<em v-if="souvenirs.some(s => s.decennie === d)">{{ souvenirs.filter(s => s.decennie === d).length }}</em></button></div>
          <ul class="lg s1"><li v-for="s in deLa" :key="s.id"><span class="dit">{{ x('commun.cite', { texte: s.texte }) }}</span><button type="button" class="b petit fin" :aria-pressed="s.moi_aussi" @click="moiAussi(s)">{{ x('baobab.moi_aussi') }} <em v-if="s.aussi">{{ s.aussi }}</em></button></li></ul><p v-if="!deLa.length" class="nt">{{ x('baobab.pas_souvenir', { d: dec }) }}</p></template>

        <AfroconnectReagir v-if="f.id" class="s2" :cible="{ type: 'baobab_fiche', id: f.id }" :resume="reactions[f.id]" />
        <div class="rang s2"><button type="button" class="b p" :aria-pressed="f.garde === ACTION[f.genre]" @click="garder(ACTION[f.genre])">{{ x(f.garde ? `baobab.garde_${f.genre}` : `baobab.garder_${f.genre}`) }}</button><button type="button" class="b" @click="partage = true"><MarcheAzmIcone nom="share" />{{ x('avis.partager') }}</button><button v-if="f.genre !== 'pratique'" type="button" class="b" @click="compteRequis() && (photo = true)"><MarcheAzmIcone nom="photo" />{{ x('baobab.photo_proposer') }}</button></div>
        <p v-if="f.photo_url && f.photo_credit" class="nt s1">{{ x('baobab.photo_par', { nom: f.photo_credit }) }}</p>
        <p v-if="source" class="s2"><a class="l" :href="source" target="_blank" rel="noopener noreferrer"><MarcheAzmIcone nom="external-link" />{{ x('baobab.savoir') }} : {{ f.contenu.nom_source || hote }}</a></p>
      </article>
      <aside v-if="f.genre !== 'personnalite'" class="c"><h2>{{ x('avis.et_vous') }}</h2><form class="form" @submit.prevent="deposer"><p>{{ x(f.genre === 'lieu' ? 'baobab.votre_lieu' : 'baobab.votre_pratique', { d: dec }) }}</p><label class="ch">{{ x('baobab.votre_souvenir') }}<small>{{ x('baobab.sans_nom') }}</small><textarea v-model="texte" rows="4" maxlength="160" /></label><AfroconnectDictee v-model="texte" :max="160" /><p v-if="erreur" class="er" role="alert">{{ erreur }}</p><button class="b p" :disabled="!texte.trim() || enCours">{{ x('baobab.deposer') }}</button><p class="nt">{{ x('baobab.relu') }}</p></form></aside>
      <aside v-else class="c"><h2>{{ x('baobab.pour_vous') }}</h2><form class="form" @submit.prevent="deposer"><p>{{ x('baobab.pour_vous_t') }}</p>
        <ul v-if="souvenirs.length" class="lg"><li v-for="s in souvenirs.slice(-3)" :key="s.id"><span class="dit">{{ x('commun.cite', { texte: s.texte }) }}</span></li></ul>
        <label class="ch">{{ x('baobab.votre_mot') }}<small>{{ x('baobab.sans_nom') }}</small><textarea v-model="texte" rows="4" maxlength="160" :placeholder="x('baobab.votre_mot_ex')" /></label><AfroconnectDictee v-model="texte" :max="160" /><p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
        <button class="b p" :disabled="enCours || !texte.trim()">{{ x('baobab.deposer') }}</button><p class="nt">{{ x('baobab.relu') }}</p></form>
        <p class="s1"><NuxtLink class="l" to="/retrouve-amis/activites/qui-suis-je">{{ x('baobab.jouer') }} {{ x('activites.quisuis') }}</NuxtLink></p></aside>
    </div>
    <div v-if="AFRICAINS.has(f.pays_code ?? '')" class="w s"><NuxtLink class="vers-pays" :to="`/afripulse/pays/${f.pays_code}/racines`"><AfroconnectScene nom="palabre" /><span><b>{{ pays }}</b><span>{{ x('baobab.pays_t') }}</span><em class="b or">{{ x('baobab.explorer') }}</em></span></NuxtLink></div>
    <section v-if="aussi.length" class="w s"><h2 class="tt">{{ x('baobab.aussi') }}</h2><div class="fiches"><AfroconnectFiche v-for="y in aussi" :key="y.slug" :fiche="y" :resume="y.id ? reactions[y.id] : undefined" /></div></section>
    <AfricansModalePartage :is-open="partage" :titre="x('avis.partager')" sans-mur :url="`/retrouve-amis/baobab/${slug}`" :texte-partage="[f.nom, f.resume].filter(Boolean).join('. ')" @close="partage = false">{{ f.resume }}</AfricansModalePartage>
    <AfroconnectProposerPhoto v-if="photo" v-model="photo" :slug="slug" />
    <AfroconnectApprendre v-if="apprend" v-model="apprend" :fiche="f" />
  </div>
</template>
