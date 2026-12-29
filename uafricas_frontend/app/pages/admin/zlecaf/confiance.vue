<script setup lang="ts">
/**
 * AfroZmarket, « Confiance » (migration 120) : comptes suspendus par cinq
 * signalements, vérificateurs agréés, seconds contrôles, données à relire,
 * opérateurs de paiement, questions du desk, alertes du relevé hebdomadaire.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Confiance AfroZmarket, Admin' })

interface Membre { id: string, nom: string, niveau: number, depuis: string }
interface Tableau {
  comptes: Array<Membre & { courriel: string, etat: string, suspendu_le: string, reponse: string | null, annonces: number, signalements: Record<string, number> }>
  verificateurs: Array<{ id: string, genre: string, organisme: string, pays: string, nom: string, courriel: string, depuis: string, dossiers: number }>
  seconds: Array<{ id: string, numero: string, nom: string, type: string, pays: string, piece: string, quatre: string, mode: string, signe_le: string, organisme: string }>
  operateurs: Array<{ id: string, nom: string, genre: string, pays: string[], nb_pays: number | null, source: string, valides: Record<string, string> }>
  donnees: Array<{ id: string, genre: string, texte: string, source: string, filiere: string | null, de: string | null, vers: string | null, le: string, etat: string, auteur: string, voix: number }>
  desk: Array<{ id: string, texte: string, prive: boolean, le: string, auteur: Membre }>
  alertes: Array<{ id: string, texte: string, le: string }>
  sms: boolean
}
const { adminFetch } = useAdmin()
const route = useRoute()
const router = useRouter()
const nomTerritoire = useNomTerritoire()
const { t: tr } = useI18n()

const ONGLETS = [
  { v: 'comptes', l: 'Comptes suspendus' }, { v: 'verificateurs', l: 'Vérificateurs' }, { v: 'seconds', l: 'Seconds contrôles' },
  { v: 'donnees', l: 'Données' }, { v: 'desk', l: 'Desk' }, { v: 'operateurs', l: 'Opérateurs' },
] as const
type Onglet = typeof ONGLETS[number]['v']
const onglet = computed<Onglet>(() => ONGLETS.find(o => o.v === route.query.onglet)?.v ?? 'comptes')
const GENRES_TIERS: Record<string, string> = { cham: 'Chambre de commerce', mair: 'Mairie ou consulat', poli: 'Commissariat', mode: 'Modérateur AfricanS' }
const GENRES_OPERATEURS: Record<string, string> = { mob: 'Argent mobile', ban: 'Banque', lig: 'En ligne' }

const d = ref<Tableau | null>(null)
const erreur = ref('')
const succes = ref('')
const enCours = ref(false)
const message = (e: unknown) => (e as { data?: { error?: string } })?.data?.error || 'Une erreur est survenue. Réessayez.'
const charger = async () => {
  try {
    d.value = (await adminFetch<{ data: Tableau }>('/api/admin/zlecaf/marche')).data
  }
  catch (e) {
    erreur.value = message(e)
  }
}
onMounted(charger)
const agir = async (method: 'POST' | 'PUT' | 'DELETE', chemin: string, body: object, dit: string) => {
  enCours.value = true
  erreur.value = succes.value = ''
  try {
    await adminFetch(`/api/${chemin}`, { method, body })
    succes.value = dit
    await charger()
    return true
  }
  catch (e) {
    erreur.value = message(e)
    return false
  }
  finally {
    enCours.value = false
  }
}
const M = 'admin/zlecaf/marche'
const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR')

const tiers = reactive({ courriel: '', pays: '', genre: 'cham', organisme: '' })
const agreer = async () => {
  if (await agir('POST', `${M}/verificateurs`, tiers, `${tiers.organisme} peut vérifier des comptes.`)) Object.assign(tiers, { courriel: '', organisme: '' })
}
const op = reactive({ nom: '', genre: 'mob', source: '', pays: '' })
const ajouter = async () => {
  if (await agir('POST', `${M}/operateurs`, { ...op, pays: op.pays.split(/[\s,;]+/).filter(Boolean) }, `${op.nom} est ajouté, à valider pays par pays.`)) Object.assign(op, { nom: '', source: '', pays: '' })
}
/** Fenêtre unique : un motif, une réponse au desk, ou les quatre points d'un opérateur. */
const fenetre = ref<{ genre: 'refus' | 'reponse' | 'operateur', id: string, titre: string } | null>(null)
const texte = ref('')
const paysOp = ref('')
const POINTS = [['licence', 'Il a une licence dans ce pays.'], ['frais', 'Ses frais sont publiés.'], ['reclamation', 'Il traite les réclamations.'], ['rien_verse', 'Il ne verse rien à AfricanS.']] as const
const points = reactive<Record<string, boolean>>({})
const ouvrir = (genre: 'refus' | 'reponse' | 'operateur', id: string, titre: string) => {
  fenetre.value = { genre, id, titre }
  texte.value = paysOp.value = ''
  POINTS.forEach(([k]) => { points[k] = false })
}
const confirmer = async () => {
  const f = fenetre.value
  if (!f) return
  const ok = f.genre === 'refus'
    ? await agir('POST', `${M}/donnees/${f.id}`, { accepte: false, motif: texte.value }, 'Information refusée, l’auteur est prévenu.')
    : f.genre === 'reponse'
      ? await agir('POST', `zlecaf/desk/${f.id}/reponses`, { texte: texte.value }, 'Réponse envoyée.')
      : await agir('PUT', `${M}/operateurs/${f.id}/${paysOp.value.trim().toLowerCase()}`, { ...points }, 'Opérateur validé pour un an dans ce pays.')
  if (ok) fenetre.value = null
}
const nombre = (o: Onglet) => (!d.value ? 0 : o === 'verificateurs' || o === 'operateurs' ? 0 : o === 'comptes' ? d.value.comptes.filter(c => c.etat === 'suspendu').length : o === 'donnees' ? d.value.donnees.filter(x => x.etat === 'en_attente').length : d.value[o].length)
</script>

