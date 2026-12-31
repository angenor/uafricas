<script setup lang="ts">
/** « Sous le baobab » (migration 122) : aucune fiche ne paraît sans la relecture d'une personne de l'équipe. */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Baobab d’Afroconnect, Admin' })

type Onglet = EtatFicheBaobab | 'souvenirs' | 'photos'
const ONGLETS: { cle: Onglet, nom: string, vide: string }[] = [
  { cle: 'a_relire', nom: 'Fiches à relire', vide: 'Aucune fiche n’attend votre lecture.' },
  { cle: 'souvenirs', nom: 'Souvenirs', vide: 'Aucun souvenir déposé.' },
  { cle: 'photos', nom: 'Photos', vide: 'Aucune photo proposée.' },
  { cle: 'en_ligne', nom: 'En ligne', vide: 'Aucune fiche en ligne.' },
  { cle: 'refusee', nom: 'Refusées', vide: 'Aucune fiche refusée.' },
]
const GENRES: Record<GenreFiche, string> = { lieu: 'Lieu', personnalite: 'Personnalité', pratique: 'Pratique' }
const ETATS_PHOTO = { en_attente: 'À regarder', publie: 'Montrée', retire: 'Retirée' }
const ETATS = { en_attente: 'À relire', publie: 'En ligne', refuse: 'Refusé' }
const THEMES: Record<GenreFiche, readonly string[]> = { lieu: THEMES_LIEU, personnalite: THEMES_PERSONNALITE, pratique: THEMES_PRATIQUE }

const api = useAdminAfroconnect()
const { t } = useI18n()
const route = useRoute()
const { formaterDate } = useFormatLocale()
const nomTheme = (g: GenreFiche, th: string) => t(`afroconnect.baobab.t_${g}_${th}`)
const lienSur = (u: string | null) => (u?.startsWith('https://') ? u : undefined)

const onglet = computed<Onglet>(() => (ONGLETS.find(o => o.cle === route.query.file)?.cle ?? 'a_relire'))
const genre = ref('')
const q = ref('')
const page = ref(1)
const fiches = ref<FicheBaobabAdmin[]>([])
const souvenirs = ref<SouvenirBaobabAdmin[]>([])
const photos = ref<PhotoBaobabAdmin[]>([])
const apiBase = useRuntimeConfig().public.apiBaseUrl as string
const total = ref(0)
const pages = ref(1)
const chargement = ref(true)
const erreur = ref('')
const vide = computed(() => !(onglet.value === 'souvenirs' ? souvenirs.value : onglet.value === 'photos' ? photos.value : fiches.value).length)

let tour = 0
async function charger() {
  const moi = ++tour
  chargement.value = true
  try {
    if (onglet.value === 'souvenirs') {
      const l = await api.souvenirs()
      if (moi === tour) souvenirs.value = l
    }
    else if (onglet.value === 'photos') {
      const l = await api.photos()
      if (moi === tour) photos.value = l
    }
    else {
      const r = await api.fiches({ etat: onglet.value, genre: genre.value, recherche: q.value.trim(), page: page.value })
      if (moi !== tour) return
      fiches.value = r.fiches
      total.value = r.pagination.total
      pages.value = Math.max(1, r.pagination.pages)
      if (page.value > pages.value) page.value = pages.value
    }
  }
  catch (e: any) { if (moi === tour) erreur.value = e?.data?.error || 'La liste n’a pas pu être chargée.' }
  finally { if (moi === tour) chargement.value = false }
}
onMounted(charger)
watch(page, charger)
const revenir = () => { if (page.value === 1) charger(); else page.value = 1 }
watch([onglet, genre], () => { erreur.value = ''; fiches.value = []; revenir() })
let attente: ReturnType<typeof setTimeout> | undefined
watch(q, () => { clearTimeout(attente); attente = setTimeout(revenir, 300) })
onBeforeUnmount(() => clearTimeout(attente))

const enCours = ref(false)
async function agir(action: () => Promise<unknown>, apres?: () => void) {
  enCours.value = true
  erreur.value = ''
  try { await action(); apres?.(); await charger() }
  catch (e: any) { erreur.value = e?.data?.error || 'L’action a échoué.' }
  finally { enCours.value = false }
}

