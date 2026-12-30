<script setup lang="ts">
/** Afroconnect, l'accueil : une recherche, des visages, et trois raisons d'écrire. */
definePageMeta({ layout: 'afroconnect' })
interface Accueil { avis: number, retrouvailles: number, pays: Array<{ code: string, nom: string, avis: number }>, recents: AvisCarte[], du_jour: AvisCarte | null }
const { x, appel, nomPays } = useAfroconnect()
const R = '/retrouve-amis'
const pays = useCookie<string>('afc_pays', { maxAge: 31_536_000, sameSite: 'lax', default: () => '' })
const { data: a, error, refresh } = await useAsyncData<Accueil>('afc-accueil', () => appel('GET', pays.value ? `/accueil?pays=${pays.value}` : '/accueil'), { watch: [pays] })
useRelireConnecte(refresh)
const { data: histoire } = await useAsyncData<FicheBaobab[]>('afc-histoire', () => appel<FicheBaobab[]>('GET', '/baobab').then(l => l.filter(f => f.genre === 'personnalite').slice(0, 60)).catch(() => []), { default: () => [] })
const lien = ref<LienAvis | ''>('')
const filtre = ref<AvisCarte[] | null>(null)
watch(lien, async (l) => { filtre.value = l ? (await appel<{ avis: AvisCarte[] }>('GET', `/public/rechercher?par_page=8&lien=${l}`).catch(() => ({ avis: [] }))).avis : null })
const jour = computed(() => (lien.value ? null : a.value?.du_jour ?? null))
const cartes = computed(() => (filtre.value ?? a.value?.recents ?? []).filter(v => v.id !== jour.value?.id).slice(0, jour.value ? 6 : 8))
const tous = computed(() => [...cartes.value, ...(jour.value ? [jour.value] : [])])
const resumes = useReactionsAvis(() => tous.value)
const essais = computed(() => [...new Set((a.value?.recents ?? []).map(v => v.ville || v.lieu).filter((v): v is string => !!v))].slice(0, 4))
const inspirent = computed(() => [...histoire.value].sort((p, q) => Number(q.pays_code === pays.value) - Number(p.pays_code === pays.value)).slice(0, 8))
const dePays = computed(() => (pays.value ? (a.value?.pays.find(p => p.code === pays.value)?.avis ?? 0) : 0))
const carteGrande = ref(false)
const versPays = (c: string) => navigateTo(`${R}/rechercher?pays=${c}`)
useHead({ title: () => `${x('accueil.titre')} | Afroconnect` })
useApercuSocial(() => ({ titre: 'Afroconnect', description: x('accueil.chapo'), type: 'website' }))
</script>

<template>
  <div>
    <section class="hero terre">
      <div class="w">
        <div>
          <h1>{{ x('accueil.titre') }}</h1>
          <p class="chapo">{{ x('accueil.chapo') }}</p>
          <AfroconnectChercher />
          <p v-if="essais.length" class="essais">{{ x('accueil.essayez') }} <NuxtLink v-for="e in essais" :key="e" :to="{ path: `${R}/rechercher`, query: { q: e } }">{{ e }}</NuxtLink></p>
          <p v-if="a" class="compte"><b>{{ a.avis }}</b> {{ x('accueil.avis', {}, a.avis) }}<template v-if="a.retrouvailles"> · <b>{{ a.retrouvailles }}</b> {{ x('accueil.retrouvailles', {}, a.retrouvailles) }}</template></p>
        </div>
        <div v-if="a" class="carte-hero">
          <AfroconnectMonde :pays="a.pays" :visages="a.recents" @choisir="versPays" />
          <button type="button" class="b petit" @click="carteGrande = true"><MarcheAzmIcone nom="maximize" />{{ x('carte.agrandir') }}</button>
        </div>
      </div>
    </section>

    <div class="w">
      <div class="portes">
        <NuxtLink :to="`${R}/nouveau`" class="ton-or"><AfroconnectIcone nom="avis" :taille="56" /><span><b>{{ x('accueil.je_cherche') }}</b><small>{{ x('accueil.je_cherche_t') }}</small></span><MarcheAzmIcone nom="arrow-right" class="sens" /></NuxtLink>
        <NuxtLink :to="`${R}/route`" class="ton-vert"><AfroconnectIcone nom="route" :taille="56" /><span><b>{{ x('accueil.ma_route') }}</b><small>{{ x('accueil.ma_route_t') }}</small></span><MarcheAzmIcone nom="arrow-right" class="sens" /></NuxtLink>
      </div>
      <div class="duo">
        <NuxtLink v-for="c in [{ k: 'rencontre', v: 'rencontres', t: 'nuit' }, { k: 'merci', v: 'merci', t: 'brun' }]" :key="c.k" :to="`${R}/${c.v}`" :class="`ton-${c.t}`">
          <img :src="`/afroconnect/${c.k}.svg`" alt=""><span class="tx"><b>{{ x(`accueil.${c.k}`) }}</b><span>{{ x(`accueil.${c.k}_t`) }}</span><em>{{ x(`accueil.${c.k}_go`) }}<MarcheAzmIcone nom="arrow-right" class="sens" /></em></span>
        </NuxtLink>
      </div>

      <section class="s">
        <div class="tt cote"><div><h2>{{ x('accueil.moment') }}</h2><p>{{ x('accueil.moment_t') }}</p></div><NuxtLink class="l" :to="`${R}/activites`">{{ x('accueil.toutes') }}</NuxtLink></div>
        <AfroconnectTuiles petites />
      </section>

      <section class="s bande coeur">
        <span class="rond"><MarcheAzmIcone nom="heart" /></span>
        <div><AfroconnectChoixPays v-model="pays" :libelle="x('accueil.quel_pays')" :aide="x('accueil.quel_pays_t')" /></div>
        <NuxtLink v-if="pays" class="b p" :to="`${R}/rechercher?pays=${pays}`">{{ x('accueil.voir_pays', { n: dePays, pays: nomPays(pays) }, dePays) }}</NuxtLink>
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
        <span><h2>{{ x('accueil.et_vous') }}</h2><span>{{ x('accueil.et_vous_t') }}</span><em>{{ x('accueil.retrouvable') }}<MarcheAzmIcone nom="arrow-right" class="sens" /></em></span>
        <span class="pola"><AfroconnectPortrait :dessin="{ s: 3, h: 3, t: 1, f: 1, c: 0, m: 1 }" /><AfroconnectPortrait :dessin="{ s: 1, h: 9, t: 2, f: 4, c: 3, m: 1 }" /></span>
      </NuxtLink>
    </div>

    <AfroconnectFenetre v-model="carteGrande" :titre="x('carte.titre')" large><AfroconnectMonde v-if="a" :pays="a.pays" :visages="a.recents" @choisir="versPays" /></AfroconnectFenetre>
  </div>
</template>