<template>
  <div>
    <AdminPageHeader titre="Confiance" sous-titre="Comptes, vérificateurs, données et opérateurs d’AfroZmarket" />
    <div v-if="succes" class="alert alert-success mb-4"><font-awesome-icon icon="circle-check" /><span>{{ succes }}</span></div>
    <div v-if="erreur && !fenetre" class="alert alert-error mb-4"><font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span></div>
    <div v-for="a in d?.alertes ?? []" :key="a.id" class="alert alert-warning mb-4"><span>{{ a.texte }} ({{ date(a.le) }})</span><button class="btn btn-sm" :disabled="enCours" @click="agir('POST', `${M}/alertes/${a.id}`, {}, 'Alerte traitée.')">C’est traité</button></div>
    <p v-if="d && !d.sms" class="mb-4 text-sm text-base-content/70">Aucune passerelle SMS n’est réglée : le téléphone est déclaré, non confirmé par un code.</p>

    <div role="tablist" class="tabs tabs-boxed mb-4 w-fit">
      <button v-for="o in ONGLETS" :key="o.v" role="tab" class="tab" :class="{ 'tab-active': onglet === o.v }" @click="router.replace({ query: { onglet: o.v } })">{{ o.l }}<span v-if="nombre(o.v)" class="badge badge-sm ml-2">{{ nombre(o.v) }}</span></button>
    </div>

    <div v-if="!d" class="flex justify-center py-12"><span v-if="!erreur" class="loading loading-spinner loading-lg" /></div>

    <template v-else-if="onglet === 'comptes'">
      <p v-if="!d.comptes.length" class="py-8 text-base-content/60">Aucun compte suspendu.</p>
      <div class="grid gap-4 lg:grid-cols-2">
        <div v-for="c in d.comptes" :key="c.id" class="card bg-base-100"><div class="card-body gap-3 p-5">
          <div class="flex items-start justify-between gap-3"><div><h3 class="text-lg font-bold"><NuxtLink :to="`/profil/${c.id}`" class="link">{{ c.nom }}</NuxtLink></h3><p class="text-sm text-base-content/70">{{ c.courriel }}</p></div><span class="badge" :class="c.etat === 'exclu' ? 'badge-error' : 'badge-warning'">{{ c.etat === 'exclu' ? 'Exclu' : 'Suspendu' }}</span></div>
          <p class="text-sm">Depuis le {{ date(c.suspendu_le) }}, {{ c.annonces }} annonce(s) masquée(s).</p>
          <p class="text-sm"><template v-for="(n, m) in c.signalements" :key="m"><span class="badge badge-outline mr-1">{{ tr(`afrozmarket.signaler.${m}`) }} : {{ n }}</span></template></p>
          <p v-if="c.reponse" class="whitespace-pre-line rounded bg-base-200 p-3 text-sm">{{ c.reponse }}</p>
          <div class="card-actions justify-end"><button class="btn btn-success btn-sm" :disabled="enCours" @click="agir('POST', `${M}/comptes/${c.id}`, { decision: 'retablir' }, `Le compte de ${c.nom} est rétabli.`)">Rétablir</button><button v-if="c.etat !== 'exclu'" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="agir('POST', `${M}/comptes/${c.id}`, { decision: 'exclure' }, `${c.nom} est exclu du marché.`)">Exclure</button></div>
        </div></div>
      </div>
    </template>

    <template v-else-if="onglet === 'verificateurs'">
      <form class="card mb-4 bg-base-100" @submit.prevent="agreer"><div class="card-body grid gap-3 p-5 md:grid-cols-5">
        <label class="form-control"><span class="label-text">Courriel du membre</span><input v-model="tiers.courriel" type="email" required class="input input-bordered w-full"></label>
        <label class="form-control"><span class="label-text">Pays (code, ex. bj)</span><input v-model="tiers.pays" required maxlength="2" class="input input-bordered w-full"></label>
        <label class="form-control"><span class="label-text">Genre</span><select v-model="tiers.genre" class="select select-bordered w-full"><option v-for="(l, k) in GENRES_TIERS" :key="k" :value="k">{{ l }}</option></select></label>
        <label class="form-control"><span class="label-text">Organisme</span><input v-model="tiers.organisme" required maxlength="120" class="input input-bordered w-full"></label>
        <button class="btn btn-primary self-end" :disabled="enCours">Agréer</button>
      </div></form>
      <p v-if="!d.verificateurs.length" class="py-8 text-base-content/60">Aucun vérificateur agréé : personne ne peut encore passer au vert.</p>
      <table v-else class="table bg-base-100"><thead><tr><th>Pays</th><th>Organisme</th><th>Membre</th><th>Depuis</th><th>Dossiers</th><th /></tr></thead><tbody>
        <tr v-for="v in d.verificateurs" :key="v.id"><td>{{ v.pays }}</td><td>{{ v.organisme }}<br><small>{{ GENRES_TIERS[v.genre] }}</small></td><td>{{ v.nom }}<br><small>{{ v.courriel }}</small></td><td>{{ date(v.depuis) }}</td><td>{{ v.dossiers }}</td><td><button class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="agir('DELETE', `${M}/verificateurs/${v.id}`, {}, `L’agrément de ${v.organisme} est retiré.`)">Retirer</button></td></tr>
      </tbody></table>
    </template>

    <template v-else-if="onglet === 'seconds'">
      <p v-if="!d.seconds.length" class="py-8 text-base-content/60">Aucun dossier en second contrôle.</p>
      <div v-for="s in d.seconds" :key="s.id" class="card mb-3 bg-base-100"><div class="card-body p-5"><h3 class="font-bold">{{ s.numero }} · {{ s.nom }}</h3><p class="text-sm">{{ nomTerritoire(s.pays) }} · signé par {{ s.organisme }} le {{ date(s.signe_le) }} · fin de la pièce : {{ s.quatre }} · {{ s.mode === 'visio' ? 'en visio' : 'en personne' }}</p><div class="card-actions justify-end"><button class="btn btn-success btn-sm" :disabled="enCours" @click="agir('POST', `${M}/seconds/${s.id}`, { conforme: true }, 'Avis noté.')">Conforme</button><button class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="agir('POST', `${M}/seconds/${s.id}`, { conforme: false }, 'Avis noté : dossier à revoir.')">À revoir</button></div></div></div>
    </template>

    <template v-else-if="onglet === 'donnees'">
      <p v-if="!d.donnees.length" class="py-8 text-base-content/60">Aucune information à relire.</p>
      <div v-for="x in d.donnees" :key="x.id" class="card mb-3 bg-base-100"><div class="card-body gap-2 p-5"><p class="text-sm text-base-content/70">{{ [tr(`afrozmarket.donnee.${x.genre}`), x.filiere, x.de, x.vers].filter(Boolean).join(' · ') }}</p><p class="whitespace-pre-line">{{ x.texte }}</p><p class="text-sm">Source : {{ x.source }} · {{ x.auteur }}, le {{ date(x.le) }}<template v-if="x.etat === 'relue'"> · relue, {{ x.voix }} confirmation(s) sur 2</template></p><div class="card-actions justify-end"><button v-if="x.etat === 'en_attente'" class="btn btn-success btn-sm" :disabled="enCours" @click="agir('POST', `${M}/donnees/${x.id}`, { accepte: true }, 'Relue : elle attend deux confirmations.')">Accepter</button><button class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="ouvrir('refus', x.id, 'Refuser cette information')">Refuser</button></div></div></div>
    </template>

    <template v-else-if="onglet === 'desk'">
      <p v-if="!d.desk.length" class="py-8 text-base-content/60">Toutes les questions ont une réponse.</p>
      <div v-for="q in d.desk" :key="q.id" class="card mb-3 bg-base-100"><div class="card-body gap-2 p-5"><p class="text-sm text-base-content/70">{{ q.auteur.nom }}, le {{ date(q.le) }} <span v-if="q.prive" class="badge badge-sm">Privé</span></p><p class="whitespace-pre-line">{{ q.texte }}</p><div class="card-actions justify-end"><button class="btn btn-primary btn-sm" @click="ouvrir('reponse', q.id, `Répondre à ${q.auteur.nom}`)">Répondre</button><button class="btn btn-ghost btn-sm" :disabled="enCours" @click="agir('POST', `${M}/masquer/question/${q.id}`, {}, 'Question masquée.')">Masquer</button></div></div></div>
    </template>

    <template v-else>
      <form class="card mb-4 bg-base-100" @submit.prevent="ajouter"><div class="card-body grid gap-3 p-5 md:grid-cols-5">
        <label class="form-control"><span class="label-text">Nom</span><input v-model="op.nom" required maxlength="40" class="input input-bordered w-full"></label>
        <label class="form-control"><span class="label-text">Genre</span><select v-model="op.genre" class="select select-bordered w-full"><option v-for="(l, k) in GENRES_OPERATEURS" :key="k" :value="k">{{ l }}</option></select></label>
        <label class="form-control"><span class="label-text">Site officiel</span><input v-model="op.source" type="url" required placeholder="https://" class="input input-bordered w-full"></label>
        <label class="form-control"><span class="label-text">Pays (codes : bj ci sn)</span><input v-model="op.pays" class="input input-bordered w-full"></label>
        <button class="btn btn-primary self-end" :disabled="enCours">Ajouter</button>
      </div></form>
      <table class="table bg-base-100"><thead><tr><th>Opérateur</th><th>Présent (relevé)</th><th>Validé</th><th /></tr></thead><tbody>
        <tr v-for="o in d.operateurs" :key="o.id"><td><a :href="o.source" target="_blank" rel="noopener" class="link">{{ o.nom }}</a><br><small>{{ GENRES_OPERATEURS[o.genre] }}</small></td><td class="text-sm">{{ o.pays.map(p => nomTerritoire(p)).join(', ') || (o.nb_pays ? `${o.nb_pays} pays` : 'Pas relevé') }}</td><td class="text-sm"><p v-for="(fin, p) in o.valides" :key="p">{{ nomTerritoire(String(p)) }}, jusqu’au {{ date(fin) }} <button class="link text-error" :disabled="enCours" @click="agir('DELETE', `${M}/operateurs/${o.id}/${p}`, {}, 'Validation retirée.')">Retirer</button></p></td><td><button class="btn btn-sm" @click="ouvrir('operateur', o.id, `Valider ${o.nom}`)">Valider dans un pays</button></td></tr>
      </tbody></table>
    </template>

    <dialog class="modal" :class="{ 'modal-open': fenetre }">
      <form v-if="fenetre" class="modal-box" @submit.prevent="confirmer">
        <h3 class="text-lg font-bold">{{ fenetre.titre }}</h3>
        <p v-if="erreur" class="mt-2 text-sm text-error">{{ erreur }}</p>
        <template v-if="fenetre.genre === 'operateur'">
          <label class="form-control mt-4"><span class="label-text mb-1">Pays (code, ex. ci)</span><input v-model="paysOp" required maxlength="2" class="input input-bordered w-full"></label>
          <label v-for="[k, l] in POINTS" :key="k" class="mt-3 flex items-center gap-3"><input v-model="points[k]" type="checkbox" class="checkbox"><span>{{ l }}</span></label>
        </template>
        <label v-else class="form-control mt-4"><span class="label-text mb-1">{{ fenetre.genre === 'refus' ? 'Motif, lu par l’auteur' : 'Votre réponse' }}</span><textarea v-model="texte" required class="textarea textarea-bordered w-full" rows="4" :maxlength="fenetre.genre === 'refus' ? 300 : 1000" /></label>
        <div class="modal-action"><button type="button" class="btn btn-ghost" @click="fenetre = null">Annuler</button><button class="btn btn-primary" :disabled="enCours || (fenetre.genre === 'operateur' && !POINTS.every(([k]) => points[k]))">Confirmer</button></div>
      </form>
      <div class="modal-backdrop" @click="fenetre = null" />
    </dialog>
  </div>
</template>
