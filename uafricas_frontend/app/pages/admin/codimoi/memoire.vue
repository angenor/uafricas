<script setup lang="ts">
/**
 * Codimoi, la mémoire (migration 103) : les souvenirs à relire, les
 * signalements, les corrections proposées et les fiches de l'équipe.
 * Les mots d'un membre restent les siens : l'équipe n'en change que le classement.
 */
import type { ClassementCodimoi, CorrectionCodimoi, MembresCodimoi, SignalementCodimoi, SouvenirAdmin } from '~/composables/useAdminCodimoiMemoire'
import { RUBRIQUES } from '~/codimoi/donnees/rubriques.js'
import { EPOQUES } from '~/codimoi/donnees/interface.js'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Codimoi : la mémoire, Admin' })

type Onglet = 'relecture' | 'suspendus' | 'toutes' | 'signalements' | 'corrections'
const ONGLETS: { cle: Onglet, nom: string, vide: string }[] = [
  { cle: 'relecture', nom: 'À relire', vide: 'Aucun souvenir n’attend votre lecture.' },
  { cle: 'signalements', nom: 'Signalements', vide: 'Aucun signalement ouvert.' },
  { cle: 'corrections', nom: 'Corrections', vide: 'Aucune correction proposée.' },
  { cle: 'suspendus', nom: 'Suspendus', vide: 'Aucun souvenir suspendu.' },
  { cle: 'toutes', nom: 'En ligne', vide: 'Aucun souvenir en ligne.' },
]
const FORMATS: { id: string, nom: string, min: number, max: number, aide: string }[] = [
  { id: 'photos', nom: 'Photos', min: 1, max: 10, aide: 'Une à dix photos.' },
  { id: 'temps', nom: 'Deux époques', min: 2, max: 2, aide: 'Deux photos du même lieu : avant, puis aujourd’hui.' },
  { id: 'mystere', nom: 'Qui reconnaît ?', min: 1, max: 1, aide: 'Une photo que la communauté aide à identifier.' },
  { id: 'vote', nom: 'Question à choix', min: 0, max: 1, aide: 'La réponse n’est montrée qu’après le vote.' },
  { id: 'rendezvous', nom: 'Rendez-vous', min: 0, max: 1, aide: 'Le prochain s’affiche à droite de l’accueil.' },
  { id: 'conte', nom: 'Conte', min: 1, max: 1, aide: 'Une image, et le lien d’un conte du site.' },
  { id: 'son', nom: 'Son à jouer', min: 1, max: 1, aide: 'Une photo de l’instrument, avec le balafon à toucher.' },
  { id: 'parole', nom: 'Parole', min: 0, max: 0, aide: 'Un texte sur une étoffe, sans photo.' },
  { id: 'recueil', nom: 'Recueillement', min: 0, max: 0, aide: 'Chacun allume une lumière.' },
  { id: 'alliance', nom: 'Alliance à plaisanterie', min: 0, max: 0, aide: 'Deux peuples et leurs taquineries.' },
]
const CIBLES: Record<string, string> = { souvenir: 'Souvenir', photo: 'Photo', parole: 'Parole', repere: 'Repère sur une photo', regard: 'Regard des familles', royaume: 'Mot sur un royaume' }
const ACCES: Record<string, string> = { public: 'Tout le monde', communaute: 'Communauté', famille: 'Famille', moi: 'Lui seul' }
const PROVENANCES: Record<string, string> = { moi: 'De l’auteur', famille: 'De sa famille', archive: 'Archive publique', heritage: 'Hérité en Occident' }

