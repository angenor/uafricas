<script setup lang="ts">
/**
 * L'accueil d'AfroZmarket : une phrase pour dire son besoin, puis ce que les
 * vrais chiffres permettent (pays du jour, produits phares, places à prendre).
 */
import type { AnnonceMarche } from '~/composables/useMarche'
import type { Besoin } from '~/marche/comprendre'
import { km, type Iso } from '~/marche/calculs'
import { FAMILLES_ACTEUR, ICONE_ACTEUR } from '~/marche/metiers'

definePageMeta({ layout: 'marche' })
const { x, appel, atlas, nom, le, nomFiliere, montant, reponse, charger, nb, du, kilometres } = useMarche()
const { formaterDate } = useFormatLocale()
useHead({ title: () => `${x('accueil.titre_page')} | AfricanS`, meta: [{ name: 'description', content: () => x('accueil.description') }] })
useApercuSocial(() => ({ titre: x('accueil.titre_page'), description: x('accueil.description') }))
const R = '/marche-africain'
const route = useRoute()
const mien = useMonPays()

/* Ancienne entrée : `/marche-africain?filiere=cacao` montrait la carte d'une filière. */
if (typeof route.query.filiere === 'string' && /^[a-z-]+$/.test(route.query.filiere)) await navigateTo(`${R}/filieres/${route.query.filiere}`, { redirectCode: 301 })

const b = ref<Besoin | null>(null)
const teintes = computed(() => ({ ...(b.value?.a ? { [b.value.a]: 't-de' } : {}), ...(b.value?.b ? { [b.value.b]: 't-vers' } : {}) }))
const trajet = computed<Array<[Iso, Iso]>>(() => (b.value?.a && b.value.b ? [[b.value.a, b.value.b]] : []))
const dit = computed(() => (b.value?.a && b.value.b && b.value.f ? reponse(b.value.a, b.value.b, b.value.f) : null))
const portes = [['vendre', 'building-store', `${R}/guichet?sens=vendre`], ['acheter', 'package', `${R}/guichet?sens=acheter`], ['transporter', 'truck', `${R}/annuaire?famille=transit`]] as const

/* ---- un pays par jour ---- */
const chezMoi = computed(() => mien.value || 'ci')
const decalage = ref(0)
const choisi = ref('')
const jour = computed(() => choisi.value || atlas.value?.paysDuJour(chezMoi.value, decalage.value) || '')
const chance = computed(() => (atlas.value && jour.value ? atlas.value.chance(chezMoi.value, jour.value) : null))
const choisirJour = (c: string) => { if (c !== chezMoi.value) choisi.value = c }

/* ---- produits phares ---- */
const vu = ref('')
const mode = ref<'acheter' | 'vendre'>('acheter')
const VITRINE = ['cacao', 'cafe', 'anacarde', 'coton', 'peche', 'betail', 'the', 'or']
const duPays = computed(() => {
  if (!atlas.value || !vu.value) return []
  return mode.value === 'acheter' ? (atlas.value.ventes[vu.value] ?? []).slice(0, 8).map(f => ({ f, v: undefined as number | undefined })) : (atlas.value.achats[vu.value] ?? []).slice(0, 8).map(l => ({ f: l[0], v: l[1] }))
})
const lienProduit = (f: string) => !vu.value ? `${R}/filieres/${f}` : vu.value === mien.value || !mien.value ? `${R}/filieres/${f}` : mode.value === 'acheter' ? `${R}/route/${vu.value}-${mien.value}?produit=${f}&sens=acheter` : `${R}/route/${mien.value}-${vu.value}?produit=${f}`

const places = computed(() => atlas.value?.placesAccueil() ?? [])
const toutes = ref(false)

/* ---- annonces, desk, annuaire ---- */
const genre = ref('')
const { data: annonces } = useAsyncData('azm-accueil-annonces', () => appel<{ annonces: AnnonceMarche[] }>('GET', `/annonces?par_page=4${genre.value ? `&genre=${genre.value}` : ''}`).catch(() => ({ annonces: [] })), { server: false, watch: [genre] })
const { data: comptes } = useAsyncData('azm-accueil-metiers', () => appel<{ types: Record<string, number>, total: number, pays: number }>('GET', '/annuaire/comptes').catch(() => null), { server: false })

