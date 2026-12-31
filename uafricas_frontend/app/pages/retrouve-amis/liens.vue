<script setup lang="ts">
import type { DemandeEnvoyeeAPI, DemandeRecueAPI } from '~/composables/useAmis'

/**
 * Vos liens : les demandes d'amitié, les groupes et les alertes. La messagerie
 * et l'amitié sont celles d'AfricanS : ici, on les lit et on y répond.
 */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
const { x, appel, rater, dire, ecrireA, nomPays, lienAvis } = useAfroconnect()
const { formaterDateCourte } = useFormatLocale()
const amities = useAmis()
const messagerie = useMessagerie()
const { conversations, nonLusTotal } = messagerie
type Onglet = 'recues' | 'amis' | 'envoyees' | 'signaux'
const ONGLETS: Array<{ cle: Onglet, icone: string, animal: string }> = [
  { cle: 'recues', icone: 'recues', animal: 'bravo' }, { cle: 'amis', icone: 'liens-amis', animal: 'tendresse' },
  { cle: 'envoyees', icone: 'envoyees', animal: 'force' }, { cle: 'signaux', icone: 'signaux', animal: 'force' },
]
const onglet = ref<Onglet>('recues')
const recues = ref<DemandeRecueAPI[]>([])
const envoyees = ref<DemandeEnvoyeeAPI[]>([])
const amis = ref<Awaited<ReturnType<typeof amities.listerAmis>>>([])
const liens = ref<LiensAfc | null>(null)
const pret = ref(false)
const lire = async () => {
  const [r, e, a, l] = await Promise.all([amities.listerDemandesRecues(), amities.listerDemandesEnvoyees(), amities.listerAmis(), appel<LiensAfc>('GET', '/liens').catch(() => null), messagerie.listerConversations()])
  recues.value = r; envoyees.value = e; amis.value = a; liens.value = l ?? liens.value; pret.value = true
}
onMounted(lire)
const groupes = computed(() => liens.value?.groupes ?? [])
const signaux = computed(() => liens.value?.signaux ?? [])
const n = computed<Record<Onglet, number>>(() => ({ recues: recues.value.length + groupes.value.length, amis: amis.value.length, envoyees: envoyees.value.length, signaux: signaux.value.filter(s => s.nouveau).length }))
const attend = computed(() => recues.value[0]?.demandeur.prenom ?? groupes.value[0]?.prenom ?? '')
const titre = computed(() => (attend.value ? x('vosliens.attend', { nom: attend.value }) : amis.value.length ? x('vosliens.grandit') : x('barre.liens')))
/** La constellation : vous au centre, douze amis autour au plus. */
const etoiles = computed(() => amis.value.slice(0, 12).map((a, i, l) => ({ ...a.utilisateur, gx: 50 + 40 * Math.cos((i / l.length) * 2 * Math.PI - Math.PI / 2), gy: 50 + 40 * Math.sin((i / l.length) * 2 * Math.PI - Math.PI / 2) })))
const enCours = ref(false)
const agir = async (f: () => Promise<unknown>, mot?: string) => {
  if (enCours.value) return
  enCours.value = true
  try { const r = await f(); if (r === false) dire(x('commun.erreur'), true); else if (mot) dire(mot); await lire() }
  catch (e) { rater(e) }
  finally { enCours.value = false }
}
const accepter = (d: DemandeRecueAPI) => agir(() => amities.accepterDemande(d.demande_id), x('vosliens.acceptee', { nom: d.demandeur.prenom }))
const refuser = (d: DemandeRecueAPI) => agir(() => amities.refuserDemande(d.demande_id))
const groupe = (g: GroupeEnAttente, oui: boolean) => agir(async () => {
  if (g.genre === 'demande') return appel('POST', `/groupes/${g.groupe_id}/decider`, { membre_id: g.membre_id, accepter: oui })
  await appel('POST', `/groupes/${g.groupe_id}/${oui ? 'rejoindre' : 'quitter'}`)
  if (oui) await navigateTo(`/retrouve-amis/groupes/${g.groupe_id}`)
})
const lireSignaux = () => agir(() => appel('PATCH', '/signaux/lire'))
/* ---- la messagerie ---- */
const conv = computed(() => conversations.value.filter(c => c.non_lus > 0).slice(0, 3))
const ouvrir = (c: typeof conversations.value[number]) => ecrireA({ id: c.ami.id, prenom: c.ami.prenom, nom: c.ami.nom, photo_url: c.ami.photoUrl })
/* ---- les alertes ---- */
const rythme = (r: LiensAfc['rythme']) => agir(() => appel('PUT', '/alertes/rythme', { rythme: r }))
const ajoute = ref(false)
const f = reactive({ mots: '', pays: '' })
const erreur = ref('')
const { messageErreur } = useAfroconnect()
const alerter = async () => {
  erreur.value = ''
  try { liens.value = await appel<LiensAfc>('POST', '/alertes', { genre: 'lieu', mots: f.mots, pays: f.pays, lien: '' }); ajoute.value = false; f.mots = ''; dire(x('vosliens.alerte_faite')) }
  catch (e) { erreur.value = messageErreur(e) }
}
useHead({ title: () => `${x('barre.liens')} | Afroconnect` })
</script>

