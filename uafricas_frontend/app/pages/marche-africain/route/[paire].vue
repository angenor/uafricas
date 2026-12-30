<script setup lang="ts">
/**
 * Une route : de quel pays à quel pays, pour quel produit. Le marché d'abord
 * (chiffre relevé), puis six feux, la ZLECAf, le transport, les deux sens, la
 * feuille de route à imprimer (`?feuille=1`).
 */
import { COMPAGNIES, entrer, estPays, FICHE, ILES, km, memeMonnaie, modes, soin, unionCommune, cleRoute, type Achat } from '~/marche/calculs'
import { depot, SITES_UNIONS, SOURCES, statut, tarifs } from '~/marche/ratifications'
import type { AnnonceMarche } from '~/composables/useMarche'
import type { ActeurAPI } from '~/composables/useZlecaf'

const route = useRoute()
const [a, b] = String(route.params.paire).toLowerCase().split('-') as [string, string]
definePageMeta({ layout: 'marche', key: r => String(r.params.paire) })
if (!estPays(a) || !estPays(b) || a === b) throw createError({ statusCode: 404, statusMessage: 'Route inconnue', fatal: true })

const { x, appel, atlas, nom, le, Le, au, du, nomFiliere, montant, kilometres, reponse, monnaies, bi, nb, dire, rater, formaterDateCourte, sigle, uneUnion } = useMarche()
const { listerActeurs } = useZlecaf()
const { etat, rafraichir } = useEtatsRoutes()
const { redirigerVersConnexion } = useAuth()
const userStore = useUserStore()
const R = '/marche-africain'

const demande = computed(() => (typeof route.query.produit === 'string' ? route.query.produit.slice(0, 40) : ''))
const f = computed(() => (atlas.value?.filiere[demande.value] ? demande.value : ''))
const libre = computed(() => (atlas.value && demande.value && !f.value ? demande.value : ''))
const achete = computed(() => route.query.sens === 'acheter')
useHead({ title: () => `${x('route.titre_page', { a: nom(a), b: nom(b) })} | AfroZmarket` })
useApercuSocial(() => ({ titre: x('route.titre_page', { a: nom(a), b: nom(b) }), description: x('route.description', { a: nom(a), b: nom(b) }) }))

const dit = computed(() => (f.value ? reponse(a, b, f.value) : null))
const total = computed(() => (atlas.value?.dejaVendu(a, b) ?? []).reduce((s, z) => s + z.v, 0))
const union = unionCommune(a, b)
const passage = entrer(a, b)
const monnaie = memeMonnaie(a, b)
const papss = FICHE[a]!.papss === 'v' && FICHE[b]!.papss === 'v'
const vu = computed(() => etat(a, b))
const feuTransport = computed(() => (vu.value?.etat === 'fermee' || vu.value?.etat === 'lente' ? { feu: vu.value.sur && vu.value.etat === 'fermee' ? 'n' : 'o', mot: vu.value.sur ? x(`etat.${vu.value.etat}`) : x('route.a_verifier') } : cleRoute(a, b) === 'ci-sn' ? { feu: 'g', mot: x('route.ligne_connue') } : { feu: 'o', mot: x('route.a_organiser') }))
const moyens = computed(() => modes(a, b, f.value).map((m) => {
  if (m.mode !== 'route' || !vu.value?.etat) return { ...m, dit: '', titre: '' }
  if (vu.value.etat === 'ouverte') return vu.value.sur ? { ...m, etat: 'su' as const, titre: x('etat.ouverte'), dit: vu.value.texte || x('etat.usagers') } : { ...m, dit: '', titre: '' }
  return { ...m, etat: (vu.value.sur && vu.value.etat === 'fermee' ? 'no' : 'lo') as 'no' | 'lo', titre: vu.value.sur ? x(`etat.${vu.value.etat}`) : x('route.a_verifier'), dit: vu.value.texte || x('etat.usagers'), source: vu.value.source ?? undefined }
}))
const soinDit = computed(() => (f.value ? soin(f.value) : null))
const compagnies = (COMPAGNIES[`${a}-${b}`] ?? [])

