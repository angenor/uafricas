<script setup lang="ts">
import type { SaisieEtape } from '~/components/afroconnect/Etape.vue'

/** Ma route : les lieux où l'on a vécu, et ceux qui y sont passés. Privée au départ ; les croisements demandent un accord. */
// Ouverte à tous : on voit ce que la route apporte avant de créer un compte. Rien ne s'enregistre sans lui.
definePageMeta({ layout: 'afroconnect' })
const { x, appel, rater, dire, nomPays, annees, compteRequis } = useAfroconnect()
const store = useUserStore()
const q = useRoute().query
const { route, croisees, lire: lireRoute, accorder: accorderA } = useCroisees()
/** Passées par les mêmes lieux ; les autres n'ont que des amis en commun. */
const passees = computed(() => croisees.value.filter(p => p.reperes.length))
const groupes = ref<GroupeAfc[]>([])
const erreur = ref(false)
const lire = async () => {
  try { await lireRoute(); erreur.value = false }
  catch { erreur.value = true; return }
  groupes.value = await appel<GroupeAfc[]>('GET', '/groupes').catch(() => [])
}
const saisie = ref<SaisieEtape | null>(null)
const ouverte = computed({ get: () => !!saisie.value, set: (v) => { if (!v) saisie.value = null } })
const raconte = ref(false)
const creer = ref(false)
/** Sans compte, toute action mène à la connexion, puis ramène à l'étape choisie. */
watch([saisie, raconte, creer], ([s, r, c]) => {
  if (store.isAuthenticated || (!s && !r && !c)) return
  saisie.value = null; raconte.value = false; creer.value = false
  navigateTo({ path: '/login', query: { redirect: `/retrouve-amis/route${s ? `?ajouter=${s.type}` : ''}` } })
})
useRelireConnecte(async () => {
  await lire()
  const t = String(q.ajouter ?? '')
  if ((TYPES_ETAPE as readonly string[]).includes(t)) saisie.value = { type: t as TypeEtape, nom: String(q.nom ?? ''), ville: String(q.ville ?? ''), pays: String(q.pays ?? ''), debut: Number(q.de) || null, fin: Number(q.a) || null }
})
const etapes = computed(() => route.value?.etapes ?? [])
const REPERES = TYPES_ETAPE.filter(t => t !== 'ville_residence')
const deType = (t: TypeEtape) => etapes.value.filter(e => e.type === t)
const editer = (e: EtapeRoute) => { saisie.value = { id: e.id, type: e.type, nom: e.nom, ville: e.ville ?? '', pays: e.pays ?? '', debut: e.annee_debut, fin: e.annee_fin, cache: e.cache } }
const cacher = async (e: EtapeRoute) => {
  try { await appel('PUT', `/route/etapes/${e.id}`, { type: e.type, nom: e.nom, ville: e.ville ?? '', pays: e.pays ?? '', annee_debut: e.annee_debut, annee_fin: e.annee_fin, cache: !e.cache }); await lire(); dire(x(e.cache ? 'route.montree' : 'route.cachee')) }
  catch (er) { rater(er) }
}
const aRetirer = ref<EtapeRoute | null>(null)
const retire = computed({ get: () => !!aRetirer.value, set: (v) => { if (!v) aRetirer.value = null } })
const retirer = async () => { const e = aRetirer.value; aRetirer.value = null; if (e) try { await appel('DELETE', `/route/etapes/${e.id}`); await lire(); dire(x('route.retiree')) } catch (er) { rater(er) } }
/* ---- une année, et ceux qui y étaient ---- */
const ICI = new Date().getFullYear()
const datees = computed(() => etapes.value.filter(e => e.annee_debut))
const min = computed(() => Math.min(ICI, ...datees.value.map(e => e.annee_debut!)))
const an = ref<number | null>(null)
const annee = computed({ get: () => an.value ?? datees.value[0]?.annee_debut ?? ICI, set: (v: number) => { an.value = v } })
/* Une année, ou une période : deux repères, dans n'importe quel ordre. */
const periode = ref(false)
const autreAn = ref<number | null>(null)
const bout = computed({ get: () => autreAn.value ?? Math.min(ICI, annee.value + 5), set: (v: number) => { autreAn.value = v } })
const debut = computed(() => (periode.value ? Math.min(annee.value, bout.value) : annee.value))
const fin = computed(() => (periode.value ? Math.max(annee.value, bout.value) : annee.value))
const choisirMode = (p: boolean) => { arreter(); if (p && autreAn.value === null) autreAn.value = Math.min(ICI, annee.value + 5); periode.value = p }
const dedans = computed(() => datees.value.filter(e => e.annee_debut! <= fin.value && (e.annee_fin ?? e.annee_debut!) >= debut.value))
const la = computed(() => dedans.value.at(-1))
const iciPays = computed(() => [...new Set((periode.value ? dedans.value : la.value ? [la.value] : []).map(e => e.pays).filter((c): c is string => !!c))])
const iciLieux = computed(() => [...new Set((periode.value ? dedans.value : la.value ? [la.value] : []).map(e => e.ville || nomPays(e.pays, e.pays_nom)).filter(Boolean))].join(', '))
const dansAnnee = (p: PersonneCroisee, a: number, b: number) => p.reperes.some(r => r.genre !== 'suite' && r.debut != null && r.debut <= b && (r.fin ?? r.debut) >= a)
const cetteAnnee = computed(() => croisees.value.filter(p => dansAnnee(p, debut.value, fin.value)))
/** Les traces sur la carte : par pays, combien de personnes y étaient à ce moment-là, où qu'elles vivent aujourd'hui. */
const traces = computed(() => {
  const n: Record<string, number> = {}
  for (const p of cetteAnnee.value) for (const c of new Set(p.reperes.filter(r => r.genre !== 'suite' && r.pays && r.debut != null && r.debut <= fin.value && (r.fin ?? r.debut) >= debut.value).map(r => r.pays!))) n[c] = (n[c] ?? 0) + 1
  return n
})
/* ---- « Qui était là ? » ---- */
const liste = ref(false)
const f = reactive({ lieu: '', de: 0, a: ICI })
const lieux = computed(() => [...new Set(etapes.value.filter(e => e.ville && !e.cache).map(e => e.ville!))])
const ouvrirListe = () => { Object.assign(f, { lieu: periode.value ? '' : la.value?.ville ?? '', de: debut.value, a: fin.value }); liste.value = true }
const trouves = computed(() => passees.value.filter(p => p.reperes.some(r => (!f.lieu || r.ville === f.lieu) && (f.de === min.value && f.a === ICI ? true : r.genre !== 'suite' && r.debut != null && r.debut <= f.a && (r.fin ?? r.debut) >= f.de))))
/* ---- revoir sa vie sur la carte : une année toutes les demi-secondes ---- */
let horloge: ReturnType<typeof setInterval> | undefined
const joue = ref(false)
const arreter = () => { clearInterval(horloge); joue.value = false }
const jouer = () => {
  if (joue.value) return arreter()
  periode.value = false
  if (annee.value >= ICI) annee.value = min.value
  joue.value = true
  horloge = setInterval(() => { if (annee.value >= ICI) arreter(); else annee.value++ }, 520)
}
onBeforeUnmount(arreter)
const ouvrirPays = (c: string) => { Object.assign(f, { lieu: etapes.value.find(e => e.pays === c && e.ville && !e.cache)?.ville ?? '', de: min.value, a: ICI }); carteGrande.value = false; liste.value = true }
const carteGrande = ref(false)
/* ---- envoyer sa route : jamais une étape cachée, ni l'origine, ni le lieu où l'on vit ---- */
const envoi = ref(false)
const publiques = computed(() => [...new Set(etapes.value.filter(e => !e.cache && e.type !== 'origine' && e.type !== 'ville_residence').map(e => e.ville || e.nom).filter(Boolean))])
/* ---- la suite ---- */
const type = ref('')
const vues = computed(() => croisees.value.filter(p => !type.value || (type.value === 'amis' && p.amis_communs) || p.reperes.some(r => r.etape === type.value)))
const max = ref(6)
const mesGroupes = computed(() => groupes.value.filter(g => g.mon_etat === 'membre' && g.id))
const maxG = ref(3)
const jour = (j: typeof GRANDS_JOURS[number]) => { saisie.value = { type: 'evenement', nom: j.nom, ville: j.ville, pays: j.pays, debut: j.annee } }
const souvenir = async (j: typeof GRANDS_JOURS[number]) => { if (!compteRequis()) return; try { await appel('POST', '/route/etapes', { type: 'evenement', nom: j.nom, annee_debut: j.annee }); await lire(); dire(x('jours.note')) } catch (e) { rater(e) } }
const note = (j: typeof GRANDS_JOURS[number]) => etapes.value.some(e => e.type === 'evenement' && e.nom === j.nom)
const accorder = async (type: NomAccord) => { try { await accorderA(type); dire(x('route.accord_fait')) } catch (e) { rater(e) } }
useHead({ title: () => `${x('barre.route')} | Afroconnect` })
</script>

