<script setup lang="ts">
/** « Mes annonces » : les avis du membre, les pistes reçues (lues par lui seul) et leur fin. */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
const { x, appel, dire, rater, ouQuand, nomLien, lienAvis, ecrireA } = useAfroconnect()
const { formaterDateCourte } = useFormatLocale()
const { data: avis, status, refresh, error } = useAsyncData<MonAvis[]>('afc-miens', () => appel('GET', '/avis'), { default: () => [], server: false })
const annoncer = useState('afc_annoncer', () => false)
const brouillon = useState<BrouillonAvis | null>('afc_brouillon', () => null)
const ouvert = ref('')
const pistes = ref<PisteAvis[] | null>(null)
const lire = async (a: MonAvis) => {
  if (ouvert.value === a.id) { ouvert.value = ''; return }
  ouvert.value = a.id
  pistes.value = null
  try { pistes.value = await appel('GET', `/avis/${a.id}/pistes`); a.pistes_non_lues = 0 }
  catch (e) { rater(e); ouvert.value = '' }
}
const agir = async (f: () => Promise<unknown>, mot: string) => { try { await f(); await refresh(); dire(x(mot)) } catch (e) { rater(e) } }
const ecrire = async (p: PisteAvis) => {
  try { const r = await appel<{ membre_id: string }>('POST', `/pistes/${p.id}/ecrire`); ecrireA({ id: r.membre_id, prenom: p.prenom, photo_url: p.photo_url }) }
  catch (e) { rater(e) }
}
const corriger = (a: MonAvis) => {
  brouillon.value = { nature: a.nature, id: a.id, titre: a.nature === 'recherche' ? '' : a.nom, prenom: a.prenom_prive ?? '', nom: a.nature === 'recherche' ? a.nom_prive : '', surnom: a.surnom ?? '', lien: a.lien, decor: a.decor ?? '', portrait: a.portrait ?? undefined, lieu: a.lieu ?? '', ville: a.ville ?? '', pays: a.pays?.code ?? '', annee_debut: a.annee_debut, annee_fin: a.annee_fin, mots: a.mots ?? '', comment: a.comment ?? '', detail: a.detail ?? '', question: a.question ?? '', anonyme: a.anonyme }
  navigateTo('/retrouve-amis/nouveau')
}
const question = ref<{ a: MonAvis, fin: boolean } | null>(null)
const demande = computed({ get: () => !!question.value, set: (v) => { if (!v) question.value = null } })
const trancher = async () => {
  const q = question.value
  question.value = null
  if (q) await agir(() => (q.fin ? appel('PATCH', `/avis/${q.a.id}/cloturer`) : appel('DELETE', `/avis/${q.a.id}`)), q.fin ? 'miens.referme' : 'miens.supprime')
}
const etat = (a: MonAvis) => (a.etat !== 'actif' ? a.etat : a.en_pause ? 'pause' : a.en_veille ? 'veille' : 'actif')
useHead({ title: () => `${x('pied.annonces')} | Afroconnect` })
</script>

<template>
  <div class="w s2">
    <div class="tt cote"><div><h1>{{ x('pied.annonces') }}</h1><p>{{ x('miens.chapo') }}</p></div><button type="button" class="b p" @click="annoncer = true">{{ x('barre.annoncer') }}</button></div>
    <p v-if="['idle', 'pending'].includes(status) && !avis.length" class="nt" role="status">{{ x('commun.chargement') }}</p>
    <div v-else-if="error" class="vide"><p>{{ x('commun.erreur') }}</p><button type="button" class="b" @click="refresh()">{{ x('commun.reessayer') }}</button></div>
    <div v-else-if="!avis.length" class="vide"><h2>{{ x('miens.vide') }}</h2><p>{{ x('miens.vide_t') }}</p></div>
    <article v-for="a in avis" :key="a.id" class="c mien">
      <AfroconnectVisage :avis="a" muet class="moyen" />
      <div>
        <p><span class="jeton" :class="{ n2: etat(a) === 'actif', n1: etat(a) !== 'actif' }">{{ x(`miens.e_${etat(a)}`) }}</span> <span class="nt">{{ nomLien(a.lien) }}</span></p>
        <h2><NuxtLink :to="lienAvis(a)">{{ a.nom }}</NuxtLink></h2><p>{{ [a.lieu, ouQuand(a)].filter(Boolean).join(', ') }}</p>
        <p v-if="etat(a) === 'veille' || etat(a) === 'pause'" class="av s1"><MarcheAzmIcone nom="clock" /><span>{{ x(`miens.${etat(a)}_t`) }} <button v-if="etat(a) === 'veille'" type="button" class="l" @click="agir(() => appel('PATCH', `/avis/${a.id}/nouvelles`), 'miens.relance')">{{ x('miens.toujours') }}</button><NuxtLink v-else class="l" to="/retrouve-amis/donnees">{{ x('pied.donnees') }}</NuxtLink></span></p>
        <div class="rang s1">
          <button type="button" class="b" :aria-expanded="ouvert === a.id" @click="lire(a)">{{ x('miens.pistes', { n: a.pistes }, a.pistes) }}<em v-if="a.pistes_non_lues" class="pt">{{ a.pistes_non_lues }}</em></button>
          <NuxtLink v-if="a.rapprochements" class="b" to="/retrouve-amis/correspondances">{{ x('miens.rapproches', { n: a.rapprochements }, a.rapprochements) }}</NuxtLink>
          <button v-if="a.etat === 'actif'" type="button" class="l" @click="corriger(a)">{{ x('commun.modifier') }}</button>
          <button v-if="a.etat === 'actif'" type="button" class="l" @click="question = { a, fin: true }">{{ x('miens.retrouvee') }}</button>
          <button type="button" class="l" @click="question = { a, fin: false }">{{ x('commun.supprimer') }}</button>
        </div>
        <div v-if="ouvert === a.id" class="s1">
          <p v-if="!pistes" class="nt" role="status">{{ x('commun.chargement') }}</p><p v-else-if="!pistes.length" class="nt">{{ x('miens.sans_piste') }}</p>
          <ul v-else class="lg"><li v-for="p in pistes" :key="p.id"><AfroconnectTete :prenom="p.prenom" :photo="p.photo_url" /><div><b>{{ p.prenom }}</b> : {{ x(`miens.r_${p.type_reponse}`) }}<template v-if="p.precision">, {{ x(`repondre.c_${p.precision}`) }}</template><p v-if="p.message">{{ x('commun.cite', { texte: p.message }) }}</p><small>{{ formaterDateCourte(p.created_at) }}</small></div>
            <NuxtLink v-if="p.correspondance_id" class="b petit fin" :to="`/retrouve-amis/correspondances/${p.correspondance_id}`">{{ x('miens.repondre') }}</NuxtLink><button v-else type="button" class="b petit fin" @click="ecrire(p)">{{ x('commun.ecrire') }}</button></li></ul>
          <p class="nt">{{ x('miens.prive') }}</p>
        </div>
      </div>
    </article>
    <AfroconnectFenetre v-model="demande" :titre="x(question?.fin ? 'miens.fin_q' : 'miens.supprimer_q')"><p>{{ x(question?.fin ? 'miens.fin_t' : 'miens.supprimer_t') }}</p><div class="rang s1"><button type="button" class="b p" @click="trancher">{{ x(question?.fin ? 'miens.retrouvee' : 'commun.supprimer') }}</button><button type="button" class="b" @click="question = null">{{ x('commun.annuler') }}</button></div></AfroconnectFenetre>
  </div>
</template>
