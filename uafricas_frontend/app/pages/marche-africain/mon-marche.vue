<script setup lang="ts">
/** « Mon marché » : mes échanges, mon carnet de routes, ce que j'ai apporté, ce que je garde. */
import type { CompteMarche } from '~/composables/useMarche'
import { contributionsDe, type Mien } from '~/marche/contributions'
import { NAV_COMPTE } from '~/utils/navigation-compte'

definePageMeta({ layout: 'marche', middleware: 'auth' })
const R = '/marche-africain'
const { t } = useI18n()
const { x, appel, rater, nomFiliere, formaterNombre, formaterDateCourte, chargerCompte } = useMarche()
useHead({ title: () => `${x('barre.moi')} | AfroZmarket` })
const { data: d, refresh, error } = useAsyncData('azm-mon-marche', () => appel<Mien>('GET', '/mon-marche'), { server: false })
const c = ref<CompteMarche | null>(null)
useRelireConnecte(refresh)
onMounted(async () => { useMarche().charger(); c.value = await chargerCompte() })
const contributions = computed(() => (d.value ? contributionsDe(d.value, nomFiliere, formaterNombre) : []))
const validees = computed(() => contributions.value.filter(y => y.e === 'ok').length)
const badge = computed(() => (validees.value < 1 ? ['premier', 1] : validees.value < 10 ? ['conteur', 10] : ['pilier', 50]) as [string, number])
const ouvertes = computed(() => (d.value?.echanges ?? []).filter(e => e.termine_le))
const quatre = computed(() => Math.max(4, Math.ceil((ouvertes.value.length + 1) / 2) * 2) - ouvertes.value.length)
const APPORTER = [['speakerphone', 'annonce', '/publier'], ['tag', 'prix', '/activites/prix'], ['users-plus', 'donnee', '/donnee'], ['building-store', 'organisation', '/inscrire']]
const oublier = async (s: [string, string]) => { try { await appel('DELETE', `/suivis/${s[0]}/${s[1]}`); await refresh() } catch (e) { rater(e) } }
const mois = (iso: string) => `${iso.slice(5, 7)}.${iso.slice(0, 4)}`
</script>