const api = useAdminCodimoiMemoire()
const route = useRoute()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const { formaterDate } = useFormatLocale()
const image = (u: string) => (/^\/(api|uploads)\//.test(u) ? apiBase + u : u)
const lienSur = (u: string | null | undefined) => (u?.startsWith('https://') ? u : undefined)
const nomRubrique = (id: string | null) => RUBRIQUES.find((r: { id: string }) => r.id === id)?.nom ?? id ?? 'Sans rubrique'

const onglet = computed<Onglet>(() => (ONGLETS.some(o => o.cle === route.query.file) ? route.query.file as Onglet : 'relecture'))
const liste = computed(() => onglet.value !== 'signalements' && onglet.value !== 'corrections')
const q = ref('')
const rubrique = ref('')
const page = ref(1)
const souvenirs = ref<SouvenirAdmin[]>([])
const membres = ref<MembresCodimoi>({})
const signalements = ref<SignalementCodimoi[]>([])
const corrections = ref<CorrectionCodimoi[]>([])
const total = ref(0)
const parPage = ref(25)
const chargement = ref(true)
const erreur = ref<string | null>(null)
const pages = computed(() => Math.max(1, Math.ceil(total.value / parPage.value)))
const vide = computed(() => (onglet.value === 'signalements' ? !signalements.value.length : onglet.value === 'corrections' ? !corrections.value.length : !souvenirs.value.length))

let tour = 0
async function charger() {
  const moi = ++tour
  chargement.value = true
  try {
    if (onglet.value === 'corrections') {
      const r = await api.corrections()
      if (moi === tour) corrections.value = r
    }
    else if (onglet.value === 'signalements') {
      const r = await api.signalements()
      if (moi === tour) { signalements.value = r.signalements; souvenirs.value = r.souvenirs; membres.value = r.membres }
    }
    else {
      const r = await api.lister(onglet.value, rubrique.value, q.value.trim(), page.value)
      if (moi !== tour) return
      souvenirs.value = r.souvenirs
      membres.value = r.membres
      total.value = r.total
      parPage.value = r.par_page
      if (!r.souvenirs.length && page.value > 1) page.value = Math.min(page.value - 1, pages.value)
    }
  }
  catch (e: any) { if (moi === tour) erreur.value = e?.data?.error || 'La liste n’a pas pu être chargée.' }
  finally { if (moi === tour) chargement.value = false }
}
onMounted(charger)
watch(page, charger)
const revenir = () => { if (page.value === 1) charger(); else page.value = 1 }
watch([onglet, rubrique], () => { erreur.value = null; souvenirs.value = []; revenir() })
let attente: ReturnType<typeof setTimeout> | undefined
watch(q, () => { clearTimeout(attente); attente = setTimeout(revenir, 300) })
onBeforeUnmount(() => { clearTimeout(attente); vider() })

const deSignalement = (s: SignalementCodimoi) => souvenirs.value.find(x => x.id === s.id)

// ── Décisions ────────────────────────────────────────────────
const enCours = ref(false)
async function agir(action: () => Promise<unknown>, apres?: () => void) {
  enCours.value = true
  erreur.value = null
  try { await action(); apres?.(); await charger() }
  catch (e: any) { erreur.value = e?.data?.error || 'L’action a échoué.' }
  finally { enCours.value = false }
}
/** Une décision qui demande un mot à l'auteur. */
const demande = ref<{ titre: string, aide: string, bouton: string, envoyer: (motif: string) => Promise<unknown> } | null>(null)
const motif = ref('')
function demander(d: NonNullable<typeof demande.value>) { motif.value = ''; erreur.value = null; demande.value = d }
const refuser = (s: SouvenirAdmin) => demander({ titre: 'Refuser ce souvenir', aide: 'Son auteur reçoit ce motif. Le souvenir ne paraît pas.', bouton: 'Refuser', envoyer: m => api.decider(s.id, false, m) })
const retirer = (s: SouvenirAdmin) => demander({ titre: 'Retirer ce souvenir', aide: 'Il quitte Codimoi. Son auteur reçoit ce motif.', bouton: 'Retirer', envoyer: m => api.decider(s.id, false, m) })
const retenir = (s: SignalementCodimoi) => demander({ titre: 'Retirer ce contenu', aide: 'Le signalement est fondé : l’auteur reçoit ce motif.', bouton: 'Retirer', envoyer: m => api.trancher(s.cible, s.id, true, m) })
const repondre = (c: CorrectionCodimoi, oui: boolean) => demander({ titre: oui ? 'Retenir la correction' : 'Écarter la correction', aide: `${c.membre} reçoit cette réponse.${oui ? ' Corrigez ensuite la fiche.' : ''}`, bouton: oui ? 'Retenir' : 'Écarter', envoyer: m => api.repondre(c.id, oui, m) })

// ── Fiche : classer un souvenir, ou écrire une fiche de l'équipe ─────────────
const ouverte = ref(false)
const enEdition = ref<SouvenirAdmin | null>(null)
const vierge = () => ({
  format: 'photos', titre: '', texte: '', rubrique: 'moments', sujet: '', lieu: '', epoque: '', sobre: false, verifiee: false, source_libelle: '', source_url: '',
  choix: ['', ''], bon: 0, explication: '', le: '', heure: '', lien: '',
})
const fiche = reactive(vierge())
const photos = ref<{ fichier: File, url: string, legende: string, credit: string }[]>([])
const format = computed(() => FORMATS.find(f => f.id === fiche.format)!)
const sujets = computed<string[]>(() => RUBRIQUES.find((r: { id: string }) => r.id === fiche.rubrique)?.sujets ?? [])
const motsFiges = computed(() => !!enEdition.value && !enEdition.value.fonds)
watch(() => fiche.rubrique, () => { if (!sujets.value.includes(fiche.sujet)) fiche.sujet = '' })
function vider() { photos.value.forEach(p => URL.revokeObjectURL(p.url)); photos.value = [] }
function ouvrir(s: SouvenirAdmin | null) {
  erreur.value = null
  vider()
  Object.assign(fiche, vierge(), s && {
    titre: s.titre, texte: s.texte ?? '', rubrique: s.rubrique ?? 'moments', sujet: s.sujet ?? '', lieu: s.lieu ?? '', epoque: s.epoque ?? '',
    sobre: s.sobre, verifiee: s.niveau === 'verifiee', source_libelle: s.source?.[0] ?? '', source_url: s.source?.[1] ?? '',
  })
  enEdition.value = s
  ouverte.value = true
}
function choisirPhotos(e: Event) {
  const champ = e.target as HTMLInputElement
  for (const fichier of Array.from(champ.files ?? []).slice(0, format.value.max - photos.value.length)) photos.value.push({ fichier, url: URL.createObjectURL(fichier), legende: '', credit: '' })
  champ.value = ''
}
function oterPhoto(i: number) { URL.revokeObjectURL(photos.value[i]!.url); photos.value.splice(i, 1) }
function enregistrer() {
  const net = (t: string) => t.trim() || null
  const c: ClassementCodimoi = {
    titre: fiche.titre.trim(), texte: net(fiche.texte), rubrique: fiche.rubrique, sujet: net(fiche.sujet), lieu: net(fiche.lieu), epoque: net(fiche.epoque),
    sobre: fiche.sobre, verifiee: fiche.verifiee, source_libelle: net(fiche.source_libelle), source_url: net(fiche.source_url),
  }
  const s = enEdition.value
  const fermer = () => { ouverte.value = false; vider() }
  if (s) return agir(() => api.classer(s.id, c), fermer)
  if (photos.value.length < format.value.min || photos.value.length > format.value.max) { erreur.value = `Photos : ${format.value.aide}`; return }
  return agir(() => api.creer({
    ...c, format: fiche.format, photos: photos.value.map(p => ({ legende: net(p.legende), credit: p.credit.trim() })),
    ...(fiche.format === 'vote' ? { choix: fiche.choix.map(x => x.trim()), bon: fiche.bon, explication: net(fiche.explication) } : {}),
    ...(fiche.format === 'rendezvous' ? { le: fiche.le, heure: net(fiche.heure) } : {}),
    ...(fiche.format === 'conte' ? { lien: net(fiche.lien) } : {}),
  }, photos.value.map(p => p.fichier)), fermer)
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Codimoi : la mémoire" sous-titre="Lire les premiers souvenirs des membres, trancher les signalements, écrire les fiches de l’équipe.">
      <template #actions>
        <button type="button" class="btn btn-primary btn-sm" @click="ouvrir(null)">Nouvelle fiche</button>
      </template>
    </AdminPageHeader>

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <nav class="tabs tabs-border" aria-label="Files de Codimoi">
        <NuxtLink v-for="o in ONGLETS" :key="o.cle" :to="{ query: { file: o.cle } }" class="tab" :class="{ 'tab-active': onglet === o.cle }" :aria-current="onglet === o.cle ? 'page' : undefined">{{ o.nom }}</NuxtLink>
      </nav>
      <template v-if="liste">
        <select v-model="rubrique" class="select select-bordered select-sm ms-auto w-full sm:w-56" aria-label="Rubrique">
          <option value="">Toutes les rubriques</option>
          <option v-for="r in RUBRIQUES" :key="r.id" :value="r.id">{{ r.nom }}</option>
        </select>
        <input v-model="q" type="search" class="input input-bordered input-sm w-full sm:w-56" placeholder="Chercher un mot" aria-label="Chercher un mot">
      </template>
    </div>

    <p v-if="erreur && !demande && !ouverte" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>

    <div v-if="chargement && vide" class="space-y-2"><div v-for="n in 4" :key="n" class="skeleton h-24 w-full" /></div>
    <p v-else-if="vide" class="rounded border border-base-300 p-6 text-center text-base-content/70">{{ q || rubrique ? 'Rien ne correspond à cette recherche.' : ONGLETS.find(o => o.cle === onglet)?.vide }}</p>

    <ul v-else-if="onglet === 'corrections'" class="space-y-3">
      <li v-for="c in corrections" :key="c.id" class="rounded border border-base-300 bg-base-100 p-4">
        <p class="text-sm text-base-content/70">{{ c.membre }}, le {{ formaterDate(c.le) }}</p>
        <p class="mt-1 font-semibold">{{ c.titre }}</p>
        <p v-if="c.explication" class="mt-1 text-sm text-base-content/70">{{ c.explication }}</p>
        <p class="mt-2 whitespace-pre-line border-s-2 border-base-300 ps-3">{{ c.texte }}</p>
        <p v-if="c.source" class="mt-1 text-sm">Source : <a v-if="lienSur(c.source)" :href="c.source" target="_blank" rel="noopener noreferrer nofollow" class="link break-all">{{ c.source }}</a><template v-else>{{ c.source }}</template></p>
        <div class="mt-3 flex flex-wrap gap-2">
          <button type="button" class="btn btn-primary btn-sm" :disabled="enCours" @click="repondre(c, true)">Retenir</button>
          <button type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="repondre(c, false)">Écarter</button>
          <NuxtLink :to="`/codi-moi?s=${c.souvenir}`" target="_blank" class="btn btn-ghost btn-sm">Voir le souvenir</NuxtLink>
        </div>
      </li>
    </ul>

    <ul v-else-if="onglet === 'signalements'" class="space-y-3">
      <li v-for="s in signalements" :key="s.cible + s.id" class="rounded border border-base-300 bg-base-100 p-4">
        <div class="flex flex-wrap items-center gap-2 text-sm text-base-content/70">
          <span class="badge badge-outline">{{ CIBLES[s.cible] }}</span>
          <span class="badge badge-warning tabular-nums">{{ s.nombre }} {{ s.nombre > 1 ? 'signalements' : 'signalement' }}</span>
          <span v-if="s.etat === 'suspendu'" class="badge badge-error">Suspendu</span>
          <span>depuis le {{ formaterDate(s.premier) }}</span>
        </div>
        <p class="mt-2 whitespace-pre-line">{{ s.texte || 'Ce contenu a été retiré par son auteur.' }}</p>
        <div v-if="deSignalement(s)?.photos.length" class="mt-2 flex flex-wrap gap-2">
          <a v-for="f in deSignalement(s)!.photos" :key="f.url" :href="image(f.url)" target="_blank" rel="noopener"><img :src="image(f.url)" alt="Photo signalée" class="h-28 w-auto rounded"></a>
        </div>
        <ul v-if="s.motifs.length" class="mt-2 list-inside list-disc text-sm"><li v-for="m in s.motifs" :key="m">{{ m }}</li></ul>
        <div class="mt-3 flex flex-wrap gap-2">
          <button type="button" class="btn btn-error btn-sm" :disabled="enCours" @click="retenir(s)">Retirer</button>
          <button type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="agir(() => api.trancher(s.cible, s.id, false))">Laisser en ligne</button>
        </div>
      </li>
    </ul>

    <ul v-else class="space-y-3">
      <li v-for="s in souvenirs" :key="s.id" class="rounded border border-base-300 bg-base-100 p-4">
        <div class="flex flex-wrap items-center gap-2 text-sm text-base-content/70">
          <span class="badge badge-outline">{{ nomRubrique(s.rubrique) }}</span>
          <span v-if="s.sobre" class="badge badge-warning">Mémoire douloureuse</span>
          <span v-if="s.niveau === 'verifiee'" class="badge badge-success">Vérifiée</span>
          <span>{{ s.fonds ? 'L’équipe' : membres[s.qui]?.nom || 'Un membre' }}, le {{ formaterDate(s.date) }}</span>
          <span>{{ ACCES[s.acces] }}</span>
          <span v-if="s.lieu">{{ s.lieu }}</span>
        </div>
        <p class="mt-2 font-semibold whitespace-pre-line">{{ s.titre }}</p>
        <p v-if="s.texte" class="mt-1 whitespace-pre-line text-sm">{{ s.texte }}</p>
        <div v-if="s.photos.length" class="mt-2 flex flex-wrap gap-2">
          <a v-for="f in s.photos" :key="f.url" :href="image(f.url)" target="_blank" rel="noopener"><img :src="image(f.url)" :alt="f.legende || 'Photo du souvenir'" loading="lazy" class="h-28 w-auto rounded"></a>
        </div>
        <audio v-if="s.voix" :src="image(s.voix)" controls preload="none" class="mt-2 w-full max-w-md" />
        <p v-if="lienSur(s.lienExterne?.url)" class="mt-1 text-sm">Lien {{ s.lienExterne!.nom }} : <a :href="s.lienExterne!.url" target="_blank" rel="noopener noreferrer nofollow" class="link break-all">{{ s.lienExterne!.url }}</a></p>
        <p v-if="s.provenance && s.provenance !== 'moi'" class="mt-1 text-sm text-base-content/70">{{ PROVENANCES[s.provenance] }}<template v-if="s.detenteur"> : {{ s.detenteur }}</template></p>
        <p v-if="s.source" class="mt-1 text-sm">Source : <a v-if="lienSur(s.source[1])" :href="s.source[1]!" target="_blank" rel="noopener noreferrer nofollow" class="link">{{ s.source[0] }}</a><template v-else>{{ s.source[0] }}</template></p>
        <div class="mt-3 flex flex-wrap gap-2">
          <template v-if="onglet !== 'toutes'">
            <button type="button" class="btn btn-primary btn-sm" :disabled="enCours" @click="agir(() => api.decider(s.id, true))">{{ onglet === 'relecture' ? 'Publier' : 'Remettre en ligne' }}</button>
            <button type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="refuser(s)">Refuser</button>
          </template>
          <button v-else type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="retirer(s)">Retirer</button>
          <button type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="ouvrir(s)">{{ s.fonds ? 'Corriger la fiche' : 'Classer' }}</button>
        </div>
      </li>
    </ul>

    <div v-if="liste && total > parPage" class="mt-4 flex items-center justify-between text-sm">
      <span class="tabular-nums text-base-content/70">Page {{ page }} sur {{ pages }}, {{ total }} souvenirs</span>
      <div class="join">
        <button type="button" class="btn join-item btn-sm" :disabled="page <= 1" @click="page--">Précédente</button>
        <button type="button" class="btn join-item btn-sm" :disabled="page >= pages" @click="page++">Suivante</button>
      </div>
    </div>

    <Teleport to="body">
      <div v-if="demande" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-demande" @keydown.esc="demande = null">
        <form class="modal-box max-w-md" @submit.prevent="agir(() => demande!.envoyer(motif.trim()), () => { demande = null })">
          <h3 id="titre-demande" class="mb-1 text-lg font-bold">{{ demande.titre }}</h3>
          <p class="mb-4 text-sm text-base-content/70">{{ demande.aide }}</p>
          <p v-if="erreur" role="alert" class="alert alert-error mb-3">{{ erreur }}</p>
          <textarea v-model="motif" rows="3" maxlength="300" class="textarea textarea-bordered w-full" aria-label="Votre réponse" placeholder="Ex. : la photo montre une personne sans son accord." />
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="demande = null">Annuler</button>
            <button class="btn btn-primary" :disabled="motif.trim().length < 5 || enCours">{{ demande.bouton }}</button>
          </div>
        </form>
        <div class="modal-backdrop" @click="demande = null" />
      </div>

      <div v-if="ouverte" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-fiche" @keydown.esc="ouverte = false">
        <form class="modal-box max-w-2xl space-y-3" @submit.prevent="enregistrer">
          <h3 id="titre-fiche" class="text-lg font-bold">{{ !enEdition ? 'Nouvelle fiche' : motsFiges ? 'Classer ce souvenir' : 'Corriger la fiche' }}</h3>
          <p v-if="erreur" role="alert" class="alert alert-error">{{ erreur }}</p>
          <p v-if="motsFiges" class="text-sm text-base-content/70">« {{ fiche.titre }} » : les mots du membre ne changent pas.</p>
          <template v-else>
            <label v-if="!enEdition" class="block text-sm">Format
              <select v-model="fiche.format" class="select select-bordered mt-1 w-full" @change="vider"><option v-for="f in FORMATS" :key="f.id" :value="f.id">{{ f.nom }}</option></select>
              <span class="mt-1 block text-base-content/70">{{ format.aide }}</span>
            </label>
            <label class="block text-sm">Titre, ou la parole elle-même
              <textarea v-model="fiche.titre" rows="2" minlength="3" maxlength="600" required class="textarea textarea-bordered mt-1 w-full" />
            </label>
            <label class="block text-sm">Texte
              <textarea v-model="fiche.texte" rows="4" maxlength="4000" class="textarea textarea-bordered mt-1 w-full" />
            </label>
          </template>

          <div class="grid gap-3 sm:grid-cols-2">
            <label class="block text-sm">Rubrique
              <select v-model="fiche.rubrique" class="select select-bordered mt-1 w-full"><option v-for="r in RUBRIQUES" :key="r.id" :value="r.id">{{ r.nom }}</option></select>
            </label>
            <label class="block text-sm">Sujet
              <select v-model="fiche.sujet" class="select select-bordered mt-1 w-full"><option value="">Aucun</option><option v-for="s in sujets" :key="s" :value="s">{{ s }}</option></select>
            </label>
            <label class="block text-sm">Lieu
              <input v-model="fiche.lieu" maxlength="80" placeholder="Ville, pays" class="input input-bordered mt-1 w-full">
            </label>
            <label class="block text-sm">Époque
              <select v-model="fiche.epoque" class="select select-bordered mt-1 w-full"><option value="">Non précisée</option><option v-for="e in EPOQUES.slice(1)" :key="e" :value="e">{{ e }}</option></select>
            </label>
            <label class="block text-sm">Source
              <input v-model="fiche.source_libelle" maxlength="200" placeholder="Auteur, titre, institution" class="input input-bordered mt-1 w-full">
            </label>
            <label class="block text-sm">Lien de la source
              <input v-model="fiche.source_url" type="url" maxlength="500" placeholder="https://" class="input input-bordered mt-1 w-full">
            </label>
          </div>
          <label class="flex items-center gap-2 text-sm"><input v-model="fiche.verifiee" type="checkbox" class="checkbox checkbox-sm">Source contrôlée par l’équipe</label>
          <label class="flex items-center gap-2 text-sm"><input v-model="fiche.sobre" type="checkbox" class="checkbox checkbox-sm">Mémoire douloureuse : réactions sobres</label>

          <template v-if="!enEdition">
            <fieldset v-if="fiche.format === 'vote'" class="space-y-2">
              <legend class="text-sm">Les choix (cochez le bon)</legend>
              <div v-for="(_, i) in fiche.choix" :key="i" class="flex items-center gap-2">
                <input v-model="fiche.bon" type="radio" name="bon" :value="i" class="radio radio-sm" :aria-label="`Le choix ${i + 1} est le bon`">
                <input v-model="fiche.choix[i]" required maxlength="80" class="input input-bordered input-sm w-full" :aria-label="`Choix ${i + 1}`">
              </div>
              <button v-if="fiche.choix.length < 6" type="button" class="btn btn-ghost btn-xs" @click="fiche.choix.push('')">Ajouter un choix</button>
              <label class="block text-sm">Explication, montrée après le vote
                <textarea v-model="fiche.explication" rows="2" maxlength="600" required class="textarea textarea-bordered mt-1 w-full" />
              </label>
            </fieldset>
            <div v-else-if="fiche.format === 'rendezvous'" class="grid gap-3 sm:grid-cols-2">
              <label class="block text-sm">Date<input v-model="fiche.le" type="date" required class="input input-bordered mt-1 w-full"></label>
              <label class="block text-sm">Heure<input v-model="fiche.heure" maxlength="20" placeholder="18 h, heure de Dakar" class="input input-bordered mt-1 w-full"></label>
            </div>
            <label v-else-if="fiche.format === 'conte'" class="block text-sm">Lien du conte
              <input v-model="fiche.lien" required placeholder="/activites/contes/…" class="input input-bordered mt-1 w-full">
            </label>

            <div v-if="format.max" class="space-y-2">
              <div v-for="(p, i) in photos" :key="p.url" class="flex items-start gap-3">
                <img :src="p.url" alt="" class="h-20 w-24 rounded object-cover">
                <div class="grid flex-1 gap-2">
                  <input v-model="p.legende" maxlength="60" placeholder="Légende (1972, Aujourd’hui…)" class="input input-bordered input-sm w-full" :aria-label="`Légende de la photo ${i + 1}`">
                  <input v-model="p.credit" required maxlength="200" placeholder="Auteur et licence" class="input input-bordered input-sm w-full" :aria-label="`Crédit de la photo ${i + 1}`">
                </div>
                <button type="button" class="btn btn-ghost btn-xs" @click="oterPhoto(i)">Retirer</button>
              </div>
              <label v-if="photos.length < format.max" class="block text-sm">Ajouter une photo (15 Mo au plus)
                <input type="file" accept="image/jpeg,image/png,image/webp" :multiple="format.max > 1" class="file-input file-input-bordered file-input-sm mt-1 w-full" @change="choisirPhotos">
              </label>
            </div>
          </template>

          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="ouverte = false">Annuler</button>
            <button class="btn btn-primary" :disabled="enCours">{{ enEdition ? 'Enregistrer' : 'Publier la fiche' }}</button>
          </div>
        </form>
        <div class="modal-backdrop" @click="ouverte = false" />
      </div>
    </Teleport>
  </div>
</template>
