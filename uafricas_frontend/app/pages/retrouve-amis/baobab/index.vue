<script setup lang="ts">
/** Sous le baobab : huit fruits à toucher, ou une liste à parcourir par genre et par thème. */
definePageMeta({ layout: 'afroconnect' })
const { x, nomPays } = useAfroconnect()
const route = useRoute()
const { fiches: toutes, status } = useBaobabAfc()
const pays = useCookie<string>('afc_pays', { maxAge: 31_536_000, sameSite: 'lax', default: () => '' })
/** Les fiches de votre pays passent devant ; aucune ne disparaît. */
const fiches = computed(() => (pays.value ? [...toutes.value].sort((a, b) => +(b.pays_code === pays.value) - +(a.pays_code === pays.value)) : toutes.value))
const GENRES: Array<{ cle: GenreFiche, icone: string }> = [{ cle: 'lieu', icone: 'd-lieu' }, { cle: 'personnalite', icone: 'd-personnalite' }, { cle: 'pratique', icone: 'd-pratique' }]
const THEMES: Record<GenreFiche, readonly string[]> = { lieu: THEMES_LIEU, personnalite: THEMES_PERSONNALITE, pratique: THEMES_PRATIQUE }
const genre = computed(() => GENRES.find(g => g.cle === route.query.genre)?.cle ?? null)
const theme = computed(() => String(route.query.theme ?? ''))
const texte = ref(String(route.query.q ?? ''))
const cherche = ref(!!texte.value)
const plat = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
const trouve = (f: FicheBaobab) => plat([f.nom, f.sous_titre, f.resume, nomPays(f.pays_code, f.pays_nom)].join(' ')).includes(plat(texte.value.trim()))
const vues = computed(() => fiches.value.filter(f => (!genre.value || f.genre === genre.value) && (!theme.value || f.theme === theme.value || f.theme_2 === theme.value) && (!texte.value.trim() || trouve(f))))
const themes = computed(() => (genre.value ? THEMES[genre.value].filter(t => fiches.value.some(f => f.genre === genre.value && (f.theme === t || f.theme_2 === t))) : []))
const max = ref(24)
watch([genre, theme, texte], () => { max.value = 24 })
/* ---- l'arbre ---- */
const PLACES = [[8, 40], [20.5, 56], [32, 37], [43.5, 54], [56.5, 54], [68, 38], [79.5, 55], [92, 41]]
const secousse = ref(0)
/** Un genre après l'autre, pour que l'arbre porte de tout. */
const fruits = computed(() => {
  const parGenre = GENRES.map((g) => { const l = fiches.value.filter(f => f.genre === g.cle); return secousse.value ? melanger(l) : l })
  const r: FicheBaobab[] = []
  for (let i = 0; r.length < 8 && parGenre.some(l => l[i]); i++) for (const l of parGenre) if (l[i] && r.length < 8) r.push(l[i]!)
  return r
})
const lien = (q: Record<string, string>) => ({ path: '/retrouve-amis/baobab', query: q })
const filtrer = (t: string) => navigateTo({ ...lien({ genre: genre.value!, ...(t ? { theme: t } : {}) }) }, { replace: true })
const reactions = useReactionsAvis(() => vues.value.slice(0, max.value).flatMap(y => (y.id ? [{ id: y.id }] : [])), 'baobab_fiche')
useHead({ title: () => `${x(genre.value ? `baobab.${genre.value}` : 'barre.baobab')} | Afroconnect` })
useApercuSocial(() => ({ titre: x('barre.baobab'), description: x('baobab.chapo'), type: 'website' }))
</script>