<template>
  <div>
    <MarcheAzmBandeau :titre="x('barre.moi')" :texte="x('moi.texte')" />
    <div class="w s2">
      <section class="c form"><div class="rang" style="justify-content: space-between"><MarcheAzmMembre v-if="c" :membre="c" /><span v-else>{{ x('commun.chargement') }}</span><span class="rang serre"><NuxtLink v-if="c?.verificateur" class="b" :to="`${R}/verificateur`"><MarcheAzmIcone nom="rubber-stamp" />{{ x('moi.verificateur') }}</NuxtLink><NuxtLink class="b" :to="`${R}/compte`">{{ x(c && c.niveau < 1 ? 'moi.confirmer' : c && c.niveau < 2 ? 'moi.passer_vert' : 'moi.voir_compte') }}</NuxtLink></span></div>
        <nav class="puces" :aria-label="x('moi.pages')"><NuxtLink v-for="n in NAV_COMPTE.filter(y => y.dansLeMenu)" :key="n.vers" class="b petit" :to="n.vers">{{ t(n.cle) }}</NuxtLink></nav></section>
      <div v-if="error" class="vide s">{{ x('commun.erreur') }}<br><button type="button" class="b" @click="refresh()">{{ x('commun.reessayer') }}</button></div>
      <template v-else-if="d"><div class="g g73 s"><section><div class="tt"><h2>{{ x('moi.echanges') }}</h2><p>{{ x('moi.echanges_t') }}</p></div>
            <article v-for="e in d.echanges" :key="e.id" class="c" style="margin-bottom: .75rem"><h3 class="rang serre"><MarcheAzmIcone :filiere="e.filiere" />{{ e.produit }}</h3><small>{{ x('moi.avec', { nom: e.autre.nom }) }}</small><MarcheAzmPetiteRoute v-if="e.de && e.vers" :de="e.de" :vers="e.vers" /><MarcheAzmEtapes :etape="e.etape" /><div class="rang" style="justify-content: space-between"><b>{{ e.termine_le ? x('echange.bravo') : x('echange.suite', { etape: x(`echange.e${Math.min(5, e.etape + 1)}`) }) }}</b><NuxtLink class="b" :to="`${R}/echanges/${e.id}`">{{ x(e.termine_le ? 'moi.revoir' : 'moi.continuer') }}</NuxtLink></div></article>
            <div v-if="!d.echanges.length" class="vide">{{ x('moi.aucun_echange') }}<br><NuxtLink class="b p" :to="`${R}/annonces`">{{ x('annonce.voir') }}</NuxtLink></div></section>
          <section class="c pale"><h2>{{ x('moi.carnet') }}</h2><p>{{ x('moi.n_routes', { n: ouvertes.length }, ouvertes.length) }}</p><div class="carnet"><NuxtLink v-for="e in ouvertes" :key="e.id" :to="`${R}/echanges/${e.id}`"><MarcheAzmTampon :haut="x('echange.ouverte')" bas="AfroZmarket" :centre="`${(e.de ?? '').toUpperCase()} → ${(e.vers ?? '').toUpperCase()}`" :sous="mois(e.termine_le!)" :filiere="e.filiere ?? 'autre'" :dit="`${x('echange.ouverte')} : ${e.produit}`" /></NuxtLink><div v-for="i in quatre" :key="i" class="vide"><template v-if="i === 1"><MarcheAzmIcone nom="plus" /><b>{{ x('moi.prochaine') }}</b></template></div></div></section></div>
        <div class="g g73 s"><section class="c"><div class="tt cote"><h2>{{ x('moi.contributions') }}</h2><NuxtLink class="l" to="/mon-compte/contributions">{{ x('moi.toutes') }}</NuxtLink></div>
            <ul v-if="contributions.length" class="lg"><li v-for="(y, i) in contributions.slice(0, 8)" :key="i"><div style="flex: 1; min-width: 0"><NuxtLink v-if="y.vers" :to="y.vers"><b>{{ y.t }}</b></NuxtLink><b v-else>{{ y.t }}</b><small>{{ x(`moi.k_${y.k}`) }} · {{ formaterDateCourte(y.date) }}{{ y.motif ? ` · ${y.motif}` : '' }}</small></div><span class="jeton" :class="y.e === 'ok' ? 'n2' : y.e === 'non' ? 'n0' : 'n1'"><MarcheAzmIcone :nom="y.e === 'ok' ? 'check' : y.e === 'non' ? 'x' : 'clock'" />{{ x(`moi.${y.e}`) }}</span></li></ul>
            <div class="g g4 s2"><NuxtLink v-for="[i, k, v] in APPORTER" :key="k" class="outil centre" :to="R + v"><MarcheAzmIcone :nom="i!" /><b>{{ x(`moi.u_${k}`) }}</b></NuxtLink></div><p class="nt s2">{{ x('moi.aussi') }}</p></section>
          <section class="c pale"><MarcheAzmIcone class="gd" nom="rubber-stamp" /><small>{{ x('moi.badge') }}</small><h3>{{ x(`moi.b_${badge[0]}`) }}</h3><p>{{ x('moi.b_regle', { n: badge[1] }, badge[1]) }}</p><div class="jauge" role="img" :aria-label="x('moi.sur', { n: validees, total: badge[1] })"><i :style="{ width: `${Math.min(100, validees / badge[1] * 100)}%` }" /></div><p class="nt">{{ x('moi.sur', { n: validees, total: badge[1] }) }}</p></section></div>
        <div class="g g3 s"><section class="c"><h3 class="rang serre"><MarcheAzmIcone nom="speakerphone" />{{ x('moi.annonces') }}</h3><p>{{ d.annonces.length ? x('annonces.n', { n: d.annonces.length }, d.annonces.length) : x('moi.rien_publie') }}</p><NuxtLink class="b s2" :to="d.annonces.length ? `${R}/mes-annonces` : `${R}/publier`">{{ x(d.annonces.length ? 'publier.gerer' : 'barre.publier') }}</NuxtLink></section>
          <section class="c"><h3 class="rang serre"><MarcheAzmIcone nom="bell" />{{ x('moi.suivies') }}</h3><ul v-if="d.suivis.length" class="lg"><li v-for="s in d.suivis" :key="s.join('-')"><NuxtLink style="flex: 1" :to="`${R}/route/${s[0]}-${s[1]}`"><MarcheAzmPetiteRoute :de="s[0]" :vers="s[1]" /></NuxtLink><button type="button" class="l" :aria-label="x('commun.retirer')" @click="oublier(s)"><MarcheAzmIcone nom="x" /></button></li></ul><template v-else><p>{{ x('moi.rien_suivi') }}</p><NuxtLink class="b s2" :to="R">{{ x('moi.chercher_route') }}</NuxtLink></template></section>
          <section class="c"><h3 class="rang serre"><MarcheAzmIcone nom="heart" />{{ x('moi.gardees') }}</h3><p>{{ d.favoris ? x('annonces.n', { n: d.favoris }, d.favoris) : x('moi.rien_garde') }}</p><NuxtLink class="b s2" :to="d.favoris ? `${R}/favoris` : `${R}/annonces`">{{ x('annonce.voir') }}</NuxtLink></section></div>
        <section v-if="d.camions.length" class="c s"><h3 class="rang serre"><MarcheAzmIcone nom="truck" />{{ x('moi.camions') }}</h3><ul class="lg"><li v-for="y in d.camions" :key="y.id"><div style="flex: 1"><MarcheAzmPetiteRoute :de="y.de" :vers="y.vers" /></div><b>{{ x('jeux.tonnes', { n: formaterNombre(Number(y.tonnes)) }, Number(y.tonnes)) }}</b><NuxtLink class="l" :to="`${R}/activites/camions`">{{ x('moi.revoir') }}</NuxtLink></li></ul></section>
        <p class="rang s2"><NuxtLink class="l" :to="`${R}/zlecaf/mes-fiches`">{{ x('moi.fiches') }}</NuxtLink><NuxtLink class="l" :to="`${R}/referent`">{{ x('moi.referent') }}</NuxtLink></p></template>
    </div>
  </div>
</template>