const refus = ref<FicheBaobabAdmin | null>(null)
const motif = ref('')
function refuser(f: FicheBaobabAdmin) { motif.value = ''; erreur.value = ''; refus.value = f }

const enEdition = ref<FicheBaobabAdmin | null>(null)
const s = reactive({ nom: '', sous_titre: '', pays_code: '', theme: '', theme_2: '', allie: false, resume: '', source: '', dates: '', faits: '', heritage: '', nuance: '', quoi: '', bien: '', apprendre: '', nom_source: '', etapes: '' })
function ouvrir(f: FicheBaobabAdmin) {
  erreur.value = ''
  const c = f.contenu
  Object.assign(s, {
    nom: f.nom, sous_titre: f.sous_titre ?? '', pays_code: f.pays_code ?? '', theme: f.theme, theme_2: f.theme_2 ?? '', allie: f.allie, resume: f.resume, source: f.source ?? '',
    dates: c.dates ?? '', faits: (c.accomplissements ?? []).map(a => (a.quand ? `${a.quand} : ${a.fait}` : a.fait)).join('\n'), heritage: c.heritage ?? '', nuance: c.nuance ?? '',
    quoi: c.quoi ?? '', bien: c.bien ?? '', apprendre: c.apprendre ?? '', nom_source: c.nom_source ?? '', etapes: (c.etapes ?? []).join('\n'),
  })
  enEdition.value = f
}
const lignes = (v: string) => v.split('\n').map(l => l.trim()).filter(Boolean)
function enregistrer() {
  const f = enEdition.value!
  // Ce que ce formulaire ne montre pas est gardé tel quel.
  const contenu: Record<string, unknown> = { ...f.contenu }
  const poser = (cle: string, v: string) => { if (v.trim()) contenu[cle] = v.trim(); else Reflect.deleteProperty(contenu, cle) }
  if (f.genre === 'personnalite') {
    poser('dates', s.dates); poser('heritage', s.heritage); poser('nuance', s.nuance)
    contenu.accomplissements = lignes(s.faits).map((l) => {
      const m = /^([^:]{1,40}?) : (.+)$/.exec(l)
      return m && /\d/.test(m[1]!) ? { quand: m[1], fait: m[2] } : { fait: l }
    })
  }
  if (f.genre === 'pratique') {
    poser('quoi', s.quoi); poser('bien', s.bien); poser('apprendre', s.apprendre)
    contenu.etapes = lignes(s.etapes)
  }
  if (f.genre !== 'lieu') poser('nom_source', s.nom_source)
  agir(() => api.corriger(f.id, {
    nom: s.nom.trim(), sous_titre: s.sous_titre.trim() || null, pays_code: s.pays_code.trim() || null, theme: s.theme, theme_2: s.theme_2 || null, allie: s.allie,
    resume: s.resume.trim(), decor: f.decor, contenu: contenu as FicheBaobab['contenu'], source: s.source.trim() || null,
  }), () => { enEdition.value = null })
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Baobab d’Afroconnect" sous-titre="Vérifiez les faits sur la source, puis mettez en ligne. Corriger une fiche la renvoie en relecture." />

    <div class="mb-4 flex flex-wrap items-center gap-2">
      <nav class="tabs tabs-box" aria-label="Files">
        <NuxtLink v-for="o in ONGLETS" :key="o.cle" :to="{ query: { file: o.cle } }" class="tab" :class="{ 'tab-active': onglet === o.cle }" :aria-current="onglet === o.cle ? 'page' : undefined">{{ o.nom }}</NuxtLink>
      </nav>
      <template v-if="onglet !== 'souvenirs' && onglet !== 'photos'">
        <select v-model="genre" class="select select-bordered select-sm ms-auto w-full sm:w-44" aria-label="Genre"><option value="">Tous les genres</option><option v-for="(n, g) in GENRES" :key="g" :value="g">{{ n }}</option></select>
        <input v-model="q" type="search" class="input input-bordered input-sm w-full sm:w-56" placeholder="Chercher un nom" aria-label="Chercher un nom">
      </template>
    </div>

    <p v-if="erreur && !refus && !enEdition" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>
    <div v-if="chargement && vide" class="space-y-2"><div v-for="n in 4" :key="n" class="skeleton h-24 w-full" /></div>
    <p v-else-if="vide" class="rounded border border-base-300 p-6 text-center text-base-content/70">{{ q || genre ? 'Rien ne correspond à cette recherche.' : ONGLETS.find(o => o.cle === onglet)?.vide }}</p>

    <ul v-else-if="onglet === 'souvenirs'" class="space-y-3">
      <li v-for="v in souvenirs" :key="v.id" class="rounded border border-base-300 bg-base-100 p-4">
        <p class="flex flex-wrap items-center gap-2 text-sm text-base-content/70"><span class="badge badge-outline">{{ ETATS[v.etat] }}</span>{{ v.fiche }}, années {{ v.decennie }}. {{ v.auteur }}, le {{ formaterDate(v.created_at) }}</p>
        <p class="mt-2 whitespace-pre-line">{{ v.texte }}</p>
        <div class="mt-3 flex gap-2">
          <button v-if="v.etat !== 'publie'" type="button" class="btn btn-primary btn-sm" :disabled="enCours" @click="agir(() => api.trancher(v.id, true))">Publier</button>
          <button v-if="v.etat !== 'refuse'" type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.trancher(v.id, false))">{{ v.etat === 'publie' ? 'Retirer' : 'Refuser' }}</button>
        </div>
      </li>
    </ul>

    <ul v-else-if="onglet === 'photos'" class="grid gap-3 sm:grid-cols-2">
      <li v-for="p in photos" :key="p.id" class="rounded border border-base-300 bg-base-100 p-4">
        <a :href="apiBase + p.url" target="_blank" rel="noopener"><img :src="apiBase + p.vignette_url" :alt="`Photo proposée pour ${p.fiche}`" class="max-h-64 rounded" loading="lazy"></a>
        <p class="mt-2 flex flex-wrap items-center gap-2 text-sm text-base-content/70"><span class="badge badge-outline">{{ ETATS_PHOTO[p.etat] }}</span><NuxtLink :to="`/retrouve-amis/baobab/${p.slug}`" target="_blank" class="link">{{ p.fiche }}</NuxtLink>{{ p.auteur }}, le {{ formaterDate(p.created_at) }}</p>
        <p class="mt-1 text-sm">Auteur et droits : {{ p.credit }}</p>
        <div class="mt-3 flex flex-wrap gap-2">
          <button v-if="p.etat !== 'publie'" type="button" class="btn btn-primary btn-sm" :disabled="enCours" @click="agir(() => api.trancherPhoto(p.id, 'publier'))">Montrer sur la fiche</button>
          <button v-else type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.trancherPhoto(p.id, 'retirer'))">Retirer</button>
          <button v-if="p.etat !== 'publie'" type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.trancherPhoto(p.id, 'refuser'))">Refuser et effacer</button>
        </div>
      </li>
    </ul>

    <ul v-else class="space-y-3">
      <li v-for="f in fiches" :key="f.id" class="rounded border border-base-300 bg-base-100 p-4">
        <div class="flex flex-wrap items-center gap-2 text-sm text-base-content/70">
          <span class="badge badge-outline">{{ GENRES[f.genre] }}</span><span>{{ nomTheme(f.genre, f.theme) }}<template v-if="f.theme_2">, {{ nomTheme(f.genre, f.theme_2) }}</template></span>
          <span v-if="f.allie" class="badge badge-info">Personne alliée</span><span v-if="f.pays_code" class="uppercase">{{ f.pays_code }}</span>
          <span v-if="f.propose_par" class="badge badge-warning">Proposée par {{ f.propose_par }}</span>
          <span v-if="f.verifie_le">Vérifiée par {{ f.relecteur }}, le {{ formaterDate(f.verifie_le) }}</span>
        </div>
        <p class="mt-2 font-semibold">{{ f.nom }}<span v-if="f.contenu.dates" class="font-normal text-base-content/70"> ({{ f.contenu.dates }})</span></p>
        <p v-if="f.sous_titre" class="text-sm text-base-content/70">{{ f.sous_titre }}</p>
        <p class="mt-1 text-sm">{{ f.resume }}</p>
        <ul v-if="f.contenu.accomplissements?.length" class="mt-2 list-inside list-disc text-sm"><li v-for="a in f.contenu.accomplissements" :key="a.fait"><b v-if="a.quand">{{ a.quand }} : </b>{{ a.fait }}</li></ul>
        <ol v-if="f.contenu.etapes?.length" class="mt-2 list-inside list-decimal text-sm"><li v-for="e in f.contenu.etapes" :key="e">{{ e }}</li></ol>
        <p v-for="(v, k) in { quoi: f.contenu.quoi, bien: f.contenu.bien, apprendre: f.contenu.apprendre, heritage: f.contenu.heritage, nuance: f.contenu.nuance }" v-show="v" :key="k" class="mt-1 text-sm">{{ v }}</p>
        <p class="mt-1 text-sm" :class="{ 'text-error': !f.source && f.genre !== 'lieu' }">Source : <a v-if="lienSur(f.source)" :href="f.source!" target="_blank" rel="noopener noreferrer nofollow" class="link break-all">{{ f.contenu.nom_source || f.source }}</a><template v-else>{{ f.source || (f.genre === 'lieu' ? 'non demandée pour un lieu' : 'à ajouter avant la mise en ligne') }}</template></p>
        <p v-if="f.motif_refus" class="mt-1 text-sm">Motif du refus : {{ f.motif_refus }}</p>
        <div class="mt-3 flex flex-wrap gap-2">
          <button v-if="!f.verifie" type="button" class="btn btn-primary btn-sm" :disabled="enCours || (!f.source && f.genre !== 'lieu')" @click="agir(() => api.decider(f.id, 'verifier'))">Vérifiée, mettre en ligne</button>
          <button v-else type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.decider(f.id, 'retirer'))">Retirer</button>
          <button type="button" class="btn btn-ghost btn-sm" @click="ouvrir(f)">Corriger</button>
          <button v-if="!f.verifie && !f.refuse_le" type="button" class="btn btn-ghost btn-sm text-error" @click="refuser(f)">Refuser</button>
          <NuxtLink v-if="f.verifie" :to="`/retrouve-amis/baobab/${f.slug}`" target="_blank" class="btn btn-ghost btn-sm">Voir la fiche</NuxtLink>
        </div>
      </li>
    </ul>

    <div v-if="onglet !== 'souvenirs' && onglet !== 'photos' && pages > 1" class="mt-4 flex items-center justify-between text-sm">
      <span class="tabular-nums text-base-content/70">Page {{ page }} sur {{ pages }}, {{ total }} fiches</span>
      <div class="join"><button type="button" class="btn join-item btn-sm" :disabled="page <= 1" @click="page--">Précédente</button><button type="button" class="btn join-item btn-sm" :disabled="page >= pages" @click="page++">Suivante</button></div>
    </div>

    <Teleport to="body">
      <div v-if="refus" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-refus" @keydown.esc="refus = null">
        <form class="modal-box max-w-md" @submit.prevent="agir(() => api.decider(refus!.id, 'refuser', motif.trim()), () => { refus = null })">
          <h3 id="titre-refus" class="mb-1 text-lg font-bold">Refuser « {{ refus.nom }} »</h3>
          <p class="mb-3 text-sm text-base-content/70">{{ refus.propose_par ? 'La personne qui l’a proposée reçoit ce motif.' : 'Le motif reste visible de l’équipe.' }}</p>
          <p v-if="erreur" role="alert" class="alert alert-error mb-3">{{ erreur }}</p>
          <textarea v-model="motif" rows="3" maxlength="400" class="textarea textarea-bordered w-full" aria-label="Motif" placeholder="Ex. : la source ne confirme pas la date." />
          <div class="modal-action"><button type="button" class="btn btn-ghost" @click="refus = null">Annuler</button><button class="btn btn-primary" :disabled="motif.trim().length < 5 || enCours">Refuser</button></div>
        </form>
        <div class="modal-backdrop" @click="refus = null" />
      </div>

      <div v-if="enEdition" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-fiche" @keydown.esc="enEdition = null">
        <form class="modal-box max-w-2xl space-y-3" @submit.prevent="enregistrer">
          <h3 id="titre-fiche" class="text-lg font-bold">Corriger la fiche</h3>
          <p v-if="enEdition.verifie" class="text-sm text-base-content/70">Elle quittera le site jusqu’à sa nouvelle relecture.</p>
          <p v-if="erreur" role="alert" class="alert alert-error">{{ erreur }}</p>
          <div class="grid gap-3 sm:grid-cols-2">
            <label class="block text-sm">Nom<input v-model="s.nom" required maxlength="120" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Métier, rôle ou sous-titre<input v-model="s.sous_titre" maxlength="160" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Pays (deux lettres)<input v-model="s.pays_code" maxlength="2" placeholder="sn" class="input input-bordered mt-1 w-full uppercase"></label>
            <label v-if="enEdition.genre === 'personnalite'" class="block text-sm">Dates<input v-model="s.dates" maxlength="60" placeholder="1918-2013" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Thème<select v-model="s.theme" class="select select-bordered mt-1 w-full"><option v-for="h in THEMES[enEdition.genre]" :key="h" :value="h">{{ nomTheme(enEdition.genre, h) }}</option></select></label>
            <label class="block text-sm">Second thème<select v-model="s.theme_2" class="select select-bordered mt-1 w-full"><option value="">Aucun</option><option v-for="h in THEMES[enEdition.genre]" :key="h" :value="h">{{ nomTheme(enEdition.genre, h) }}</option></select></label>
          </div>
          <label v-if="enEdition.genre === 'personnalite'" class="flex items-center gap-2 text-sm"><input v-model="s.allie" type="checkbox" class="checkbox checkbox-sm">Personne alliée (esclavage, travail forcé, colonisation ou apartheid)</label>
          <label class="block text-sm">Résumé<textarea v-model="s.resume" rows="2" maxlength="600" required class="textarea textarea-bordered mt-1 w-full" /></label>
          <template v-if="enEdition.genre === 'personnalite'">
            <label class="block text-sm">Accomplissements, un par ligne<textarea v-model="s.faits" rows="4" placeholder="1964 : ce qui a été accompli" class="textarea textarea-bordered mt-1 w-full" /></label>
            <label class="block text-sm">Héritage<textarea v-model="s.heritage" rows="2" class="textarea textarea-bordered mt-1 w-full" /></label>
            <label class="block text-sm">À savoir<textarea v-model="s.nuance" rows="2" class="textarea textarea-bordered mt-1 w-full" /></label>
          </template>
          <template v-if="enEdition.genre === 'pratique'">
            <label class="block text-sm">On le vit<textarea v-model="s.quoi" rows="2" class="textarea textarea-bordered mt-1 w-full" /></label>
            <label class="block text-sm">On y gagne<textarea v-model="s.bien" rows="2" class="textarea textarea-bordered mt-1 w-full" /></label>
            <label class="block text-sm">Le saviez-vous ?<textarea v-model="s.apprendre" rows="2" class="textarea textarea-bordered mt-1 w-full" /></label>
            <label class="block text-sm">Les gestes, un par ligne, dans l’ordre<textarea v-model="s.etapes" rows="4" class="textarea textarea-bordered mt-1 w-full" /></label>
          </template>
          <div v-if="enEdition.genre !== 'lieu'" class="grid gap-3 sm:grid-cols-2">
            <label class="block text-sm">Source<input v-model="s.source" maxlength="400" placeholder="https://" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Nom de la source<input v-model="s.nom_source" maxlength="160" class="input input-bordered mt-1 w-full"></label>
          </div>
          <div class="modal-action"><button type="button" class="btn btn-ghost" @click="enEdition = null">Annuler</button><button class="btn btn-primary" :disabled="enCours">Enregistrer</button></div>
        </form>
        <div class="modal-backdrop" @click="enEdition = null" />
      </div>
    </Teleport>
  </div>
</template>