const RESEAU = [['briefcase', 'expert', '/afrodiapertise'], ['books', 'etudes', '/bibliotheque/numerique'], ['map-pin', 'pays', '/afripulse'], ['language', 'langues', '/afrolang'], ['calendar', 'ateliers', '/evenements'], ['coin', 'projets', '/africantives'], ['bulb', 'idees', '/universite/gouvernance/ideaforces'], ['thumb-up', 'pratiques', '/universite/gouvernance/goodways']] as const
onMounted(charger)
</script>

<template>
  <div>
    <header class="tete hero deux">
      <div class="w">
        <div>
          <h1>AfroZmarket</h1>
          <p style="font-family: var(--font-af-titre); margin-bottom: 1rem">{{ x('accueil.devise') }}</p>
          <div class="blanc">
            <MarcheAzmPhrase @compris="b = $event" />
            <p class="ou">{{ x('accueil.ou') }}</p>
            <div class="portes"><NuxtLink v-for="[k, i, v] in portes" :key="k" class="porte" :class="{ claire: k === 'transporter' }" :to="v"><MarcheAzmIcone :nom="i" /><b>{{ x(`accueil.${k}`) }}</b><small>{{ x(`accueil.${k}_t`) }}</small></NuxtLink></div>
            <div class="rang" style="margin-top: 1rem; border-top: 1px solid var(--azm-bord); padding-top: .75rem"><small class="rang serre"><MarcheAzmIcone nom="check" />{{ x('accueil.gratuit') }}</small><NuxtLink class="l fin" :to="`${R}/payer`"><MarcheAzmIcone nom="lock" />{{ x('accueil.payer') }}</NuxtLink></div>
          </div>
        </div>
        <div class="fond-ocre hero-carte">
          <MarcheAzmCarte :nom="x('accueil.carte')" :teintes="teintes" :routes="trajet" @choisir="navigateTo(`${R}/zlecaf/${$event}`)" />
          <div class="bulle-carte" :class="{ geste: !dit }" role="status">
            <template v-if="dit"><b class="gros" style="font-size: 1.2rem">{{ dit.titre }}</b><br><small v-if="dit.achat">{{ x('commun.montant_an', { montant: montant(dit.deja || dit.achat[1]) }) }}</small><br v-if="dit.achat"><NuxtLink class="l" :to="`${R}/route/${b!.a}-${b!.b}?produit=${b!.f}`">{{ x('commun.voir_route') }}</NuxtLink></template>
            <span v-else class="rang serre"><MarcheAzmIcone nom="hand-finger" /><b>{{ x('accueil.touchez') }}</b></span>
          </div>
        </div>
      </div>
    </header>

    <MarcheAzmPret v-slot="{ at }">
      <section v-if="jour" class="w s"><div class="c pale">
        <div class="tt cote"><div><h2>{{ x('accueil.jour') }}</h2><p>{{ x('accueil.jour_t', { date: formaterDate(new Date(), { weekday: 'long', day: 'numeric', month: 'long' }) }) }}</p></div><div style="min-width: 240px"><MarcheAzmMonPays /></div></div>
        <div class="jourp">
          <div class="cj"><MarcheAzmCarte :nom="x('accueil.jour_carte')" :teintes="{ [chezMoi]: 't-de', [jour]: 't-vers' }" :routes="[[chezMoi, jour]]" @choisir="choisirJour" @ouvrir="navigateTo(`${R}/zlecaf/${$event}`)" /><div class="nomp"><MarcheAzmDrapeau :pays="jour" grand /><div><h3>{{ nom(jour) }}</h3><small>{{ mien ? x('accueil.a_km', { km: kilometres(km(chezMoi, jour)) }) : x('accueil.a_km_de', { km: kilometres(km(chezMoi, jour)), du: du(chezMoi) }) }}</small></div></div></div>
          <MarcheAzmTuile :filiere="chance?.vendre" :sur="x('accueil.vendez', {}, nb(jour))" :titre="chance?.vendre ? undefined : x('accueil.decouvrir')" :vers="chance?.vendre ? `${R}/route/${chezMoi}-${jour}?produit=${chance.vendre}` : `${R}/zlecaf/${jour}?onglet=achats`" />
          <MarcheAzmTuile :filiere="chance?.acheter" :sur="x('accueil.achetez', {}, nb(jour))" :titre="chance?.acheter ? undefined : x('accueil.decouvrir')" :vers="chance?.acheter ? `${R}/route/${jour}-${chezMoi}?produit=${chance.acheter}&sens=acheter` : `${R}/zlecaf/${jour}`" />
          <MarcheAzmTuile icone="door-enter" :sur="x('accueil.allez')" :titre="x(`visa.${chance?.entree.cas}`)" :vers="`${R}/zlecaf/${jour}?onglet=regles`" />
        </div>
        <div class="rang s2"><NuxtLink class="b p" :to="`${R}/zlecaf/${jour}`">{{ x('accueil.decouvrir_pays', { pays: le(jour) }) }}</NuxtLink><button type="button" class="b" @click="choisi = ''; decalage++"><MarcheAzmIcone nom="refresh" />{{ x('accueil.autre_pays') }}</button><NuxtLink class="l fin" :to="`${R}/chances`">{{ x('accueil.tous_pays') }}</NuxtLink></div>
      </div></section>

      <section class="w s"><div class="c g g73">
        <div><MarcheAzmCarte :nom="x('accueil.phares_carte')" :teintes="vu ? { [vu]: 't-choisi' } : {}" @choisir="vu = $event" @ouvrir="navigateTo(`${R}/zlecaf/${$event}`)" /><p class="av"><MarcheAzmIcone nom="hand-finger" /><span>{{ x('accueil.phares_geste') }}</span></p></div>
        <div>
          <div class="tt"><h2>{{ vu ? nom(vu) : x('accueil.phares') }}</h2><p v-if="!vu">{{ x('accueil.phares_t') }}</p></div>
          <MarcheAzmChoixPays v-model="vu" :libelle="x('accueil.liste')" :vide="x('commun.choisir_pays')" />
          <template v-if="vu"><div class="duo s2" role="group"><button type="button" :aria-pressed="mode === 'acheter'" @click="mode = 'acheter'"><MarcheAzmIcone nom="package" />{{ x('pays.y_acheter') }}</button><button type="button" :aria-pressed="mode === 'vendre'" @click="mode = 'vendre'"><MarcheAzmIcone nom="building-store" />{{ x('pays.y_vendre') }}</button></div>
            <div class="g g2 s2"><MarcheAzmTuile v-for="p in duPays" :key="p.f" :filiere="p.f" :sous="p.v ? x('commun.montant_an', { montant: montant(p.v) }) : undefined" :vers="lienProduit(p.f)" /></div>
            <NuxtLink class="l s2" :to="`${R}/zlecaf/${vu}`">{{ x('accueil.ouvrir_page', { pays: le(vu) }) }}</NuxtLink></template>
          <template v-else><h3 class="s2" style="margin-bottom: .75rem">{{ x('accueil.par_produit') }}</h3><div class="g vitrine"><MarcheAzmTuile v-for="f in VITRINE" :key="f" :filiere="f" :vers="`${R}/filieres/${f}`" /></div>
            <NuxtLink class="l" style="margin-top: .75rem" :to="`${R}/filieres`">{{ x('accueil.tous_produits', { n: at.filieres.length }) }}</NuxtLink><p class="nt">{{ x('commun.photos') }}</p></template>
        </div>
      </div></section>

      <section class="w s"><MarcheAzmPlusPres :depart="mien" /></section>

      <section class="w s">
        <div class="tt"><h2>{{ x('accueil.places') }}</h2><p>{{ x('accueil.places_t') }}</p></div>
        <div class="g g3"><MarcheAzmPlace v-for="p in places.slice(0, toutes ? 6 : 3)" :key="p.a + p.f" :place="p" /></div>
        <button v-if="!toutes && places.length > 3" type="button" class="l" style="margin-top: .75rem" @click="toutes = true">{{ x('accueil.places_plus') }}</button>
        <MarcheAzmSource />
      </section>
    </MarcheAzmPret>

    <section class="w s"><NuxtLink class="bande claire" :to="`${R}/investir`"><span class="rond"><MarcheAzmIcone nom="heart-handshake" /></span><div><h3>{{ x('investir.bande') }}</h3><p class="nt">{{ x('investir.bande_t') }}</p></div><MarcheAzmIcone nom="arrow-right" /></NuxtLink></section>

    <section class="w s">
      <div class="tt"><h2>{{ x('accueil.membres') }}</h2></div>
      <div class="puces"><button v-for="g in ['', 'vend', 'cherche', 'investit', 'troc', 'don']" :key="g" type="button" :aria-pressed="genre === g" @click="genre = g">{{ g ? x(`sens.${g}`) : x('accueil.toutes') }}</button></div>
      <div v-if="annonces?.annonces.length" class="g g4 s2"><MarcheAzmAnnonce v-for="a in annonces.annonces" :key="a.id" :annonce="a" /></div>
      <div v-else class="vide s2">{{ x('accueil.aucune_annonce') }}<br><NuxtLink class="b p" :to="`${R}/publier${genre ? `?genre=${genre}` : ''}`">{{ x('accueil.premier') }}</NuxtLink></div>
      <NuxtLink class="b s2" :to="`${R}/annonces`">{{ x('accueil.toutes_annonces') }}</NuxtLink>
    </section>

    <section class="w s"><div class="tt" style="text-align: center"><h2>{{ x('reseau.titre') }}</h2></div>
      <div class="roue"><span class="coeur"><MarcheAzmIcone nom="building-store" />{{ x('reseau.centre') }}</span><NuxtLink v-for="[i, k, v] in RESEAU" :key="k" class="voisin" :to="v"><span class="rond"><MarcheAzmIcone :nom="i" /></span><span><b>{{ x(`reseau.${k}`) }}</b><small>{{ x(`reseau.${k}_t`) }}</small></span></NuxtLink></div>
    </section>

    <section class="w s">
      <div class="tt"><h2>{{ x('annuaire.titre') }}</h2><p v-if="comptes?.total">{{ x('annuaire.total', { n: comptes.total, p: comptes.pays }) }}</p></div>
      <div class="g g4"><div v-for="f in FAMILLES_ACTEUR" :key="f.cle" class="c nu"><NuxtLink :to="`${R}/annuaire?famille=${f.cle}`" class="c pale" style="display: grid; gap: .3rem; border-radius: 0"><MarcheAzmIcone class="gd" :nom="f.icone" /><h3>{{ x(`familles_acteur.${f.cle}`) }}</h3><small>{{ x(`familles_acteur.${f.cle}_t`) }}</small></NuxtLink>
        <ul class="lg" style="padding: 0 1.1rem .5rem"><li v-for="m in f.types" :key="m"><MarcheAzmIcone :nom="ICONE_ACTEUR[m]!" /><NuxtLink :to="`${R}/annuaire?famille=${f.cle}&metier=${m}`" style="flex: 1">{{ x(`metiers.${m}`) }}</NuxtLink><b class="vert">{{ comptes?.types[m] || x('annuaire.ouvert') }}</b></li></ul></div></div>
      <NuxtLink class="l" style="margin-top: .75rem" :to="`${R}/inscrire`">{{ x('annuaire.inscrire') }}</NuxtLink>
    </section>

    <section class="w s g g2"><div class="c pale"><h2>{{ x('zlecaf.quoi') }}</h2><p>{{ x('zlecaf.quoi_t') }}</p><div class="rang s2"><NuxtLink class="b p" :to="`${R}/guide`">{{ x('barre.guide') }}</NuxtLink><NuxtLink class="l" :to="`${R}/zlecaf`">{{ x('zlecaf.savoir') }}</NuxtLink></div></div><MarcheAzmDesk court /></section>

    <section class="w s"><div class="tt"><h2>{{ x('accueil.vivre') }}</h2></div><div class="g g4"><NuxtLink v-for="[i, k, v] in ([['speakerphone', 'montrer', `${R}/publier`], ['pencil', 'completer', `${R}/donnee`], ['lifebuoy', 'demander', `${R}/guide#questions`], ['device-gamepad-2', 'jouer', `${R}/activites`]] as const)" :key="k" class="outil" :to="v"><MarcheAzmIcone :nom="i" /><b>{{ x(`accueil.${k}`) }}</b><small>{{ x(`accueil.${k}_t`) }}</small></NuxtLink></div></section>
  </div>
</template>