const { data: acteurs } = useAsyncData(`azm-route-acteurs-${a}-${b}`, async () => {
  const [pa, pb, tra, tri] = await Promise.all([a, b].map(c => listerActeurs({ pays: c })).concat(['transporteur', 'transitaire'].map(t => listerActeurs({ type_acteur: t, de: a, vers: b } as never))))
  const trois = (l: typeof pa, c: string) => ['autorite_commerce', 'chambre_commerce', 'normes_controle'].map(t => l?.acteurs.find(z => z.type_acteur === t && z.pays?.code_iso2.toLowerCase() === c)).filter((z): z is ActeurAPI => !!z)
  return { a: trois(pa!, a), b: trois(pb!, b), tra: tra?.acteurs ?? [], tri: tri?.acteurs ?? [] }
}, { server: false })
const { data: annonces } = useAsyncData(`azm-route-annonces-${a}-${b}`, () => appel<{ annonces: AnnonceMarche[] }>('GET', `/annonces?de=${a}&vers=${b}&par_page=4`), { server: false })
interface Donnee { id: string, genre: string, texte: string, source: string, filiere: string | null, etat: string, le: string, auteur: string | null, mienne: boolean, dit: boolean, voix: number }
const { data: donnees, refresh: relireDonnees } = useAsyncData(`azm-route-donnees-${a}-${b}`, () => appel<Donnee[]>('GET', `/donnees?de=${a}&vers=${b}`), { server: false })
useRelireConnecte(relireDonnees)
const confirmer = async (id: string) => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  try { const r = await appel<{ publiee: boolean }>('POST', `/donnees/${id}/confirmer`); dire(x(r.publiee ? 'donnee.publiee' : 'donnee.confirmee')); await relireDonnees() }
  catch (e) { rater(e) }
}

/* ---- suivre ---- */
const suivie = ref(false)
const { data: mien, refresh: relireMien } = useAsyncData('azm-mon-marche', () => (userStore.isAuthenticated ? appel<{ suivis: Array<[string, string]> }>('GET', '/mon-marche') : Promise.resolve(null)), { server: false })
useRelireConnecte(relireMien)
watchEffect(() => { suivie.value = !!mien.value?.suivis?.some(s => s[0] === a && s[1] === b) })
const suivre = async () => {
  if (!userStore.isAuthenticated) return redirigerVersConnexion()
  try { await appel(suivie.value ? 'DELETE' : 'PUT', `/suivis/${a}/${b}`); suivie.value = !suivie.value; dire(x(suivie.value ? 'route.suivie_dit' : 'route.non_suivie')) }
  catch (e) { rater(e) }
}
const adresse = (de: string, vers: string, p = f.value) => ({ path: `${R}/route/${de}-${vers}`, query: { produit: p || undefined } })
const publier = computed(() => ({ path: `${R}/publier`, query: { genre: achete.value ? 'cherche' : 'vend', produit: demande.value || undefined, de: a, vers: b } }))
const partage = ref(false)
const lienWa = computed(() => `https://wa.me/?text=${encodeURIComponent(`${x('route.titre_page', { a: nom(a), b: nom(b) })}${f.value ? `, ${nomFiliere(f.value)}` : ''} : ${useRequestURL().origin}${route.fullPath}`)}`)