<template>
  <div>
    <section v-if="genre === 'personnalite'" class="hero terre"><div class="w admire">
      <div><h1>{{ x('baobab.personnalite') }}</h1><p class="chapo">{{ x('baobab.personnalite_c') }} {{ x('baobab.reconnaitre') }}</p>
        <nav class="genres" :aria-label="x('barre.baobab')"><NuxtLink v-for="g in GENRES.filter(y => y.cle !== genre)" :key="g.cle" :to="lien({ genre: g.cle })" :data-genre="g.cle"><AfroconnectIcone :nom="g.icone" :taille="44" /><span><b>{{ x(`baobab.${g.cle}`) }}</b><small>{{ x(`baobab.${g.cle}_t`) }}</small></span></NuxtLink></nav></div>
      <AfroconnectDevine />
    </div></section>
    <section v-else class="baobab" :class="{ seul: genre }">
      <div class="w"><h1>{{ x(genre ? `baobab.${genre}` : 'barre.baobab') }}</h1><p>{{ x(genre ? `baobab.${genre}_c` : 'baobab.chapo') }}</p>
        <nav class="genres" :aria-label="x('barre.baobab')"><NuxtLink v-for="g in GENRES" :key="g.cle" :to="lien(genre === g.cle ? {} : { genre: g.cle })" :data-genre="g.cle" :aria-current="genre === g.cle ? 'page' : undefined"><AfroconnectIcone :nom="g.icone" :taille="44" /><span><b>{{ x(`baobab.${g.cle}`) }}</b><small>{{ x(`baobab.${g.cle}_t`) }}</small></span></NuxtLink></nav></div>
      <div v-if="!genre && !cherche && fruits.length" class="arbre"><img src="/afroconnect/arbre.svg" alt="">
        <ul :key="secousse"><li v-for="(f, i) in fruits" :key="f.slug" :style="{ '--gx': `${PLACES[i]![0]}%`, '--gy': `${PLACES[i]![1]}%` }" :data-genre="f.genre"><NuxtLink :to="`/retrouve-amis/baobab/${f.slug}`"><AfroconnectScene :nom="f.decor || DECOR_GENRE[f.genre]" /><span><b>{{ f.nom }}</b><small>{{ x(`baobab.un_${f.genre}`) }}</small></span></NuxtLink></li></ul>
        <div class="outils"><button v-if="fiches.length > 8" type="button" class="b" @click="secousse++"><MarcheAzmIcone nom="refresh" />{{ x('baobab.secouer') }}</button><button type="button" class="l" @click="cherche = true"><MarcheAzmIcone nom="search" />{{ x('baobab.je_sais') }}</button></div></div>
    </section>
    <div class="w">
      <div v-if="status !== 'pending' && !fiches.length" class="vide s2"><h2>{{ x('baobab.vide') }}</h2><p>{{ x('baobab.vide_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/baobab/proposer">{{ x('proposer.une') }}</NuxtLink></div>
      <section v-else-if="genre || cherche" class="s2">
        <label class="ch">{{ x('baobab.je_sais') }}<input v-model="texte" type="search" maxlength="60" :placeholder="x('baobab.ex')"></label>
        <div v-if="themes.length" class="puces s1"><button type="button" :aria-pressed="!theme" @click="filtrer('')">{{ x('commun.tous') }}</button><button v-for="t in themes" :key="t" type="button" :aria-pressed="theme === t" @click="filtrer(t)"><AfroconnectIcone :nom="iconeTheme(genre!, t)" :taille="26" />{{ x(`baobab.t_${genre}_${t}`) }}</button></div>
        <p class="nt s1" role="status">{{ x('baobab.n', { n: vues.length }, vues.length) }}</p>
        <div class="fiches s1"><AfroconnectFiche v-for="f in vues.slice(0, max)" :key="f.slug" :fiche="f" :resume="f.id ? reactions[f.id] : undefined" /></div>
        <p v-if="vues.length > max" class="centre s1"><button type="button" class="b" @click="max += 24">{{ x('baobab.suite') }}</button></p>
        <button v-if="!genre" type="button" class="l s1" @click="cherche = false; texte = ''">{{ x('baobab.arbre') }}</button>
      </section>
      <AfroconnectPaysCoeur v-if="fiches.length" v-model="pays" />
      <section v-if="genre === 'pratique'" class="s"><div class="tt"><h2>{{ x('baobab.choisir') }}</h2></div><div class="g g2"><div class="c pale"><h3>{{ x('baobab.ici') }}</h3><p>{{ x('baobab.ici_t') }}</p><p class="s1 nt">{{ x('baobab.ici_ex') }}</p></div><div class="c"><h3>Goodways</h3><p>{{ x('baobab.goodways_t') }}</p><p class="s1 nt">{{ x('baobab.goodways_ex') }}</p><NuxtLink class="b s1" to="/universite/gouvernance/goodways">{{ x('baobab.goodways') }}</NuxtLink></div></div></section>
      <section v-if="fiches.length" class="bande s"><AfroconnectIcone nom="le-baobab" :taille="72" /><div><b>{{ x('proposer.manque') }}</b><br>{{ x('proposer.manque_t') }}</div><NuxtLink class="b p" :to="`/retrouve-amis/baobab/proposer${genre ? `?genre=${genre}` : ''}`">{{ x('proposer.une') }}</NuxtLink></section>
    </div>
  </div>
</template>
