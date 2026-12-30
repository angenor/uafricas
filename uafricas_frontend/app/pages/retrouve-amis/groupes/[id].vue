<script setup lang="ts">
/** Un groupe d'échange : la discussion pour les membres, l'enseigne pour les autres. */
definePageMeta({ layout: 'afroconnect', middleware: 'auth' })
interface Message { id: string, prenom: string | null, photo_url: string | null, contenu: string, a_moi: boolean, created_at: string }
interface Membre { prenom: string, photo_url: string | null, pays: string | null, pays_nom: string | null, moi: boolean }
const { x, appel, rater, dire, nomPays, annees, messageErreur } = useAfroconnect()
const { formaterDateCourte } = useFormatLocale()
const { listerAmis } = useAmis()
const id = String(useRoute().params.id)
const g = ref<GroupeAfc | null>(null)
const membres = ref<Membre[]>([])
const messages = ref<Message[]>([])
const perdu = ref(false)
const fil = ref<HTMLElement | null>(null)
const dedans = computed(() => g.value?.mon_etat === 'membre')
const descendre = () => nextTick(() => { if (fil.value) fil.value.scrollTop = fil.value.scrollHeight })
const lireMessages = async () => { const n = messages.value.length; messages.value = await appel<Message[]>('GET', `/groupes/${id}/messages`).catch(() => messages.value); if (messages.value.length !== n) descendre() }
const lire = async () => {
  try { const r = await appel<{ groupe: GroupeAfc, membres: Membre[] }>('GET', `/groupes/${id}`); g.value = r.groupe; membres.value = r.membres; if (dedans.value) await lireMessages() }
  catch { perdu.value = true }
}
/* Le flux temps réel de la messagerie dit seulement « relire ». */
const nouveau = useState<string | null>('afroconnect:groupe', () => null)
watch(nouveau, (v) => { if (v?.startsWith(id) && dedans.value) lireMessages() })
let minuterie: ReturnType<typeof setInterval> | undefined
onMounted(() => { lire(); minuterie = setInterval(() => { if (dedans.value && !document.hidden) lireMessages() }, 30_000) })
onBeforeUnmount(() => clearInterval(minuterie))
const texte = ref('')
const erreur = ref('')
const enCours = ref(false)
const envoyer = async () => {
  if (!texte.value.trim() || enCours.value) return
  enCours.value = true
  erreur.value = ''
  try { await appel('POST', `/groupes/${id}/messages`, { contenu: texte.value }); texte.value = ''; await lireMessages() }
  catch (e) { erreur.value = messageErreur(e) }
  finally { enCours.value = false }
}
const agir = async (f: () => Promise<unknown>, mot: string) => { try { await f(); await lire(); dire(x(mot)) } catch (e) { rater(e) } }
const rejoindre = () => agir(() => appel('POST', `/groupes/${id}/rejoindre`), g.value?.entree === 'accord' ? 'groupes.demande' : 'groupes.bienvenue')
const quitte = ref(false)
const quitter = async () => { quitte.value = false; try { await appel('POST', `/groupes/${id}/quitter`); await navigateTo('/retrouve-amis/route') } catch (e) { rater(e) } }
const vue = ref<'carte' | 'liste'>('carte')
const comptes = computed(() => membres.value.reduce<Record<string, number>>((c, m) => { if (m.pays) c[m.pays] = (c[m.pays] ?? 0) + 1; return c }, {}))
const teinte = (n: number) => (n > 3 ? '#A74916' : n ? '#FFC24B' : '#F3E1D3')
const invite = ref(false)
const amis = ref<Awaited<ReturnType<typeof listerAmis>>>([])
const ouvrirInvite = async () => { invite.value = true; amis.value = await listerAmis() }
const inviter = async (ami: string) => { try { await appel('POST', `/groupes/${id}/inviter`, { ami_id: ami }); amis.value = amis.value.filter(a => a.utilisateur.id !== ami); dire(x('croisees.invitee')) } catch (e) { rater(e) } }
useHead({ title: () => `${g.value?.nom ?? x('groupes.vos')} | Afroconnect` })
</script>

