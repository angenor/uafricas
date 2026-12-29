<script setup lang="ts">
/**
 * Un pays : ce qu'il apporte, y acheter, y vendre, sa fiche ZLECAf, ses annonces.
 * `?onglet=ventes|achats|regles|contacts|annonces`, comme avant (`filieres`,
 * `importations` gardés pour les anciens liens).
 */
import HORS from '~/marche/donnees/hors-afrique.json'
import { FICHE, estPays, km } from '~/marche/calculs'
import { pistesDe } from '~/marche/pistes'
import { statut } from '~/marche/ratifications'
import type { AnnonceMarche } from '~/composables/useMarche'

const route = useRoute()
const c = String(route.params.iso).toLowerCase()
definePageMeta({ layout: 'marche', key: r => String(r.params.iso) })
if (!estPays(c)) throw createError({ statusCode: 404, statusMessage: 'Pays inconnu', fatal: true })
if (String(route.params.iso) !== c) await navigateTo({ path: `/marche-africain/zlecaf/${c}`, query: route.query }, { redirectCode: 301 })

const { x, appel, bi, nom, le, Le, au, nb, nomFiliere, montant, kilometres, dire, formaterNombre } = useMarche()
const { obtenirPays, listerActeurs } = useZlecaf()
const mien = useMonPays()
const R = '/marche-africain'
const p = FICHE[c]!
useHead({ title: () => `${nom(c)} | AfroZmarket` })
useApercuSocial(() => ({ titre: x('pays.titre_page', { pays: nom(c) }), description: x('pays.description', { pays: le(c) }, nb(c)) }))

const ANCIENS: Record<string, string> = { filieres: 'ventes', importations: 'achats', contacts: 'regles' }
const ONGLETS = [['tout', 'star'], ['ventes', 'package'], ['achats', 'trending-up'], ['regles', 'flag-2'], ['annonces', 'speakerphone']] as const
const onglet = computed(() => { const o = String(route.query.onglet ?? ''); const v = ANCIENS[o] ?? o; return ONGLETS.some(z => z[0] === v) ? v : 'tout' })
const { data: fiche } = useAsyncData(`azm-pays-${c}`, () => obtenirPays(c), { server: false })
const { data: annuaire } = useAsyncData(`azm-pays-acteurs-${c}`, () => listerActeurs({ pays: c, par_page: 60 } as never), { server: false })
const acteurs = computed(() => annuaire.value?.acteurs ?? [])
const { data: annonces } = useAsyncData(`azm-pays-annonces-${c}`, () => appel<{ total: number, annonces: AnnonceMarche[] }>('GET', `/annonces?pays=${c}&par_page=24`), { server: false })
const projets = computed(() => (annonces.value?.annonces ?? []).filter(a => a.genre === 'investit').slice(0, 4))

const avec = ref('')
const voirRoute = () => (avec.value && avec.value !== c ? navigateTo(`${R}/route/${avec.value}-${c}`) : dire(x('pays.choisir_partenaire'), true))
const m = computed(() => (mien.value && mien.value !== c ? mien.value : ''))
const versVente = (f: string) => (m.value ? `${R}/route/${c}-${m.value}?produit=${f}&sens=acheter` : `${R}/filieres/${f}`)
const versAchat = (f: string) => (m.value ? `${R}/route/${m.value}-${c}?produit=${f}` : `${R}/filieres/${f}`)
const publier = (g: string, produit?: string) => ({ path: `${R}/publier`, query: { genre: g, de: g === 'cherche' ? undefined : c, vers: g === 'cherche' ? c : undefined, produit } })
const hors = (HORS.pays as unknown as Record<string, [number | null, Array<[string, number]>]>)[c]
const pct = (n: number) => `${formaterNombre(n, { maximumFractionDigits: 1 })} %`
const toutes = ref(false)
const tousAchats = ref(false)
const metiers = computed(() => [
  ['transporteur', 'truck', x(p.e ? 'pays.met_enclave' : 'pays.met_port', { port: bi(p.port) })], ['transitaire', 'file-text', x('pays.met_transit')],
  ['entrepot', 'snowflake', x('pays.met_froid')], ['juriste_interprete', 'language', x('pays.met_langue', { langue: x(`langues.${p.l}`) })],
])
</script>