<template>
  <div>
    <section class="hero terre maroute"><div class="w">
      <div>
        <h1>{{ x(passees.length ? 'route.croise' : etapes.length ? 'route.dessine' : 'route.commence') }}</h1>
        <p class="chapo">{{ passees.length ? x('route.combien', { n: passees.length }, passees.length) : x('route.commencez') }}</p>
        <div class="rang s1"><button type="button" class="b or" @click="saisie = { type: REPERES.find(t => !deType(t).length) ?? 'ecole' }">{{ x('route.une_etape') }}</button><button type="button" class="b" @click="raconte = true"><MarcheAzmIcone nom="pencil" />{{ x('route.raconter') }}</button></div>
        <div class="reperes"><button v-for="t in REPERES" :key="t" type="button" :class="{ ok: deType(t).length }" @click="deType(t).length ? editer(deType(t)[0]!) : saisie = { type: t }"><span><AfroconnectIcone :nom="ICONE_ETAPE[t]" :taille="38" /><em v-if="deType(t).length !== 1">{{ deType(t).length || '+' }}</em></span><b>{{ x(`etapes.${t}`) }}</b><small>{{ deType(t)[0] ? (t === 'loisir' || t === 'evenement' ? deType(t)[0]!.nom : deType(t)[0]!.ville) : x('route.a_ajouter') }}</small></button></div>
      </div>
      <div class="temps">
        <div class="carte-route"><AfroconnectCarteRoute :etapes="etapes" :ici="iciPays" :traces="traces" @choisir="ouvrirPays" /><button type="button" class="b petit" @click="arreter(); carteGrande = true"><MarcheAzmIcone nom="maximize" />{{ x('carte.agrandir_court') }}</button></div>
        <div v-if="datees.length" class="moment-an"><div class="modes" role="group" :aria-label="x('route.mode')"><button type="button" :aria-pressed="!periode" @click="choisirMode(false)">{{ x('route.une_annee') }}</button><button type="button" :aria-pressed="periode" @click="choisirMode(true)">{{ x('route.une_periode') }}</button></div><p aria-live="polite"><strong>{{ debut === fin ? debut : `${debut} – ${fin}` }}</strong><b>{{ iciLieux || x(periode ? 'route.vide_periode' : 'route.vide_an') }}</b><span v-if="cetteAnnee.length">{{ x('route.traces', { n: cetteAnnee.length }, cetteAnnee.length) }}</span><span v-else-if="la && route?.accords.croisement">{{ x('route.sans_trace') }}</span></p><button type="button" class="b petit" @click="ouvrirListe">{{ x('route.liste') }}</button><button type="button" class="lecture" :aria-label="x(joue ? 'route.arreter' : 'route.revoir')" :title="x(joue ? 'route.arreter' : 'route.revoir')" @click="jouer"><svg viewBox="0 0 24 24" aria-hidden="true"><path :d="joue ? 'M7 5h4v14H7zM13 5h4v14h-4z' : 'M8 5l11 7-11 7z'" /></svg></button><div v-if="periode" class="duo-an"><span>{{ x('route.deux') }}</span><span class="piste-an" :style="{ '--a': `${(debut - min) / ((ICI - min) || 1) * 100}%`, '--b': `${(fin - min) / ((ICI - min) || 1) * 100}%` }"><input v-model.number="annee" type="range" :min="min" :max="ICI" :aria-label="x('route.debut')"><input v-model.number="bout" type="range" :min="min" :max="ICI" :aria-label="x('route.fin')"></span></div><label v-else>{{ x('route.glissez') }}<input v-model.number="annee" type="range" :min="min" :max="ICI" @pointerdown="arreter"></label></div>
      </div>
    </div></section>
    <div class="w">
      <div v-if="erreur" class="vide s2"><p>{{ x('commun.erreur') }}</p><button type="button" class="b" @click="lire">{{ x('commun.reessayer') }}</button></div>
      <p v-if="route?.en_pause" class="av s2"><MarcheAzmIcone nom="eye-off" /><span>{{ x('route.en_pause') }} <NuxtLink to="/retrouve-amis/donnees">{{ x('pied.donnees') }}</NuxtLink></span></p>
      <div v-if="route && etapes.length && !route.accords.croisement" class="bande s2"><AfroconnectIcone nom="bouclier" :taille="44" /><div><b>{{ x('route.privee') }}</b><br>{{ x('route.privee_t') }}</div><button type="button" class="b p" @click="accorder('croisement')">{{ x('route.accorder') }}</button></div>
      <div v-else-if="route && !route.accords.amis" class="bande s2"><AfroconnectIcone nom="bouclier" :taille="44" /><div><b>{{ x('croisees.accord') }}</b><br>{{ x('croisees.accord_t') }}</div><button type="button" class="b p" @click="accorder('amis')">{{ x('route.accorder') }}</button></div>

      <section v-if="croisees.length" class="s"><div class="tt"><h2>{{ x('avis.peut_etre') }}</h2><p>{{ x('croisees.chapo_amis') }}</p></div>
        <div class="puces"><button type="button" :aria-pressed="!type" @click="type = ''">{{ x('commun.tous') }} <em>{{ croisees.length }}</em></button><button v-for="t in TYPES_ETAPE.filter(t => croisees.some(p => p.reperes.some(r => r.etape === t)))" :key="t" type="button" :aria-pressed="type === t" @click="type = t">{{ x(`etapes.${t}`) }}</button><button v-if="croisees.some(p => p.amis_communs)" type="button" :aria-pressed="type === 'amis'" @click="type = 'amis'">{{ x('croisees.par_amis') }}</button></div>
        <div class="g g3 s1"><AfroconnectCroisee v-for="p in vues.slice(0, max)" :key="p.cle" :p="p" :groupes="mesGroupes" @change="lire" /></div>
        <p v-if="vues.length > max" class="centre s1"><button type="button" class="b" @click="max += 12">{{ x('croisees.suite', { n: vues.length - max }) }}</button></p>
      </section>
      <div class="bande s2"><AfroconnectIcone nom="silhouette" :taille="56" /><div><b>{{ x('route.manque') }}</b><br>{{ x('route.manque_t') }}</div><NuxtLink class="b p" to="/retrouve-amis/nouveau">{{ x('route.publier') }}</NuxtLink></div>

      <section class="s"><div class="tt"><h2>{{ x('barre.route') }}</h2><p>{{ x('route.minutes') }}</p><button v-if="publiques.length" type="button" class="b s1" @click="envoi = true"><MarcheAzmIcone nom="share" />{{ x('route.envoyer') }}</button></div>
        <ol class="chemin"><li v-for="(e, i) in etapes" :key="e.id" :class="{ cache: e.cache }"><span class="rondelle"><AfroconnectScene :nom="DECOR_ETAPE[e.type]" /></span><i>{{ i + 1 }}</i><small>{{ x(`etapes.${e.type}`) }}</small><b>{{ e.ville || nomPays(e.pays, e.pays_nom) || e.nom }}</b><span>{{ (e.ville || e.pays) && e.nom !== e.ville ? e.nom : '' }}</span><span>{{ annees(e.annee_debut, e.annee_fin) }}</span><em v-if="e.cache"><MarcheAzmIcone nom="lock" />{{ x('route.cache') }}</em>
          <span class="rang"><button type="button" class="l" @click="editer(e)">{{ x('commun.modifier') }}</button><button type="button" class="l" @click="cacher(e)">{{ x(e.cache ? 'route.montrer' : 'route.cacher') }}</button><button type="button" class="l" @click="aRetirer = e">{{ x('route.retirer') }}</button></span></li>
          <li class="plus"><button type="button" class="rondelle" @click="saisie = { type: 'travail' }"><MarcheAzmIcone nom="plus" /></button><b>{{ x('route.autre') }}</b><span>{{ x('route.autre_t') }}</span></li></ol>
      </section>

      <section class="s"><div class="tt cote"><div><h2>{{ x('groupes.vos') }}</h2><p>{{ x('groupes.vos_t') }}</p></div><button type="button" class="b p" @click="creer = true">{{ x('groupes.creer') }}</button></div>
        <div v-if="groupes.length" class="fiches trois3"><AfroconnectGroupe v-for="g in groupes.slice(0, maxG)" :key="g.id ?? g.cle_lieu!" :g="g" @change="lire" /></div><p v-else class="vide">{{ x('groupes.aucun') }}</p>
        <button v-if="groupes.length > maxG" type="button" class="b s1" @click="maxG = 99">{{ x('groupes.autres', { n: groupes.length - maxG }, groupes.length - maxG) }}</button></section>

      <section class="s"><div class="tt"><h2>{{ x('jours.titre') }}</h2><p>{{ x('jours.chapo') }}</p></div>
        <div class="fiches trois3"><article v-for="j in GRANDS_JOURS" :key="j.cle" class="lic"><AfroconnectScene :nom="j.decor" /><div class="co"><b>{{ x(`jours.${j.cle}`) }}</b><small>{{ x(`jours.${j.cle}_d`) }}</small><span>{{ x(`jours.${j.cle}_t`) }}</span><span v-if="note(j)" class="jeton n2"><MarcheAzmIcone nom="check" />{{ x('jours.note') }}</span><span v-else class="rang"><button type="button" class="b petit" @click="jour(j)">{{ x('fiche.jy_etais') }}</button><button type="button" class="b petit" @click="souvenir(j)">{{ x('jours.souviens') }}</button></span></div></article></div></section>

      <section class="c pale s g g73"><h2>{{ x('route.a_vous') }}</h2><ul class="gar"><li v-for="i in 3" :key="i"><MarcheAzmIcone nom="check" />{{ x(`route.v${i}`) }}</li></ul></section>
    </div>

    <AfroconnectEtape v-if="saisie && route" :key="saisie.id ?? saisie.type + (saisie.nom ?? '')" v-model="ouverte" :depart="saisie" :accords="route.accords" @fait="lire" />
    <AfroconnectPhrase v-if="raconte && route" v-model="raconte" :accord="route.accords.croisement" @fait="lire" @questions="raconte = false; saisie = { type: 'naissance' }" />
    <AfricansModalePartage v-if="envoi" :is-open="envoi" :titre="x('route.envoyer')" sans-mur url="/retrouve-amis/route" :texte-partage="`${x('route.peut_etre')} ${publiques.join(', ')}`" @close="envoi = false">{{ x('route.peut_etre') }} {{ publiques.join(', ') }}</AfricansModalePartage>
    <AfroconnectFenetre v-if="carteGrande" v-model="carteGrande" :titre="x('barre.route')" large><AfroconnectCarteRoute zoom :etapes="etapes" :ici="iciPays" :traces="traces" @choisir="ouvrirPays" /></AfroconnectFenetre>
    <AfroconnectCreerGroupe v-if="creer" v-model="creer" />
    <AfroconnectFenetre v-model="retire" :titre="x('route.retirer_q')"><div class="rang"><button type="button" class="b p" @click="retirer">{{ x('route.retirer') }}</button><button type="button" class="b" @click="aRetirer = null">{{ x('commun.annuler') }}</button></div></AfroconnectFenetre>
    <AfroconnectFenetre v-model="liste" :titre="x('route.qui')" large>
      <p role="status">{{ x('route.trouves', { n: trouves.length }, trouves.length) }}</p>
      <div class="puces s1"><button type="button" :aria-pressed="!f.lieu" @click="f.lieu = ''">{{ x('route.tous_lieux') }}</button><button v-for="v in lieux" :key="v" type="button" :aria-pressed="f.lieu === v" @click="f.lieu = v">{{ v }}</button></div>
      <div class="rang s1"><label v-for="k in (['de', 'a'] as const)" :key="k" class="ch">{{ x(`groupes.${k}`) }}<select v-model.number="f[k]"><option v-for="n in ICI - min + 1" :key="n" :value="min + n - 1">{{ min + n - 1 }}</option></select></label><button type="button" class="b" @click="f.de = min; f.a = ICI">{{ x('route.toutes_annees') }}</button></div>
      <div v-if="trouves.length" class="g g2 s1"><AfroconnectCroisee v-for="p in trouves" :key="p.cle" :p="p" :groupes="mesGroupes" @change="lire" /></div><p v-else class="vide s1">{{ x('route.elargir') }}</p>
    </AfroconnectFenetre>
  </div>
</template>