<template>
  <div>
    <section class="hero nuit liens"><div class="w">
      <div><h1>{{ titre }}</h1><p class="chapo">{{ x('vosliens.chapo') }}</p>
        <div class="quatre" role="group" :aria-label="x('barre.liens')"><button v-for="o in ONGLETS" :key="o.cle" type="button" :aria-pressed="onglet === o.cle" @click="onglet = o.cle"><AfroconnectIcone :nom="o.icone" :taille="34" /><strong>{{ n[o.cle] }}</strong><span>{{ x(`vosliens.${o.cle}`) }}</span></button></div></div>
      <div v-if="etoiles.length" class="etoiles" aria-hidden="true">
        <svg viewBox="0 0 100 100"><line v-for="e in etoiles" :key="e.id" x1="50" y1="50" :x2="e.gx" :y2="e.gy" /></svg>
        <span class="soi">{{ x('groupes.vous') }}</span>
        <span v-for="e in etoiles" :key="e.id" :style="{ left: `${e.gx}%`, top: `${e.gy}%` }"><AfroconnectTete :prenom="e.prenom" :photo="e.photoUrl" :taille="52" /><b>{{ e.prenom }}</b></span>
      </div>
    </div></section>
    <div class="w">
      <ClientOnly><section class="bande s2"><AfroconnectIcone nom="recues" :taille="48" /><div><b>{{ x('vosliens.messagerie') }}</b><br>{{ nonLusTotal ? x('vosliens.nouveautes', { n: nonLusTotal }, nonLusTotal) : x('vosliens.rien_lire') }}</div>
        <button v-for="c in conv" :key="c.conversation_id" type="button" class="b" @click="ouvrir(c)"><AfroconnectTete :prenom="c.ami.prenom" :photo="c.ami.photoUrl" :taille="28" />{{ c.ami.prenom }} <em class="pt">{{ c.non_lus }}</em></button></section></ClientOnly>

      <section class="s" aria-live="polite">
        <div class="tt cote"><h2>{{ x(`vosliens.${onglet}`) }}</h2><button v-if="onglet === 'signaux' && n.signaux" type="button" class="l" @click="lireSignaux">{{ x('vosliens.tout_lu') }}</button></div>
        <p v-if="!pret" class="nt">{{ x('commun.chargement') }}</p>
        <template v-else>
          <div v-if="onglet === 'recues' && n.recues" class="g g3">
            <article v-for="d in recues" :key="d.demande_id" class="c demande"><AfroconnectTete :prenom="d.demandeur.prenom" :photo="d.demandeur.photoUrl" :taille="72" /><h3><NuxtLink class="etire" :to="`/profil/${d.demandeur.id}`">{{ d.demandeur.prenom }} {{ d.demandeur.nom }}</NuxtLink></h3><p>{{ x('vosliens.demande_ami') }}</p><small>{{ formaterDateCourte(d.created_at) }}</small><div class="rang"><button type="button" class="b p" :disabled="enCours" @click="accepter(d)">{{ x('commun.accepter') }}</button><button type="button" class="b" :disabled="enCours" @click="refuser(d)">{{ x('vosliens.refuser') }}</button></div></article>
            <article v-for="g in groupes" :key="g.groupe_id + g.genre + g.membre_id" class="c demande"><AfroconnectTete :prenom="g.prenom" :photo="g.photo_url" :taille="72" /><h3><NuxtLink class="etire" :to="`/retrouve-amis/groupes/${g.groupe_id}`">{{ g.groupe }}</NuxtLink></h3><p>{{ x(`vosliens.${g.genre}`, { nom: g.prenom ?? '' }) }}</p><small>{{ formaterDateCourte(g.created_at) }}</small><div class="rang"><button type="button" class="b p" :disabled="enCours" @click="groupe(g, true)">{{ x(g.genre === 'invitation' ? 'groupes.rejoindre' : 'commun.accepter') }}</button><button type="button" class="b" :disabled="enCours" @click="groupe(g, false)">{{ x('vosliens.refuser') }}</button></div></article>
          </div>
          <ul v-else-if="onglet === 'amis' && amis.length" class="c lg"><li v-for="a in amis" :key="a.utilisateur.id"><AfroconnectTete :prenom="a.utilisateur.prenom" :photo="a.utilisateur.photoUrl" /><span><b><NuxtLink class="etire" :to="`/profil/${a.utilisateur.id}`">{{ a.utilisateur.prenom }} {{ a.utilisateur.nom }}</NuxtLink></b><small>{{ x('vosliens.depuis', { date: formaterDateCourte(a.ami_depuis) }) }}</small></span><button type="button" class="b petit fin" @click="ecrireA({ id: a.utilisateur.id, prenom: a.utilisateur.prenom, nom: a.utilisateur.nom, photo_url: a.utilisateur.photoUrl })">{{ x('commun.ecrire') }}</button></li></ul>
          <ul v-else-if="onglet === 'envoyees' && envoyees.length" class="c lg"><li v-for="d in envoyees" :key="d.demande_id"><AfroconnectTete :prenom="d.destinataire.prenom" :photo="d.destinataire.photoUrl" /><span><b>{{ d.destinataire.prenom }}</b><small>{{ x('vosliens.envoyee_le', { date: formaterDateCourte(d.created_at) }) }}</small></span><button type="button" class="l fin" @click="agir(() => amities.annulerDemande(d.demande_id))">{{ x('commun.annuler') }}</button></li></ul>
          <ul v-else-if="onglet === 'signaux' && signaux.length" class="c lg"><li v-for="s in signaux" :key="s.id"><AfroconnectIcone :nom="s.genre === 'avis' ? 'silhouette' : 'lieu'" :taille="40" /><span><b>{{ x(s.genre === 'avis' ? 'vosliens.signal_avis' : 'vosliens.signal_lieu', { nom: s.nom, lieu: s.lieu }) }}</b><small>{{ formaterDateCourte(s.created_at) }}</small></span><em v-if="s.nouveau" class="jeton n1">{{ x('vosliens.nouveau') }}</em><NuxtLink class="b petit fin" :to="s.slug ? lienAvis({ slug: s.slug }) : '/retrouve-amis/route'">{{ x('groupes.voir') }}</NuxtLink></li></ul>
          <div v-else class="vide"><FilAnimal :nom="ONGLETS.find(o => o.cle === onglet)!.animal" :taille="72" /><h3>{{ x(`vosliens.v_${onglet}`) }}</h3><p>{{ x(`vosliens.v_${onglet}_t`) }}</p><NuxtLink v-if="onglet !== 'signaux'" class="b p" :to="onglet === 'envoyees' ? '/retrouve-amis/rechercher' : '/retrouve-amis/route'">{{ x(onglet === 'envoyees' ? 'vosliens.trouver' : 'vosliens.croises') }}</NuxtLink></div>
        </template>
      </section>

      <section v-if="liens" class="s"><div class="tt cote"><div><h2>{{ x('vosliens.alertes') }}</h2><p>{{ x('vosliens.alertes_t') }}</p></div>
        <div class="puces" role="group" :aria-label="x('vosliens.rythme')"><button v-for="r in (['aussitot', 'semaine'] as const)" :key="r" type="button" :aria-pressed="liens.rythme === r" @click="rythme(r)">{{ x(`vosliens.${r}`) }}</button></div></div>
        <ul class="alertes"><li v-for="a in liens.alertes" :key="a.id"><AfroconnectIcone :nom="a.genre === 'avis' ? 'avis' : 'lieu'" :taille="36" /><b>{{ [a.lien ? x(`liens.${a.lien}`) : '', a.mots].filter(Boolean).join(', ') || nomPays(a.pays_code) || x('vosliens.tout_avis') }}</b><small v-if="a.mots || a.lien">{{ nomPays(a.pays_code) }}</small><button type="button" class="l" @click="agir(() => appel('DELETE', `/alertes/${a.id}`), x('vosliens.alerte_otee'))">{{ x('route.retirer') }}</button></li>
          <li class="plus"><button type="button" @click="ajoute = true"><MarcheAzmIcone nom="plus" />{{ x('vosliens.ajouter_lieu') }}</button></li></ul></section>
    </div>
    <AfroconnectFenetre v-model="ajoute" :titre="x('vosliens.ajouter_lieu')"><form class="form" novalidate @submit.prevent="alerter">
      <label class="ch">{{ x('vosliens.quel_lieu') }}<input v-model="f.mots" maxlength="60" :placeholder="x('annoncer.ex_lieu')"></label><AfroconnectChoixPays v-model="f.pays" :libelle="x('annoncer.pays')" />
      <p v-if="erreur" class="er" role="alert">{{ erreur }}</p><button class="b p">{{ x('avis.me_prevenir') }}</button></form></AfroconnectFenetre>
  </div>
</template>