<template>
  <div>
    <header class="tetep">
      <div class="gauche">
        <h1 class="noms"><span><MarcheAzmDrapeau :pays="c" grand />{{ nom(c) }}</span></h1>
        <dl class="def petit"><div v-for="[i, t, v] in [['map-pin', 'capitale', bi(p.cap)], ['coins', 'monnaie', p.dev[0]![2]], ['language', 'langue', x(`langues.${p.l}`)], ['phone', 'indicatif', p.ind]]" :key="t"><MarcheAzmIcone :nom="i!" /><dt>{{ x(`pays.${t}`) }}</dt><dd>{{ v }}</dd></div></dl>
        <MarcheAzmPret v-slot="{ at, rat }">
          <dl class="trois"><div><dt>{{ x('pays.il_vend', {}, nb(c)) }}</dt><dd>{{ at.venteAfrique(c) ? montant(at.venteAfrique(c)) : x('commun.pas_releve') }}</dd></div><div><dt>{{ x('pays.il_achete', {}, nb(c)) }}</dt><dd>{{ at.achats[c] ? montant(at.achatAfrique(c)) : x('commun.pas_releve') }}</dd></div><div><dt>{{ x('commun.zlecaf') }}</dt><dd :class="{ vert: statut(rat, c) === 'oui' }">{{ x(`statut.${statut(rat, c)}`) }}</dd></div></dl>
          <div class="rang serre" style="margin-top: .75rem"><div style="flex: 1"><MarcheAzmChoixPays v-model="avec" :libelle="x('pays.commercer')" /></div><button type="button" class="b p" style="min-height: 58px" @click="voirRoute"><MarcheAzmIcone nom="route" />{{ x('commun.voir_route') }}</button></div>
          <template v-if="at.partenaires(c).premiers.length"><p style="margin: .9rem 0 .4rem; font-size: .95rem">{{ x('pays.partenaires') }}</p><div class="part3"><NuxtLink v-for="z in at.partenaires(c).premiers" :key="z.c" :to="`${R}/route/${z.client ? `${c}-${z.c}` : `${z.c}-${c}`}`"><MarcheAzmDrapeau :pays="z.c" /><b>{{ nom(z.c) }}</b><em>{{ Math.round(z.pct) }} %</em></NuxtLink></div></template>
        </MarcheAzmPret>
      </div>
      <div class="droite"><MarcheAzmCarte :nom="x('pays.carte', { pays: nom(c) })" :sur="c" :teintes="{ [c]: 't-choisi' }" @choisir="navigateTo(`${R}/zlecaf/${$event}`)" />
        <NuxtLink class="etiq haut" to="#investir"><small>{{ x('pays.investir_ici') }}</small> <b class="l">{{ x('pays.pistes') }}</b></NuxtLink>
        <div v-if="hors" class="etiq pied"><small>{{ x('pays.dou_viennent', {}, nb(c)) }}</small><p><b class="vert gros" style="font-size: 1.2rem">{{ hors[0] === null ? x('commun.pas_releve') : pct(hors[0]) }}</b> {{ x('pays.dafrique') }}</p><small>{{ hors[1].map(z => `${nom(z[0])} ${pct(z[1])}`).join(' · ') }} ({{ HORS.annee }})</small></div></div>
    </header>

    <div class="w s2">
      <nav class="onglets" :aria-label="nom(c)"><NuxtLink v-for="[o, i] in ONGLETS" :key="o" :to="{ query: { onglet: o === 'tout' ? undefined : o } }" replace :aria-current="onglet === o ? 'page' : undefined"><MarcheAzmIcone :nom="i" /><b>{{ x(`pays.onglet_${o}`) }}</b><small>{{ x(`pays.onglet_${o}_t`) }}</small></NuxtLink></nav>
      <p v-if="fiche?.lancement === 'ouvert'" class="nt s2 rang"><MarcheAzmIcone nom="user-check" /><span>{{ x('pays.referents') }} <template v-for="(r, i) in fiche.referents" :key="r.utilisateur_id">{{ i ? ', ' : '' }}<NuxtLink class="l" :to="`/profil/${r.utilisateur_id}`">{{ r.nom }}</NuxtLink></template><template v-if="!fiche.referents.length">{{ x('pays.equipe') }}</template></span></p>
      <MarcheAzmPret v-slot="{ at, rat }">
        <template v-if="onglet === 'tout'">
          <section class="s2"><div class="tt cote"><div><h2>{{ m ? x('pays.entre', { a: le(m), b: le(c) }) : x('pays.tout_apporter', { pays: le(c) }, nb(c)) }}</h2><p>{{ x(m ? 'pays.tout_de_suite' : 'pays.choisissez') }}</p></div><div style="min-width: 240px"><MarcheAzmMonPays /></div></div>
            <div v-if="m" class="g g4"><NuxtLink v-for="[i, t, v, u] in [
              ['trending-up', x('accueil.vendez', {}, nb(c)), at.chance(m, c).vendre ? nomFiliere(at.chance(m, c).vendre) : x('accueil.decouvrir'), at.chance(m, c).vendre ? versAchat(at.chance(m, c).vendre!) : `${R}/donnee?de=${m}&vers=${c}`],
              ['package', x('accueil.achetez', {}, nb(c)), at.chance(m, c).acheter ? nomFiliere(at.chance(m, c).acheter) : x('accueil.decouvrir'), at.chance(m, c).acheter ? versVente(at.chance(m, c).acheter!) : `${R}/donnee?de=${c}&vers=${m}`],
              ['door-enter', x('accueil.allez'), x(`visa.${at.chance(m, c).entree.cas}`), `${R}/zlecaf/${c}?onglet=regles`],
              ['route', x('pays.la_route'), kilometres(km(m, c)), `${R}/route/${m}-${c}`]]" :key="i" class="outil" :to="u"><MarcheAzmIcone :nom="i!" /><small>{{ t }}</small><b>{{ v }}</b></NuxtLink></div></section>
          <section class="s"><div class="tt cote"><h2>{{ x('pays.a_acheter') }}</h2><NuxtLink class="l" :to="{ query: { onglet: 'ventes' } }">{{ x('commun.tout_voir') }}</NuxtLink></div><div class="g g6"><MarcheAzmTuile v-for="f in (at.ventes[c] ?? []).slice(0, 5)" :key="f" :filiere="f" :vers="versVente(f)" /><MarcheAzmTuile icone="plus" plus :titre="x('filieres.autre')" :sous="x('filieres.autre_t')" :vers="`${R}/publier?genre=cherche&de=${c}`" /></div></section>
          <section class="s"><div class="tt cote"><h2>{{ x('pays.a_vendre', {}, nb(c)) }}</h2><NuxtLink class="l" :to="{ query: { onglet: 'achats' } }">{{ x('commun.tout_voir') }}</NuxtLink></div><div v-if="at.achats[c]" class="g g6"><MarcheAzmTuile v-for="z in at.achats[c]!.filter(y => y[0] !== 'petrole').slice(0, 5)" :key="z[0]" :filiere="z[0]" :sous="x('commun.montant_an', { montant: montant(z[1]) })" :vers="versAchat(z[0])" /><MarcheAzmTuile icone="plus" plus :titre="x('filieres.autre')" :sous="x('filieres.autre_t')" :vers="`${R}/publier?genre=vend&vers=${c}`" /></div><NuxtLink v-else class="bande" :to="`${R}/donnee?vers=${c}`"><span class="rond"><MarcheAzmIcone nom="users-plus" /></span><div><h3>{{ x('route.premier') }}</h3><p>{{ x('route.premier_t') }}</p></div><span class="b">{{ x('donnee.partager') }}</span></NuxtLink></section>
          <section v-if="m && at.places(m, c).some(z => z.f !== 'petrole')" class="s"><div class="tt"><h2>{{ x('pays.vos_places') }}</h2><p>{{ x('pays.vos_places_t', { a: Le(m), b: le(c) }) }}</p></div><div class="g g3"><MarcheAzmPlace v-for="z in at.places(m, c).filter(y => y.f !== 'petrole').slice(0, 3)" :key="z.f" :place="z" /></div></section>
          <section v-if="at.dependances(c).length" class="c s"><h2>{{ x('pays.depend', {}, nb(c)) }}</h2><p class="nt">{{ x('pays.depend_t') }}</p><div class="g g2" style="column-gap: 2rem; row-gap: 0"><NuxtLink v-for="z in at.dependances(c)" :key="z[0]" class="ligne trois3" :to="`${R}/filieres/${z[0]}`"><MarcheAzmIcone :filiere="z[0]" /><span><b>{{ nomFiliere(z[0]) }}</b><small style="display: block">{{ x('pays.viennent', { p: z[2][0]![1], pays: nom(z[2][0]![0]) }) }}</small></span><em>{{ montant(z[1]) }}</em></NuxtLink></div></section>
          <section id="investir" class="s"><div class="tt cote"><div><h2>{{ x('pays.investir', { au: au(c), pays: nom(c) }) }}</h2><p>{{ x('pays.investir_t') }}</p></div><NuxtLink class="l" :to="`${R}/investir?pays=${c}`">{{ x('pays.comparer') }}</NuxtLink></div><div class="g g3"><MarcheAzmPiste v-for="z in pistesDe(at, c).slice(0, toutes ? 10 : 3)" :key="z.cle" :piste="z" :pays="c" /></div><button v-if="!toutes" type="button" class="b s2" @click="toutes = true">{{ x('pays.voir_pistes', { n: pistesDe(at, c).length }) }}</button><p class="nt s2">{{ x('investir.sans_promesse') }}</p><MarcheAzmSource /></section>
          <section class="s"><div class="tt"><h2>{{ x('pays.metiers') }}</h2><p>{{ x('pays.metiers_t') }}</p></div><div class="g g4"><NuxtLink v-for="[t, i, d] in metiers" :key="t" class="outil" :to="`${R}/inscrire?metier=${t}&pays=${c}`"><MarcheAzmIcone :nom="i!" /><b>{{ x(`metiers.${t}`) }}</b><span>{{ d }}</span><span class="b">{{ x('pays.mon_metier') }}</span></NuxtLink></div></section>
          <div class="g g73 s"><section class="c"><h2>{{ x('pays.projets') }}</h2><ul v-if="projets.length" class="lg"><li v-for="a in projets" :key="a.id"><MarcheAzmIcone nom="bulb" /><NuxtLink class="tout" :to="`${R}/${a.id}`"><span><b>{{ a.titre }}</b><small>{{ a.auteur.nom }}</small></span></NuxtLink></li></ul><p v-else class="nt">{{ x('pays.aucun_projet') }}</p><div class="rang s2"><NuxtLink class="b" :to="publier('investit')">{{ x('pays.presenter') }}</NuxtLink><NuxtLink class="l" :to="`${R}/investir?pays=${c}`">{{ x('pays.comparer') }}</NuxtLink></div></section>
            <section class="c"><h2>{{ x('pays.plus_loin') }}</h2><ul class="lg"><li v-for="[i, n, t, u] in [['map-pin', 'Afripulse', 'afripulse_t', `/afripulse/pays/${c}`], ['books', 'Librafrica', 'librafrica_t', `/bibliotheque/numerique?territoire=${c}`], ['bulb', 'Ideaforces', 'ideaforces_t', '/universite/gouvernance/ideaforces']]" :key="n"><MarcheAzmIcone :nom="i!" /><NuxtLink class="tout" :to="u"><span><b>{{ n }}</b><small>{{ x(`pays.${t}`) }}</small></span></NuxtLink></li></ul></section></div>
        </template>

        <section v-else-if="onglet === 'ventes'" class="s2"><div class="tt"><h2>{{ x('pays.specialites', { pays: le(c) }) }}</h2><p>{{ x('pays.specialites_t') }}</p></div><div class="g g4"><MarcheAzmTuile v-for="(f, i) in at.ventes[c] ?? []" :key="f" :filiere="f" :sous="x('filieres.rang', { n: i + 1 }, i + 1)" :vers="versVente(f)" /><MarcheAzmTuile icone="plus" plus :titre="x('filieres.autre')" :sous="x('filieres.autre_t')" :vers="`${R}/publier?genre=cherche&de=${c}`" /></div><MarcheAzmSource /></section>

        <template v-else-if="onglet === 'achats'">
          <section class="c s2"><h2>{{ x('pays.achete_continent', {}, nb(c)) }}</h2><template v-if="at.achats[c]"><p class="nt">{{ x('pays.achete_t', { total: montant(at.achatAfrique(c)) }) }}</p>
            <NuxtLink v-for="z in at.achats[c]!.slice(0, tousAchats ? 99 : 12)" :key="z[0]" class="ligne cinq" :to="versAchat(z[0])"><MarcheAzmIcone :filiere="z[0]" /><b>{{ nomFiliere(z[0]) }}</b><u><i class="brun" :style="{ width: `${Math.max(2, z[1] / at.achats[c]![0]![1] * 100)}%` }" /></u><em>{{ montant(z[1]) }}</em><span class="parts"><span v-for="[q, n] in z[2].slice(0, 3)" :key="q" class="jeton" :title="nom(q)"><MarcheAzmDrapeau :pays="q" /><span class="sr-only">{{ nom(q) }}</span>{{ n }} %</span></span></NuxtLink>
            <button v-if="at.achats[c]!.length > 12 && !tousAchats" type="button" class="l" style="margin-top: .75rem" @click="tousAchats = true">{{ x('pays.voir_filieres', { n: at.achats[c]!.length }) }}</button></template>
            <p v-else class="nt">{{ x('pays.achats_absents') }}</p>
            <NuxtLink class="bande s2" :to="`${R}/publier?genre=vend&vers=${c}`"><MarcheAzmIcone nom="plus" /><div><h3>{{ x('commun.autre_produit') }}</h3><p class="nt">{{ x('pays.autre_t') }}</p></div></NuxtLink><MarcheAzmSource /></section>
          <section v-if="at.monde[c]?.length" class="c s2"><h2>{{ x('pays.monde') }}</h2><p class="nt">{{ x('pays.monde_t') }}</p><NuxtLink v-for="z in at.monde[c]!.slice(0, 12)" :key="z[1]" class="ligne cinq" :to="versAchat(z[1])"><MarcheAzmIcone :filiere="z[1]" /><b>{{ nomFiliere(z[1]) }}</b><u><i class="brun" :style="{ width: `${Math.max(2, z[2] / at.monde[c]![0]![2] * 100)}%` }" /></u><em>{{ montant(z[2]) }}</em><span class="nt" style="text-align: end">{{ z[3] === null ? x('commun.pas_releve') : x('pays.part_afrique', { p: formaterNombre(z[3], { maximumFractionDigits: 1 }) }) }}</span></NuxtLink><MarcheAzmSource>{{ x('pays.monde_source', { periode: at.periode }) }} <a class="l" href="https://oec.world" target="_blank" rel="noopener">oec.world</a></MarcheAzmSource></section>
          <div class="s2"><MarcheAzmPlusPres :key="c" :depart="c" seul /></div>
        </template>

        <div v-else-if="onglet === 'regles'" class="s2"><MarcheAzmFicheZlecaf :pays="c" :at="at" :rat="rat" :acteurs="acteurs" /></div>

        <section v-else class="s2"><div class="tt cote"><h2>{{ x('pays.onglet_annonces') }}</h2><NuxtLink v-if="(annonces?.total ?? 0) > 24" class="l" :to="`${R}/annonces?pays=${c}`">{{ x('commun.tout_voir') }}</NuxtLink></div><div v-if="annonces?.annonces.length" class="g g4"><MarcheAzmAnnonce v-for="a in annonces.annonces" :key="a.id" :annonce="a" /></div><div v-else class="vide">{{ x('accueil.aucune_annonce') }}<br><NuxtLink class="b p" :to="publier('vend')">{{ x('accueil.premier') }}</NuxtLink></div></section>
      </MarcheAzmPret>

      <section class="c pale s g connaissez"><div><h2>{{ x('pays.connaissez', { pays: le(c) }) }}</h2><p>{{ x('pays.connaissez_t') }}</p></div><div class="g g2"><NuxtLink v-for="[i, k, u] in [['building-store', 'activite', `${R}/inscrire?pays=${c}`], ['speakerphone', 'vendre', `${R}/publier?genre=vend&de=${c}`], ['pencil', 'manque', `${R}/donnee?de=${c}`], ['calendar', 'atelier', '/evenements'], ['map-pin', 'savoir', `/afripulse/pays/${c}`], ['message', 'idee', `${R}/guide#questions`]]" :key="k" class="voisin" :to="u"><MarcheAzmIcone :nom="i!" /><span><b>{{ x(`pays.co_${k}`) }}</b><small>{{ x(`pays.co_${k}_t`) }}</small></span><MarcheAzmIcone class="fl" nom="arrow-right" /></NuxtLink></div></section>
    </div>
  </div>
</template>