/* ---- la feuille de route : quatre étapes cochées sur l'appareil ---- */
const feuille = computed(() => route.query.feuille === '1')
const cle = `azm_feuille_${a}-${b}`
const coches = ref<boolean[]>([false, false, false, false])
onMounted(() => { try { const v = JSON.parse(localStorage.getItem(cle) ?? '[]'); coches.value = [0, 1, 2, 3].map(i => !!v[i]) } catch { /* stockage fermé */ } })
const cocher = (i: number) => {
  coches.value[i] = !coches.value[i]
  try { localStorage.setItem(cle, JSON.stringify(coches.value)) } catch { /* stockage fermé */ }
  if (coches.value.every(Boolean)) dire(x('route.prete'))
}
const enc = [a, b].filter(c => FICHE[c]!.e)
const etapes = computed(() => {
  const r = useMarche().rat.value
  const pas = r ? [a, b].filter(c => statut(r, c) !== 'oui') : []
  const no = acteurs.value?.b.find(z => z.type_acteur === 'normes_controle')
  const fam = atlas.value?.filiere[f.value]?.famille
  return [
    { t: 'droits', x: [union && x('route.et_meme_union', { union: uneUnion(union) }), pas.length ? x('route.et_pas', { pays: pas.map(nom).join(` ${x('commun.et')} `) }) : x('route.et_deux')].filter(Boolean).join(' '), lien: SOURCES.etariff, mot: 'e-Tariff Book' },
    { t: 'origine', x: x('route.et_origine'), lien: SOURCES.origine, mot: x('route.guide_origine') },
    { t: 'normes', x: [fam === 'agriculture' && x('route.et_vegetal'), fam === 'peche_elevage' && x('route.et_animal'), no ? x('route.et_norme', { nom: no.nom.replace(/ \(.*/, '') }) : x('route.et_desk', { au: au(b), nom: nom(b) })].filter(Boolean).join(' ') },
    { t: 'transport', x: `${x('route.et_km', { km: kilometres(km(a, b)) })} ${enc.length ? x('route.et_enclave', { pays: enc.map(nom).join(` ${x('commun.et')} `) }) : ILES.has(a) || ILES.has(b) ? x('route.et_ile') : x('route.et_libre')}` },
  ]
})
const imprimer = () => window.print()
const sensDe = (p: string, q: string, sauf: string) => (atlas.value?.dejaVendu(p, q) ?? []).filter(z => z.f !== sauf).slice(0, 5)
const places = computed(() => (atlas.value?.places(a, b) ?? []).filter(z => z.f !== f.value && z.f !== 'petrole').slice(0, 3))
const rienDeReleve = computed(() => (f.value ? !(dit.value?.achat as Achat | undefined) : !total.value))
</script>

<template>
  <div v-if="feuille" class="w s">
    <div class="c">
      <div class="rang sans-papier" style="margin-bottom: 1rem"><NuxtLink class="b" :to="adresse(a, b)"><MarcheAzmIcone nom="arrow-left" />{{ x('commun.voir_route') }}</NuxtLink><button type="button" class="b p" @click="imprimer"><MarcheAzmIcone nom="printer" />{{ x('route.imprimer') }}</button></div>
      <h1>{{ x('route.feuille') }}</h1>
      <p class="noms s2" style="font-size: 1.3rem"><span><MarcheAzmDrapeau :pays="a" grand />{{ nom(a) }}</span><MarcheAzmIcone nom="arrow-right" /><span><MarcheAzmDrapeau :pays="b" grand />{{ nom(b) }}</span><b v-if="demande">{{ nomFiliere(f, libre) }}</b></p>
      <p v-if="dit" class="s2">{{ dit.texte }}</p>
      <ol class="lg s2"><li v-for="(e, i) in etapes" :key="e.t"><span class="rond">{{ i + 1 }}</span><div><h3>{{ x(`route.${e.t}`) }}</h3><p>{{ e.x }}</p><small v-if="e.lien">{{ e.lien }}</small></div></li></ol>
      <template v-for="c in [a, b]" :key="c"><h3 class="s2">{{ x('route.contacts', { au: au(c), nom: nom(c) }) }}</h3><ul class="lg"><li v-for="z in acteurs?.[c === a ? 'a' : 'b'] ?? []" :key="z.id"><span><b>{{ z.nom }}</b><small>{{ [x(`metiers.${z.type_acteur}`), z.telephone, z.email, z.site_web].filter(Boolean).join(' · ') }}</small></span></li></ul></template>
      <p class="nt s2">{{ x('route.feuille_pied', { date: formaterDateCourte(new Date()) }) }}</p>
    </div>
  </div>

  <div v-else>
    <header class="tete deux"><div class="w">
      <div>
        <h1 class="noms"><span><MarcheAzmDrapeau :pays="a" grand />{{ nom(a) }}</span><MarcheAzmIcone nom="arrow-right" /><span><MarcheAzmDrapeau :pays="b" grand />{{ nom(b) }}</span></h1>
        <p v-if="demande" style="margin-top: .9rem"><NuxtLink class="b" :to="f ? `${R}/filieres/${f}` : `${R}/filieres`"><MarcheAzmIcone :filiere="f || null" />{{ nomFiliere(f, libre) }}</NuxtLink></p>
        <template v-if="atlas">
          <template v-if="dit"><h2 style="margin: 1rem 0 .2rem">{{ dit.titre }}</h2><p v-if="dit.achat"><span class="grand">{{ montant(dit.deja || dit.achat[1]) }}</span> <small>{{ x(dit.deja ? 'commun.par_an' : 'route.ailleurs') }}</small></p><p style="margin-top: .4rem">{{ dit.texte }}</p></template>
          <template v-else-if="libre"><h2 style="margin: 1rem 0 .2rem">{{ x('reponse.ouvrir_titre') }}</h2><p>{{ x('route.libre') }}</p></template>
          <p v-else style="margin-top: 1rem"><span class="grand">{{ total ? montant(total) : x('route.a_inventer') }}</span> <small v-if="total">{{ x('route.tous_produits') }}</small></p>
        </template>
        <p v-else class="nt" style="margin-top: 1rem">{{ x('commun.chargement') }}</p>
        <div class="rang" style="margin-top: 1.2rem">
          <NuxtLink class="b p" :to="publier"><MarcheAzmIcone nom="plus" />{{ x(achete ? 'route.publier_demande' : 'route.publier_offre') }}</NuxtLink>
          <button type="button" class="b" :aria-pressed="suivie" @click="suivre"><MarcheAzmIcone nom="bell" />{{ x(suivie ? 'route.suivie' : 'route.suivre') }}</button>
          <NuxtLink class="b" :to="{ path: `${R}/route/${b}-${a}`, query: route.query }"><MarcheAzmIcone nom="arrows-exchange" />{{ x('route.inverser') }}</NuxtLink>
          <a class="b" :href="lienWa" target="_blank" rel="noopener"><MarcheAzmIcone nom="brand-whatsapp" />{{ x('commun.envoyer') }}</a>
          <button type="button" class="b" :aria-label="x('commun.partager')" @click="partage = true"><MarcheAzmIcone nom="share" /></button>
        </div>
      </div>
      <div class="blanc" style="padding: 0; overflow: hidden"><MarcheAzmCarte :nom="x('route.carte', { a: nom(a), b: nom(b) })" :teintes="{ [a]: 't-de', [b]: 't-vers' }" :routes="[[a, b]]" :cadrer="[a, b]" camion @choisir="navigateTo(`${R}/zlecaf/${$event}`)" /></div>
    </div></header>
    <AfricansModalePartage :is-open="partage" :titre="x('route.titre_page', { a: nom(a), b: nom(b) })" :texte-partage="x('route.titre_page', { a: nom(a), b: nom(b) })" sans-mur @close="partage = false" />

    <MarcheAzmPret v-slot="{ rat }">
      <div class="w s2">
        <nav class="feux" :aria-label="x('route.feux')">
          <a class="feu" :class="`f-${dit ? dit.feu : 'g'}`" href="#produits"><MarcheAzmIcone nom="trending-up" /><small>{{ x('route.marche') }}</small><b>{{ x(`route.feu_${dit?.cas ?? 'voir'}`) }}</b></a>
          <a class="feu" :class="`f-${[a, b].every(c => statut(rat, c) === 'oui') ? 'g' : 'o'}`" href="#zlecaf"><MarcheAzmIcone nom="clipboard-check" /><small>{{ x('commun.zlecaf') }}</small><b>{{ x([a, b].every(c => statut(rat, c) === 'oui') ? 'route.les_deux' : 'route.pas_partout') }}</b></a>
          <a class="feu" :class="`f-${union ? 'g' : 'o'}`" href="#zlecaf"><MarcheAzmIcone nom="scale" /><small>{{ x('route.union') }}</small><b>{{ union ? sigle(union) : x('route.aucune') }}</b></a>
          <a class="feu" :class="`f-${feuTransport.feu}`" href="#transport"><MarcheAzmIcone nom="truck" /><small>{{ x('route.transport') }}</small><b>{{ feuTransport.mot }}</b></a>
          <a class="feu" :class="`f-${passage.feu}`" href="#zlecaf"><MarcheAzmIcone nom="id-badge-2" /><small>{{ x('route.y_aller') }}</small><b>{{ x(`visa.${passage.cas}`) }}</b></a>
          <a class="feu" :class="`f-${monnaie || papss ? 'g' : 'o'}`" href="#zlecaf"><MarcheAzmIcone nom="coins" /><small>{{ x('route.payer') }}</small><b>{{ x(monnaie === 2 ? 'route.meme_monnaie' : monnaie ? 'route.rand' : papss ? 'route.papss' : 'route.banque') }}</b></a>
        </nav>

        <NuxtLink v-if="rienDeReleve" class="bande s" :to="`${R}/donnee?de=${a}&vers=${b}${f ? `&produit=${f}` : ''}`"><span class="rond"><MarcheAzmIcone nom="users-plus" /></span><div><h3>{{ x('route.premier') }}</h3><p>{{ x('route.premier_t') }}</p></div><span class="b">{{ x('donnee.partager') }}</span></NuxtLink>

        <section id="zlecaf" class="s">
          <div class="tt"><h2>{{ x('route.zlecaf_titre') }}</h2></div>
          <div class="c zl2">
            <MarcheAzmTampon v-for="c in [a, b]" :key="c" :haut="nom(c)" :bas="x('commun.zlecaf')" :centre="x(`statut.${statut(rat, c)}`)" :sous="depot(rat, c) ? formaterDateCourte(depot(rat, c)!) : undefined" :pale="statut(rat, c) !== 'oui'" :dit="`${nom(c)} : ${x(`statut.${statut(rat, c)}`)}`" :style="{ order: c === a ? 0 : 2 }" />
            <div style="order: 1">
              <h3>{{ x([a, b].every(c => statut(rat, c) === 'oui') ? 'route.oui_deux' : 'route.non_deux') }}</h3>
              <p>{{ [a, b].some(c => statut(rat, c) !== 'oui') ? x('route.pas_droits', { pays: [a, b].filter(c => statut(rat, c) !== 'oui').map(nom).join(` ${x('commun.et')} `) }) : [a, b].every(c => tarifs(rat, c).feu === 'g') ? x('route.tarifs_deux') : x('route.tarifs_verifier', { pays: [a, b].filter(c => tarifs(rat, c).feu !== 'g').map(c => `${nom(c)} (${x(`tarifs.${tarifs(rat, c).cas}`)})`).join(', ') }) }}
                <template v-if="union">{{ x('route.partagent') }} <a class="l" :href="SITES_UNIONS[union]" target="_blank" rel="noopener">{{ uneUnion(union) }}</a>{{ x('route.partagent_t') }}</template></p>
              <p style="margin-top: .6rem">{{ x(`visa.${passage.cas}_t`, { note: passage.note, au: au(b), nom: nom(b) }) }} {{ monnaie === 2 ? x('route.monnaie_meme') : monnaie ? x('route.monnaie_rand') : papss ? x('route.monnaie_papss') : '' }}</p>
              <p v-for="c in [a, b]" :key="c" class="rang serre" style="margin-top: .4rem"><MarcheAzmDrapeau :pays="c" /><b>{{ nom(c) }}</b> <span>{{ monnaies(c) }}</span></p>
              <p class="nt s2">{{ x('route.afripulse') }}</p><div class="rang"><NuxtLink v-for="c in [a, b]" :key="c" class="b petit" :to="`/afripulse/pays/${c}`"><MarcheAzmDrapeau :pays="c" />{{ nom(c) }}</NuxtLink></div>
              <p style="margin-top: .75rem">{{ x('route.textes') }} <NuxtLink v-for="c in [a, b]" :key="c" class="l" :to="`${R}/zlecaf/${c}?onglet=regles`" style="margin-inline-end: .7rem">{{ nom(c) }}</NuxtLink></p>
            </div>
          </div>
          <MarcheAzmSource>{{ x('route.source_depots') }} <a class="l" :href="SOURCES.depots" target="_blank" rel="noopener">tralac</a></MarcheAzmSource>
        </section>

        <section id="transport" class="s">
          <div class="tt"><h2>{{ x(f === 'banane' ? 'route.transporter_banane' : f ? 'route.transporter_produit' : 'route.transporter') }}</h2><p v-if="soinDit" class="rang serre"><MarcheAzmIcone :nom="soinDit[0]" />{{ x(`soin.${soinDit[1]}`) }}</p></div>
          <MarcheAzmEtatRoute :de="a" :vers="b" :etat="vu" @change="rafraichir()" />
          <div class="g g3 s2"><div v-for="m in moyens" :key="m.mode" class="c rang serre" style="align-items: start"><MarcheAzmIcone class="gd" :nom="m.mode === 'mer' ? 'ship' : m.mode === 'route' ? 'truck' : 'plane'" /><div><small>{{ x(`transport.${m.mode}`) }}</small><h3 :class="{ vert: m.etat === 'su' }">{{ m.titre || x(`transport.${m.mode}_${m.cas}`) }}</h3><p>{{ m.dit || (m.cas === 'voisin' ? x('transport.mer_voisin_t', { ports: [a, b].filter(c => !FICHE[c]!.port).map(c => bi(FICHE[c]!.voisin)).filter(Boolean).join(', ') }) : m.cas === 'ports' ? x('transport.mer_ports_t', { a: bi(FICHE[a]!.port), b: bi(FICHE[b]!.port) }) : x(`transport.${m.mode}_${m.cas}_t`)) }}</p><a v-if="m.source" class="l" :href="m.source" target="_blank" rel="noopener nofollow">{{ x('commun.source') }}</a><span v-else-if="m.etat === 'po' && m.mode !== 'air'" class="jeton n1">{{ x('etat.a_confirmer') }}</span></div></div></div>
          <div class="g g2 s2">
            <div class="c"><h3>{{ x('route.qui_transporte') }}</h3><ul class="lg" style="margin-top: .6rem"><li v-for="c in compagnies" :key="c.nom"><MarcheAzmIcone nom="ship" /><a class="tout" :href="c.source" target="_blank" rel="noopener"><span><b>{{ c.nom }}</b><small>{{ x(`transport.${c.cle}`) }}</small></span></a></li></ul><MarcheAzmContacts :acteurs="acteurs?.tra ?? []" /><NuxtLink class="l" :to="`${R}/inscrire?metier=transporteur&de=${a}&vers=${b}`"><MarcheAzmIcone nom="plus" />{{ x('route.votre_trajet') }}</NuxtLink></div>
            <div class="c"><h3>{{ x('route.qui_douane') }}</h3><ul class="lg" style="margin-top: .6rem"><li v-for="c in [a, b].filter(p => FICHE[p]!.trx)" :key="c"><MarcheAzmIcone nom="file-text" /><a class="tout" :href="FICHE[c]!.trx![2]" target="_blank" rel="noopener"><span><b>{{ bi(FICHE[c]!.trx![0]) }}</b><small>{{ bi(FICHE[c]!.trx![1]) }}</small></span></a></li></ul><MarcheAzmContacts :acteurs="acteurs?.tri ?? []" /><NuxtLink class="l" :to="`${R}/inscrire?metier=transitaire&de=${a}&vers=${b}`"><MarcheAzmIcone nom="plus" />{{ x('route.vous_transitaire') }}</NuxtLink></div>
          </div>
        </section>

        <section id="produits" class="s">
          <div class="tt"><h2>{{ x(f ? 'route.autres' : 'route.leurs') }}</h2><p>{{ x('route.vide_retour') }}</p></div>
          <div class="c g g2"><div v-for="[p, q, sauf] in ([[a, b, f], [b, a, '']] as const)" :key="p"><h3 class="rang serre"><MarcheAzmDrapeau :pays="p" />{{ nom(p) }}<MarcheAzmIcone nom="arrow-right" /><MarcheAzmDrapeau :pays="q" />{{ nom(q) }}</h3>
            <NuxtLink v-for="(z, i) in sensDe(p, q, sauf)" :key="z.f" class="ligne" :style="i ? undefined : { marginTop: '.6rem' }" :to="adresse(p, q, z.f)"><MarcheAzmIcone :filiere="z.f" /><b>{{ nomFiliere(z.f) }}</b><u><i :style="{ width: `${Math.max(3, z.v / sensDe(p, q, sauf)[0]!.v * 100)}%` }" /></u><em>{{ montant(z.v) }}</em></NuxtLink>
            <p v-if="!sensDe(p, q, sauf).length" class="nt">{{ x('route.rien_sens') }}</p></div></div>
          <template v-if="places.length"><h3 class="s2" style="margin-bottom: .75rem">{{ x('accueil.places') }}</h3><div class="g g3"><MarcheAzmPlace v-for="p in places" :key="p.f" :place="p" /></div></template>
          <MarcheAzmSource />
        </section>

        <section v-if="donnees?.length" class="s"><div class="tt"><h2>{{ x('donnee.membres') }}</h2><p>{{ x('donnee.membres_t') }}</p></div>
          <div class="g g2"><div v-for="d in donnees" :key="d.id" class="c"><p class="rang"><span class="jeton" :class="d.etat === 'publiee' ? 'n2' : 'n1'">{{ x(d.etat === 'publiee' ? 'donnee.sure' : 'donnee.attend') }}</span><small>{{ x(`donnee.${d.genre}`) }}{{ d.filiere ? ` · ${nomFiliere(d.filiere)}` : '' }}</small></p><p style="overflow-wrap: anywhere; margin-top: .4rem">{{ d.texte }}</p><small>{{ x('commun.source') }} : {{ d.source }} · {{ formaterDateCourte(d.le) }}{{ d.auteur ? ` · ${d.auteur}` : '' }}</small><p v-if="d.etat !== 'publiee' && !d.mienne && !d.dit"><button type="button" class="b petit" style="margin-top: .6rem" @click="confirmer(d.id)"><MarcheAzmIcone nom="check" />{{ x('etat.je_confirme') }}</button></p></div></div></section>

        <div class="g g73 s">
          <section class="c"><h2>{{ x('route.feuille') }}</h2><ol class="lg"><li v-for="(e, i) in etapes" :key="e.t" style="align-items: start"><input :id="`et${i}`" type="checkbox" :checked="coches[i]" @change="cocher(i)"><div><label :for="`et${i}`"><h3>{{ x(`route.${e.t}`) }}</h3></label><p>{{ e.x }}</p><a v-if="e.lien" class="l" :href="e.lien" target="_blank" rel="noopener">{{ e.mot }}</a></div></li></ol><NuxtLink class="b" style="margin-top: .75rem" :to="{ path: route.path, query: { produit: demande || undefined, feuille: 1 } }"><MarcheAzmIcone nom="printer" />{{ x('route.imprimer') }}</NuxtLink></section>
          <section class="c"><h2>{{ x('route.a_qui') }}</h2><template v-for="c in [a, b]" :key="c"><h3 class="rang serre" style="margin-top: .6rem"><MarcheAzmDrapeau :pays="c" />{{ nom(c) }}</h3><MarcheAzmContacts :acteurs="acteurs?.[c === a ? 'a' : 'b'] ?? []" /><NuxtLink v-if="acteurs && !acteurs[c === a ? 'a' : 'b'].length" class="l" :to="`${R}/inscrire?pays=${c}`">{{ x('route.aucun_contact') }}</NuxtLink></template></section>
        </div>

        <section class="s"><div class="tt"><h2>{{ x('route.annonces') }}</h2></div>
          <div v-if="annonces?.annonces.length" class="g g4"><MarcheAzmAnnonce v-for="n in annonces.annonces" :key="n.id" :annonce="n" /></div>
          <div v-else class="bande"><span class="rond"><MarcheAzmIcone nom="speakerphone" /></span><div><h3>{{ x('route.premier') }}</h3><p>{{ x('route.premier_annonce') }}</p></div><NuxtLink v-for="g in ['vend', 'cherche']" :key="g" class="b" :to="{ path: `${R}/publier`, query: { genre: g, de: a, vers: b, produit: demande || undefined } }">{{ x(`sens.${g}`) }}</NuxtLink></div></section>

        <NuxtLink v-if="!rienDeReleve" class="bande s" :to="`${R}/donnee?de=${a}&vers=${b}${f ? `&produit=${f}` : ''}`"><span class="rond"><MarcheAzmIcone nom="users-plus" /></span><div><h3>{{ x('route.connaissez') }}</h3><p>{{ x('route.connaissez_t') }}</p></div><span class="b">{{ x('donnee.partager') }}</span></NuxtLink>
        <NuxtLink class="bande s2" :to="`${R}/activites/ca-bloque?de=${a}&vers=${b}`"><span class="rond"><MarcheAzmIcone nom="alert-triangle" /></span><div><h3>{{ x('route.bloque') }}</h3><p>{{ x('route.bloque_t') }}</p></div><span class="b">{{ x('route.signaler') }}</span></NuxtLink>
        <MarcheAzmReseau :pays="achete ? a : b" />
      </div>
    </MarcheAzmPret>
  </div>
</template>
