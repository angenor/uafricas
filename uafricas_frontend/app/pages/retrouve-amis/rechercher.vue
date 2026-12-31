<script setup lang="ts">
/** « On les cherche » : tous les avis, les visages dès l'arrivée ; filtres tenus par l'adresse. */
definePageMeta({ layout: 'afroconnect' })
interface Page { avis: AvisCarte[], pagination: { page: number, par_page: number, total: number, pages: number } }
interface Pays { code: string, nom: string, avis: number }
const { x, appel, nomPays, dire, rater, compteRequis, nomLien } = useAfroconnect()
const route = useRoute()
const un = (k: string) => { const v = route.query[k]; return (Array.isArray(v) ? v[0] : v) ?? '' }
const poser = (q: Record<string, string | undefined>) => navigateTo({ query: { ...route.query, page: undefined, ...q } })
const q = computed(() => un('q'))
const lien = computed<LienAvis | ''>({ get: () => (LIENS_AVIS as readonly string[]).includes(un('lien')) ? un('lien') as LienAvis : '', set: v => poser({ lien: v || undefined }) })
const pays = computed({ get: () => (/^[a-z]{2}$/.test(un('pays')) ? un('pays') : ''), set: v => poser({ pays: v || undefined }) })
const page = computed(() => Math.max(1, Number(un('page')) || 1))
const vue = computed(() => (un('vue') === 'carte' ? 'carte' : 'visages'))
const requete = computed(() => new URLSearchParams({ page: String(page.value), par_page: '20', ...(q.value && { recherche: q.value }), ...(lien.value && { lien: lien.value }), ...(pays.value && { pays: pays.value }) }).toString())
const { data, error, status, refresh } = await useAsyncData<Page>('afc-avis', () => appel('GET', `/public/rechercher?${requete.value}`), { watch: [requete] })
const { data: acc } = await useAsyncData<{ pays: Pays[], recents: AvisCarte[], du_jour: AvisCarte | null }>('afc-accueil', () => appel('GET', '/accueil'))
const libre = computed(() => !q.value && !lien.value && !pays.value && page.value === 1)
const jour = computed(() => (libre.value ? acc.value?.du_jour ?? null : null))
const liste = computed(() => (data.value?.avis ?? []).filter(a => a.id !== jour.value?.id))
const total = computed(() => data.value?.pagination.total ?? 0)
const autres = computed(() => (!libre.value && total.value < 4 ? (acc.value?.recents ?? []).filter(a => !data.value?.avis.some(b => b.id === a.id)).slice(0, 4) : []))
const resumes = useReactionsAvis(() => [...liste.value, ...autres.value, ...(jour.value ? [jour.value] : [])])
const prevenir = async () => {
  if (!compteRequis()) return
  try { await appel('POST', '/alertes', { genre: 'avis', mots: q.value, pays: pays.value, lien: lien.value }); dire(x('avis.prevenu')) }
  catch (e) { rater(e) }
}
useHead({ title: () => `${x('avis.titre')} | Afroconnect` })
</script>

<template>
  <div>
    <section class="hero terre bas-hero">
      <div class="w une">
        <div><h1>{{ pays ? x('avis.titre_pays', { pays: nomPays(pays) }) : x('avis.titre') }}</h1>
          <p role="status">{{ libre ? x('avis.attendent', { n: total }, total) : x('avis.trouves', { n: total }, total) }} <button v-if="!libre" type="button" class="l" @click="navigateTo({ query: {} })">{{ x('avis.effacer') }}</button></p></div>
        <div class="rang"><AfroconnectChercher :depart="q" /><AfroconnectChoixPays v-model="pays" :libelle="x('avis.pays')" :vide="x('avis.tous_pays')" class="nu" /></div>
      </div>
    </section>
    <div class="w une-barre">
      <div class="entre"><AfroconnectFiltres v-model="lien" />
        <div class="puces" role="group" :aria-label="x('avis.affichage')"><button v-for="v in ['visages', 'carte']" :key="v" type="button" :aria-pressed="vue === v" @click="poser({ vue: v === 'carte' ? 'carte' : undefined })">{{ x(`avis.${v}`) }}</button></div></div>
      <p v-if="lien" class="av"><AfroconnectIcone :nom="lien" /><span><b>{{ nomLien(lien) }}</b> : {{ x(`liens.${lien}_t`) }}.<template v-if="lien === 'rencontres'"> {{ x('avis.rencontre_note') }}</template></span></p>

      <section v-if="vue === 'carte'" class="s2 deux-tiers">
        <AfroconnectMonde v-if="acc" :pays="acc.pays" :visages="acc.recents" @choisir="c => poser({ pays: c, vue: undefined })" />
        <ul class="lg"><li v-for="p in acc?.pays ?? []" :key="p.code"><button type="button" class="tout" @click="poser({ pays: p.code, vue: undefined })"><b>{{ nomPays(p.code, p.nom) }}</b><em class="fin">{{ x('avis.n', { n: p.avis }, p.avis) }}</em></button></li></ul>
      </section>
      <template v-else>
        <div v-if="error" class="vide"><p>{{ x('commun.erreur') }}</p><button type="button" class="b" @click="refresh()">{{ x('commun.reessayer') }}</button></div>
        <div v-else-if="liste.length || jour" class="avis" :aria-busy="status === 'pending'">
          <AfroconnectCarte v-if="jour" :avis="jour" grande :resume="resumes[jour.id]" />
          <AfroconnectCarte v-for="a in liste" :key="a.id" :avis="a" :resume="resumes[a.id]" />
          <AfroconnectEt />
        </div>
        <div v-else class="vide"><h2>{{ x('avis.personne') }}</h2><p>{{ x('avis.personne_t') }}</p><NuxtLink class="b p" to="/retrouve-amis/nouveau">{{ x('avis.annoncer_cette') }}</NuxtLink></div>
        <nav v-if="(data?.pagination.pages ?? 1) > 1" class="rang s2 centre" :aria-label="x('commun.pages')">
          <NuxtLink v-if="page > 1" class="b" :to="{ query: { ...route.query, page: page - 1 } }">{{ x('commun.precedent') }}</NuxtLink><span>{{ page }} / {{ data!.pagination.pages }}</span><NuxtLink v-if="page < data!.pagination.pages" class="b" :to="{ query: { ...route.query, page: page + 1 } }">{{ x('commun.suivant') }}</NuxtLink>
        </nav>
        <div v-if="!libre && total < 3 && !error" class="bande s2"><MarcheAzmIcone nom="bell" /><div>{{ x('avis.peu') }}</div><button type="button" class="b" @click="prevenir">{{ x('avis.me_prevenir') }}</button></div>
        <section v-if="autres.length" class="s"><h2 class="tt">{{ x('avis.peut_etre') }}</h2><div class="avis"><AfroconnectCarte v-for="a in autres" :key="a.id" :avis="a" :resume="resumes[a.id]" /></div></section>
      </template>
      <NuxtLink v-if="lien === 'rencontres' || lien === 'bienfaiteurs'" class="bande s" :to="lien === 'rencontres' ? '/retrouve-amis/rencontres' : '/retrouve-amis/merci'"><img :src="`/afroconnect/${lien === 'rencontres' ? 'rencontre' : 'merci'}.svg`" alt="" class="petite"><div><b>{{ x(lien === 'rencontres' ? 'accueil.rencontre' : 'accueil.merci') }}</b><br>{{ x(lien === 'rencontres' ? 'accueil.rencontre_t' : 'accueil.merci_t') }}</div><MarcheAzmIcone nom="arrow-right" class="sens" /></NuxtLink>
    </div>
  </div>
</template>
