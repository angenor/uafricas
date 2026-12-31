<script setup lang="ts">
/** Afroconnect, l'accueil : une recherche, des visages, et trois raisons d'écrire. */
definePageMeta({ layout: 'afroconnect' })
interface Accueil { avis: number, retrouvailles: number, pays: Array<{ code: string, nom: string, avis: number }>, recents: AvisCarte[], du_jour: AvisCarte | null }
const { x, appel, nomPays } = useAfroconnect()
const R = '/retrouve-amis'
const pays = useCookie<string>('afc_pays', { maxAge: 31_536_000, sameSite: 'lax', default: () => '' })
const { data: a, error, refresh } = await useAsyncData<Accueil>('afc-accueil', () => appel('GET', pays.value ? `/accueil?pays=${pays.value}` : '/accueil'), { watch: [pays] })
useRelireConnecte(refresh)
const { data: histoire } = await useAsyncData<FicheBaobab[]>('afc-histoire', () => appel<FicheBaobab[]>('GET', '/baobab').then(l => l.filter(f => f.genre === 'personnalite')).catch(() => []), { default: () => [] })
const lien = ref<LienAvis | ''>('')
const filtre = ref<AvisCarte[] | null>(null)
watch(lien, async (l) => { filtre.value = l ? (await appel<{ avis: AvisCarte[] }>('GET', `/public/rechercher?par_page=8&lien=${l}`).catch(() => ({ avis: [] }))).avis : null })
const jour = computed(() => (lien.value ? null : a.value?.du_jour ?? null))
const cartes = computed(() => (filtre.value ?? a.value?.recents ?? []).filter(v => v.id !== jour.value?.id).slice(0, jour.value ? 6 : 8))
const tous = computed(() => [...cartes.value, ...(jour.value ? [jour.value] : [])])
const resumes = useReactionsAvis(() => tous.value)
const essais = computed(() => [...new Set((a.value?.recents ?? []).map(v => v.ville || v.lieu).filter((v): v is string => !!v))].slice(0, 3).map(nom => ({ nom, avis: a.value!.recents.find(v => (v.ville || v.lieu) === nom)! })))
/** Celles de votre pays d'abord, puis le choix de la maquette : des époques, des métiers et des continents différents. */
const CHOIX = ['yaa-asantewaa', 'william-kamkwamba', 'daniel-balavoine', 'jean-jacques-muyembe', 'francis-kere', 'rene-vautier', 'albert-londres', 'taytu-betul']
const rang = (f: FicheBaobab) => (f.pays_code === pays.value ? -1 : CHOIX.indexOf(f.slug) + 1 || 99)
const inspirent = computed(() => [...histoire.value].sort((p, q) => rang(p) - rang(q)).slice(0, 8))
const CINQ = ['us', 'sn', 'za', 'ke', 'cm']
const passe = useCookie<boolean>('afc_pays_passe', { maxAge: 31_536_000, sameSite: 'lax', default: () => false })
const autrePays = ref(false)
const dePays = computed(() => (pays.value ? (a.value?.pays.find(p => p.code === pays.value)?.avis ?? 0) : 0))
const carteGrande = ref(false)
const HALTES = [{ s: 'palabre', x: 22, y: 79, p: { s: 2, h: 1, t: 2, f: 0, c: 1, m: 1 } }, { s: 'ecole', x: 72, y: 50, p: { s: 3, h: 4, t: 1, f: 1, c: 2, m: 1 } }, { s: 'pirogue', x: 32, y: 18, p: { s: 1, h: 9, t: 3, f: 4, c: 3, m: 1 } }]
const versPays = (c: string) => navigateTo(`${R}/rechercher?pays=${c}`)
useHead({ title: () => `${x('accueil.titre')} | Afroconnect` })
useApercuSocial(() => ({ titre: 'Afroconnect', description: x('accueil.chapo'), type: 'website' }))
</script>