<template>
  <div>
    <div v-if="perdu" class="w s"><div class="vide"><h1>{{ x('groupes.absent') }}</h1><NuxtLink class="b p" to="/retrouve-amis/route">{{ x('barre.route') }}</NuxtLink></div></div>
    <p v-else-if="!g" class="w s2 nt" role="status">{{ x('commun.chargement') }}</p>
    <template v-else>
      <section class="hero creme enseigne"><div class="w"><AfroconnectScene :nom="g.cle_lieu ? 'palabre' : DECOR_ETAPE[g.type_lieu]" /><div>
        <small>{{ g.cle_lieu ? x('groupes.du_lieu') : g.est_createur ? x('groupes.le_votre') : g.createur ? x('groupes.cree_par', { nom: g.createur }) : '' }}</small><h1>{{ g.nom }}</h1>
        <p>{{ [g.ville !== g.nom ? g.ville : '', nomPays(g.pays_code)].filter(Boolean).join(', ') }}. {{ annees(g.annee_debut, g.annee_fin) || x('groupes.epoques') }}.</p>
        <p class="rang"><span class="tetes"><AfroconnectTete v-for="(m, i) in membres.slice(0, 5)" :key="i" :prenom="m.prenom" :photo="m.photo_url" :taille="40" /></span>{{ x('groupes.membres', { n: g.membres }, g.membres) }}</p>
        <div class="rang s1"><template v-if="dedans"><button type="button" class="b p" @click="ouvrirInvite">{{ x('croisees.inviter') }}</button><button type="button" class="l" @click="quitte = true">{{ x('groupes.quitter') }}</button></template><span v-else-if="g.mon_etat === 'demande'" class="jeton">{{ x('groupes.attend') }}</span><button v-else type="button" class="b p" @click="rejoindre">{{ x('groupes.rejoindre') }}</button></div>
      </div></div></section>
      <div class="w s2 g g73">
        <section class="c"><h2>{{ x('groupes.discussion') }}</h2>
          <p v-if="!dedans" class="nt">{{ x('groupes.lire') }}</p>
          <template v-else>
            <div ref="fil" class="fil" aria-live="polite" tabindex="0" :aria-label="x('groupes.discussion')"><p v-if="!messages.length" class="nt">{{ x('groupes.rien') }}</p>
              <article v-for="m in messages" :key="m.id" :class="{ moi: m.a_moi }"><AfroconnectTete v-if="!m.a_moi" :prenom="m.prenom" :photo="m.photo_url" :taille="36" /><div><small>{{ m.a_moi ? x('groupes.vous') : m.prenom }}, {{ formaterDateCourte(m.created_at) }}</small><p>{{ m.contenu }}</p><button v-if="m.a_moi" type="button" class="l" @click="agir(() => appel('DELETE', `/groupes/messages/${m.id}`), 'groupes.efface')">{{ x('commun.supprimer') }}</button><button v-else type="button" class="l" @click="agir(() => appel('POST', `/groupes/messages/${m.id}/signaler`), 'fiche.signale')">{{ x('fiche.signaler') }}</button></div></article></div>
            <div v-if="messages.length < 4" class="puces s1" role="group" :aria-label="x('groupes.lancer')"><button v-for="q in [x(`etapes.${g.cle_lieu ? 'naissance' : g.type_lieu}_l`), x('groupes.q1'), x('groupes.q2')]" :key="q" type="button" @click="texte = q">{{ q }}</button></div>
            <form class="ecrire s1" @submit.prevent="envoyer"><textarea v-model="texte" rows="2" maxlength="300" :aria-label="x('groupes.message')" :placeholder="x('groupes.ecrire')" /><div class="rang"><AfroconnectDictee v-model="texte" :max="300" /><button class="b p fin" :disabled="!texte.trim() || enCours">{{ x('commun.envoyer') }}</button></div></form>
            <p v-if="erreur" class="er" role="alert">{{ erreur }}</p>
          </template></section>
        <aside class="form"><section v-if="dedans" class="c"><h2>{{ x('groupes.ou') }}</h2><div class="puces"><button v-for="v in (['carte', 'liste'] as const)" :key="v" type="button" :aria-pressed="vue === v" @click="vue = v">{{ x(`groupes.${v}`) }}</button></div>
          <ClientOnly v-if="vue === 'carte'"><CommonCarteAfriqueValeurs :comptes="comptes" :selected-iso="null" :couleur="teinte" :est-cliquable="() => false" /></ClientOnly><p v-if="vue === 'carte'" class="nt">{{ x('groupes.ailleurs') }}</p>
          <ul v-else class="lg s1"><li v-for="(m, i) in membres" :key="i"><AfroconnectTete :prenom="m.prenom" :photo="m.photo_url" :taille="40" /><span><b>{{ m.moi ? x('groupes.vous') : m.prenom }}</b><small>{{ nomPays(m.pays, m.pays_nom) }}</small></span></li></ul></section>
          <section class="c pale"><h2>{{ x('groupes.bien') }}</h2><p>{{ x('groupes.bien_t') }}</p><p class="s1">{{ x('groupes.sans_numero') }}</p></section></aside>
      </div>
      <AfroconnectFenetre v-model="quitte" :titre="x('groupes.quitter_q')"><p>{{ x('groupes.quitter_t') }}</p><div class="rang s1"><button type="button" class="b p" @click="quitter">{{ x('groupes.quitter') }}</button><button type="button" class="b" @click="quitte = false">{{ x('commun.annuler') }}</button></div></AfroconnectFenetre>
      <AfroconnectFenetre v-model="invite" :titre="x('groupes.inviter')"><ul v-if="amis.length" class="lg"><li v-for="a in amis" :key="a.utilisateur.id"><AfroconnectTete :prenom="a.utilisateur.prenom" :photo="a.utilisateur.photoUrl" :taille="40" /><span><b>{{ a.utilisateur.prenom }} {{ a.utilisateur.nom }}</b></span><button type="button" class="b petit fin" @click="inviter(a.utilisateur.id)">{{ x('croisees.inviter') }}</button></li></ul><p v-else class="vide">{{ x('taguer.sans_ami') }}</p></AfroconnectFenetre>
    </template>
  </div>
</template>