<template>
  <div>
    <section class="hero terre une-carte">
      <div class="w">
        <div>
          <h1>{{ x('accueil.titre') }}</h1>
          <p class="chapo">{{ x('accueil.chapo') }}</p>
          <AfroconnectChercher />
          <p v-if="essais.length" class="essais">{{ x('accueil.essayez') }} <NuxtLink v-for="e in essais" :key="e.nom" :to="{ path: `${R}/rechercher`, query: { q: e.nom } }"><AfroconnectVisage :avis="e.avis" muet />{{ e.nom }}</NuxtLink></p>
          <p v-if="a" class="compte"><b>{{ a.avis }}</b> {{ x('accueil.avis', {}, a.avis) }}<template v-if="a.retrouvailles"> · <b>{{ a.retrouvailles }}</b> {{ x('accueil.retrouvailles', {}, a.retrouvailles) }}</template></p>
        </div>
        <div v-if="a" class="carte-hero">
          <AfroconnectMonde :pays="a.pays" :visages="a.recents" @choisir="versPays" />
          <button type="button" class="b petit" @click="carteGrande = true"><MarcheAzmIcone nom="maximize" />{{ x('carte.agrandir_court') }}</button>
        </div>
      </div>
    </section>

    <div class="w">
      <div class="portes">
        <article class="ton-or"><div><h2>{{ x('accueil.je_cherche') }}</h2><p>{{ x('accueil.je_cherche_t') }}</p><p class="rang"><NuxtLink :to="`${R}/nouveau`" class="b fonce">{{ x('barre.annoncer') }}</NuxtLink><NuxtLink :to="`${R}/rechercher`" class="b contour">{{ x('accueil.voir_avis') }}</NuxtLink></p></div>
          <span class="dessin" aria-hidden="true"><span class="cliche a"><img src="/afroconnect/inconnu-terre.svg" alt=""></span><span class="cliche z"><AfroconnectPortrait :dessin="{ s: 1, h: 9, t: 2, f: 4, c: 3, m: 1 }" /></span></span></article>
        <article class="ton-vert"><div><h2>{{ x('accueil.ma_route') }}</h2><p>{{ x('accueil.ma_route_t') }}</p><p class="rang"><NuxtLink :to="`${R}/route`" class="b or">{{ x('accueil.remonter') }}</NuxtLink></p></div>
          <span class="dessin" aria-hidden="true"><svg class="piste" viewBox="0 0 300 260" preserveAspectRatio="none"><path d="M20 270C20 180 230 210 220 130S60 110 80 -10" /><path d="M20 270C20 180 230 210 220 130S60 110 80 -10" /></svg>
            <span v-for="h in HALTES" :key="h.s" class="halte" :style="{ left: `${h.x}%`, top: `${h.y}%` }"><AfroconnectScene :nom="h.s" /><AfroconnectPortrait :dessin="h.p" cadre="40 60 220 220" /></span></span></article>
      </div>
      <div class="duo">
        <NuxtLink v-for="c in [{ k: 'rencontre', v: 'rencontres', t: 'nuit' }, { k: 'merci', v: 'merci', t: 'brun' }]" :key="c.k" :to="`${R}/${c.v}`" :class="`ton-${c.t}`">
          <img :src="`/afroconnect/${c.k}.svg`" alt=""><span class="tx"><b>{{ x(`accueil.${c.k}`) }}</b><span>{{ x(`accueil.${c.k}_t`) }}</span><em>{{ x(`accueil.${c.k}_go`) }} <MarcheAzmIcone nom="arrow-right" class="sens" /></em></span>
        </NuxtLink>
      </div>

      <section class="s moments">
        <div class="tt cote"><div><h2>{{ x('accueil.moment') }}</h2><p>{{ x('accueil.moment_t') }}</p></div><NuxtLink class="l" :to="`${R}/activites`">{{ x('accueil.toutes') }}</NuxtLink></div>
        <AfroconnectTuiles petites />
      </section>

      <section v-if="pays || !passe" class="s coeur-pays">
        <span class="arb" aria-hidden="true"><img src="/afroconnect/arbre-pays.svg" alt=""></span>
        <div><h2>{{ pays ? nomPays(pays) : x('accueil.quel_pays') }}</h2><p>{{ x('accueil.quel_pays_t') }}</p>
          <template v-if="pays"><p class="rang s1"><NuxtLink v-if="dePays" class="b p" :to="`${R}/rechercher?pays=${pays}`">{{ x('accueil.voir_pays', { n: dePays, pays: nomPays(pays) }, dePays) }}</NuxtLink><NuxtLink v-else class="b p" :to="`${R}/nouveau`">{{ x('accueil.premier_avis') }}</NuxtLink><button type="button" class="l" @click="pays = ''; autrePays = true">{{ x('accueil.changer_pays') }}</button></p></template>
          <template v-else>
            <div class="cinq-pays"><button v-for="c in CINQ" :key="c" type="button" @click="pays = c"><i><FilSilhouettePays :iso="c" :taille="54" /></i>{{ nomPays(c) }}</button><button type="button" class="plus" :aria-expanded="autrePays" @click="autrePays = !autrePays"><i><MarcheAzmIcone nom="plus" /></i>{{ x('accueil.autre_pays') }}</button></div>
            <AfroconnectChoixPays v-if="autrePays" v-model="pays" :libelle="x('accueil.autre_pays')" />
            <button type="button" class="l s1" @click="passe = true">{{ x('accueil.passer') }}</button>
          </template></div>
      </section>

      <section class="s">
        <div class="tt cote"><div><h2>{{ x('avis.titre') }}</h2><p>{{ x('accueil.parcourez') }}</p></div><NuxtLink class="l" :to="`${R}/rechercher`">{{ x('accueil.tout_voir') }}</NuxtLink></div>
        <AfroconnectFiltres v-model="lien" />
        <div v-if="tous.length" class="avis">
          <AfroconnectCarte v-if="jour" :avis="jour" grande :resume="resumes[jour.id]" />
          <AfroconnectCarte v-for="v in cartes" :key="v.id" :avis="v" :resume="resumes[v.id]" />
        </div>
        <div v-else class="vide"><p>{{ x(error ? 'commun.erreur' : 'avis.aucun') }}</p><button v-if="error" type="button" class="b" @click="refresh()">{{ x('commun.reessayer') }}</button><NuxtLink v-else class="b p" :to="`${R}/nouveau`">{{ x('avis.annoncer_une') }}</NuxtLink></div>
      </section>

      <section v-if="inspirent.length" class="s">
        <div class="tt cote"><div><h2>{{ x('accueil.histoire') }}</h2><p>{{ x('accueil.histoire_t') }}</p></div><NuxtLink class="l" :to="`${R}/baobab?genre=personnalite`">{{ x('accueil.toutes_perso') }}</NuxtLink></div>
        <div class="fiches accueil"><AfroconnectFiche v-for="f in inspirent" :key="f.slug" :fiche="f" /></div>
      </section>

      <NuxtLink :to="`${R}/mon-profil`" class="s et-vous">
        <span><h2>{{ x('accueil.et_vous') }}</h2><span>{{ x('accueil.et_vous_t') }}</span><em>{{ x('accueil.retrouvable') }}<span class="fle"><MarcheAzmIcone nom="arrow-right" class="sens" /></span></em></span>
        <span class="pola"><img src="/afroconnect/inconnu-vert.svg" alt="" loading="lazy"><img src="/afroconnect/inconnu-bleu.svg" alt="" loading="lazy"></span>
      </NuxtLink>
    </div>

    <AfroconnectFenetre v-model="carteGrande" :titre="x('carte.titre')" large><AfroconnectMonde zoom v-if="a" :pays="a.pays" :visages="a.recents" @choisir="versPays" /></AfroconnectFenetre>
  </div>
</template>
