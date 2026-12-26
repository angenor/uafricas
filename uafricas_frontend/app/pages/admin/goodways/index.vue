<script setup lang="ts">
/**
 * Goodways (migration 101) : la relecture de l'équipe. Un récit ne paraît
 * qu'avec sa limite écrite et son niveau de preuve ; l'auteur est prévenu de
 * chaque décision. On corrige et on publie dans la même fenêtre.
 */
import type { FicheGoodwaysAdmin, FileGoodways, PratiqueAdmin, RaisonAdmin } from '~/composables/useAdminGoodways'
import type { Theme } from '~/utils/goodways'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Goodways : bonnes pratiques, Admin' })

const api = useAdminGoodways()
const { media } = useGoodways()
const { rafraichir } = useAdminATraiter()
const { peut } = useAccesAdmin()
const modifiable = computed(() => peut('gouvernance.modifier'))

const FILES: { cle: FileGoodways, nom: string, vide: string }[] = [
  { cle: 'relecture', nom: 'Récits à vérifier', vide: 'Aucun récit n’attend votre décision.' },
  { cle: 'preuves', nom: 'Preuves ajoutées', vide: 'Aucune preuve n’attend votre décision.' },
  { cle: 'publiees', nom: 'Récits publiés', vide: 'Aucun récit de membre publié.' },
  { cle: 'equipe', nom: 'Fiches de l’équipe', vide: 'Aucune fiche de l’équipe.' },
  { cle: 'refusees', nom: 'Refusés', vide: 'Aucun récit refusé.' },
  { cle: 'raisons', nom: '« On a arrêté »', vide: 'Aucune raison à montrer.' },
]
const NIVEAUX: Record<number, string> = { 1: '1 : vu', 2: '2 : compté', 3: '3 : testé' }

const file = ref<FileGoodways>('relecture')
const q = ref('')
const page = ref(1)
const pratiques = ref<PratiqueAdmin[]>([])
const raisons = ref<RaisonAdmin[]>([])
const total = ref(0)
const parPage = ref(25)
const chargement = ref(true)
const erreur = ref<string | null>(null)
const info = ref<string | null>(null)
const pages = computed(() => Math.max(1, Math.ceil(total.value / parPage.value)))
const vide = computed(() => !(file.value === 'raisons' ? raisons.value : pratiques.value).length)

let tour = 0
async function charger() {
  const moi = ++tour
  chargement.value = true
  try {
    const r = await api.lister(file.value, q.value.trim(), page.value)
    if (moi !== tour) return
    pratiques.value = r.pratiques ?? []
    raisons.value = r.raisons ?? []
    total.value = r.total
    parPage.value = r.par_page
    // La dernière ligne d'une page vient de partir : revenir d'une page.
    if (vide.value && page.value > 1) page.value = Math.min(page.value - 1, pages.value)
  }
  catch (e: any) {
    if (moi === tour) erreur.value = e?.data?.error || 'La liste n’a pas pu être chargée.'
  }
  finally {
    if (moi === tour) chargement.value = false
  }
}
onMounted(charger)
watch(page, charger)
function revenirAuDebut() {
  if (page.value === 1) charger()
  else page.value = 1
}
watch(file, () => { erreur.value = null; info.value = null; pratiques.value = []; raisons.value = []; revenirAuDebut() })
let attente: ReturnType<typeof setTimeout> | undefined
watch(q, () => { clearTimeout(attente); attente = setTimeout(revenirAuDebut, 300) })
onBeforeUnmount(() => clearTimeout(attente))

// ── Décisions ────────────────────────────────────────────────
const enCours = ref(false)
async function agir(action: () => Promise<unknown>, fait: string, apres?: () => void) {
  if (enCours.value) return
  enCours.value = true
  erreur.value = null
  info.value = null
  try {
    await action()
    apres?.()
    info.value = fait
    rafraichir(true)
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'L’action a échoué.'
  }
  finally {
    enCours.value = false
  }
}

const aRefuser = ref<PratiqueAdmin | null>(null)
const motif = ref('')

const ouverte = ref<PratiqueAdmin | null>(null)
const f = reactive<FicheGoodwaysAdmin & { pas: string }>({
  titre: '', recit: '', ville: '', themes: [], theme_libre: '', chiffre: '', legende: '', etapes: [], limite: '', niveau: 1,
  source_nom: '', source_lien: '', photo_alt: '', photo_credit: '', whatsapp: '', pas: '',
})
function ouvrir(p: PratiqueAdmin) {
  erreur.value = null
  Object.assign(f, {
    titre: p.titre, recit: p.recit, ville: p.ville ?? '', themes: [...p.themes], theme_libre: p.theme_libre ?? '',
    chiffre: p.chiffre ?? '', legende: p.legende ?? '', limite: p.limite ?? '', niveau: p.niveau,
    source_nom: p.source_nom ?? '', source_lien: p.source_lien ?? '', photo_alt: p.photo_alt ?? '',
    photo_credit: p.photo_credit ?? '', whatsapp: p.whatsapp ?? '', pas: p.etapes.join('\n'),
  })
  ouverte.value = p
}
const corps = (): FicheGoodwaysAdmin => {
  const { pas, ...reste } = f
  return { ...reste, themes: [...f.themes], etapes: pas.split('\n').map(x => x.trim()).filter(Boolean) }
}
const publiable = (p: PratiqueAdmin) => p.origine === 'membre' && (p.etat === 'en_attente' || p.etat === 'suspendu')
const basculerTheme = (t: Theme) => {
  if (f.themes.includes(t)) f.themes = f.themes.filter(x => x !== t)
  else if (f.themes.length < 4) f.themes = [...f.themes, t]
}

const lienSur = (l?: string | null) => (l?.startsWith('https://') ? l : null)
const date = (d: string) => new Date(d).toLocaleDateString('fr-FR')
const lieu = (p: PratiqueAdmin) => [p.ville, p.pays_nom].filter(Boolean).join(', ')
const estPdf = (u: string) => u.toLowerCase().endsWith('.pdf')
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Goodways : bonnes pratiques"
      sous-titre="Un récit paraît quand vous avez vérifié sa preuve et écrit sa limite."
    />

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <div role="tablist" class="tabs tabs-bordered flex-wrap">
        <button
          v-for="x in FILES" :key="x.cle" type="button" role="tab" class="tab"
          :class="{ 'tab-active': file === x.cle }" :aria-selected="file === x.cle" @click="file = x.cle"
        >
          {{ x.nom }}
        </button>
      </div>
      <input v-model="q" type="search" class="input input-bordered input-sm ms-auto w-full sm:w-64" placeholder="Chercher un titre ou un récit" aria-label="Chercher un titre ou un récit">
    </div>

    <p v-if="erreur && !ouverte && !aRefuser" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>
    <p v-else-if="info" role="status" class="alert alert-success mb-4">{{ info }}</p>

    <div v-if="chargement && vide" class="space-y-2">
      <div v-for="n in 4" :key="n" class="skeleton h-24 w-full" />
    </div>
    <p v-else-if="vide" class="rounded border border-base-300 p-6 text-center text-base-content/70">
      {{ q ? 'Rien ne correspond à cette recherche.' : FILES.find(x => x.cle === file)?.vide }}
    </p>

    <ul v-else-if="file === 'raisons'" class="space-y-3">
      <li v-for="r in raisons" :key="r.id" class="flex flex-wrap items-start gap-3 rounded border border-base-300 bg-base-100 p-4">
        <div class="min-w-0 flex-1">
          <p class="text-sm text-base-content/70">{{ r.titre }}, à {{ r.ville }} ({{ nomPaysMonde(r.pays, 'fr-FR') }}), après {{ r.echeance }} jours</p>
          <p class="mt-1" :class="{ 'text-base-content/50': r.masquee }">« {{ r.raison }} »</p>
        </div>
        <button v-if="modifiable" type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="agir(() => api.masquerRaison(r.id), r.masquee ? 'Raison montrée.' : 'Raison masquée.')">{{ r.masquee ? 'Montrer' : 'Masquer' }}</button>
      </li>
    </ul>

    <ul v-else class="space-y-3">
      <li v-for="p in pratiques" :key="p.id" class="rounded border border-base-300 bg-base-100 p-4">
        <div class="flex flex-wrap items-center gap-2 text-sm text-base-content/70">
          <span class="badge badge-outline">Preuve {{ NIVEAUX[p.niveau] }}</span>
          <span v-for="t in p.themes" :key="t">{{ $t(`goodways.theme.${t}`) }}</span>
          <span v-if="p.theme_libre">Autre : {{ p.theme_libre }}</span>
          <span v-if="lieu(p)">{{ lieu(p) }}</span>
          <span v-if="p.auteur">par {{ p.auteur }}</span>
          <span class="ms-auto tabular-nums">{{ p.code || date(p.cree_le) }}</span>
        </div>
        <div class="mt-3 flex flex-col gap-4 sm:flex-row">
          <img v-if="p.photo" :src="media(p.photo)" :alt="p.photo_alt || ''" loading="lazy" class="h-32 w-44 shrink-0 rounded object-cover">
          <div class="min-w-0 flex-1 space-y-1">
            <p class="font-semibold">{{ p.titre }}</p>
            <p class="whitespace-pre-line text-sm">{{ p.recit }}</p>
            <p v-if="p.effet" class="text-sm"><strong>Ce qui a changé :</strong> {{ p.effet }}</p>
            <p v-if="p.limite" class="text-sm"><strong>Limite :</strong> {{ p.limite }}</p>
            <p v-if="p.motif_refus && file === 'refusees'" class="text-sm"><strong>Motif du refus :</strong> {{ p.motif_refus }}</p>
            <p class="flex flex-wrap gap-x-3 text-sm">
              <strong>Preuve :</strong>
              <a v-if="lienSur(p.source_lien)" :href="p.source_lien!" target="_blank" rel="noopener noreferrer nofollow" class="link break-all">{{ p.source_nom || p.source_lien }}</a>
              <a v-if="p.document" :href="media(p.document)" target="_blank" rel="noopener" class="link">Le document PDF</a>
              <a v-for="(u, i) in p.preuves" :key="u" :href="media(u)" target="_blank" rel="noopener" class="link">{{ estPdf(u) ? 'Document' : 'Photo' }} {{ i + 1 }}</a>
              <span v-if="!p.source_lien && !p.document && !p.photo && !p.preuves.length" class="text-warning">aucune</span>
              <span v-else-if="p.photo && !p.source_lien && !p.document">la photo</span>
            </p>
            <p v-if="file !== 'relecture'" class="text-sm text-base-content/70 tabular-nums">{{ p.bravos }} bravos, {{ p.reprises }} reprises, {{ p.branches }} branches visibles</p>
            <div v-if="p.preuve_proposee" class="mt-2 rounded border border-base-300 p-3 text-sm">
              <p class="font-semibold">Preuve ajoutée par l’auteur</p>
              <a v-if="lienSur(p.preuve_proposee.lien)" :href="p.preuve_proposee.lien" target="_blank" rel="noopener noreferrer nofollow" class="link block break-all">{{ p.preuve_proposee.lien }}</a>
              <a v-if="p.preuve_proposee.document" :href="media(p.preuve_proposee.document)" target="_blank" rel="noopener" class="link block">Le document PDF</a>
              <img v-if="p.preuve_proposee.photo" :src="media(p.preuve_proposee.photo)" alt="Photo proposée comme preuve" class="mt-2 max-h-64 rounded">
              <div v-if="modifiable" class="mt-3 flex gap-2">
                <button type="button" class="btn btn-primary btn-sm" :disabled="enCours" @click="agir(() => api.trancherPreuve(p.id, true), 'Preuve acceptée. L’auteur est prévenu.')">Accepter la preuve</button>
                <button type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.trancherPreuve(p.id, false), 'Preuve écartée. L’auteur est prévenu.')">Écarter</button>
              </div>
            </div>
          </div>
        </div>

        <div v-if="modifiable" class="mt-3 flex flex-wrap gap-2">
          <button type="button" class="btn btn-sm" :class="file === 'relecture' ? 'btn-primary' : 'btn-ghost'" :disabled="enCours" @click="ouvrir(p)">{{ publiable(p) ? 'Vérifier et publier' : 'Corriger' }}</button>
          <button v-if="p.etat !== 'suspendu'" type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="aRefuser = p; motif = ''; erreur = null">{{ p.etat === 'publie' ? 'Retirer du site' : 'Refuser' }}</button>
          <button
            v-if="p.origine === 'membre' && !p.photo && !p.document && !p.source_lien && !p.preuve_proposee" type="button" class="btn btn-ghost btn-sm" :disabled="enCours"
            @click="agir(() => api.demanderPreuve(p.id), 'Demande envoyée à l’auteur.')"
          >
            {{ p.preuve_demandee_le ? `Redemander une preuve (demandée le ${date(p.preuve_demandee_le)})` : 'Demander une preuve' }}
          </button>
          <button v-if="p.origine === 'membre' && p.photo" type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.retirerPhoto(p.id), 'Photo effacée.')">Effacer la photo</button>
        </div>
      </li>
    </ul>

    <div v-if="total > parPage" class="mt-4 flex items-center justify-between text-sm">
      <span class="tabular-nums text-base-content/70">Page {{ page }} sur {{ pages }}, {{ total }} en tout</span>
      <div class="join">
        <button type="button" class="btn join-item btn-sm" :disabled="page <= 1" @click="page--">Précédente</button>
        <button type="button" class="btn join-item btn-sm" :disabled="page >= pages" @click="page++">Suivante</button>
      </div>
    </div>

    <Teleport to="body">
      <div v-if="aRefuser" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-refus" @keydown.esc="aRefuser = null">
        <div class="modal-box max-w-md">
          <h3 id="titre-refus" class="mb-1 text-lg font-bold">{{ aRefuser.etat === 'publie' ? 'Retirer cette pratique du site' : 'Refuser ce récit' }}</h3>
          <p class="mb-4 text-sm text-base-content/70">{{ aRefuser.origine === 'membre' ? 'Son auteur reçoit ce motif.' : 'Le motif reste dans le journal de l’équipe.' }}</p>
          <p v-if="erreur" role="alert" class="alert alert-error mb-3">{{ erreur }}</p>
          <textarea v-model="motif" rows="3" maxlength="400" class="textarea textarea-bordered w-full" aria-label="Motif" placeholder="Ex. : la photo ne montre pas le lieu du récit." />
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="aRefuser = null">Annuler</button>
            <button type="button" class="btn btn-error" :disabled="motif.trim().length < 5 || enCours" @click="agir(() => api.refuser(aRefuser!.id, motif.trim()), 'C’est fait.', () => { aRefuser = null })">{{ aRefuser.etat === 'publie' ? 'Retirer' : 'Refuser' }}</button>
          </div>
        </div>
        <div class="modal-backdrop" @click="aRefuser = null" />
      </div>

      <div v-if="ouverte" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-fiche" @keydown.esc="ouverte = null">
        <form
          class="modal-box max-w-2xl space-y-3"
          @submit.prevent="agir(() => (publiable(ouverte!) ? api.publier : api.modifier)(ouverte!.id, corps()), publiable(ouverte!) ? 'Publié. L’auteur est prévenu.' : 'Enregistré.', () => { ouverte = null })"
        >
          <h3 id="titre-fiche" class="text-lg font-bold">{{ publiable(ouverte) ? 'Vérifier et publier' : 'Corriger la fiche' }}</h3>
          <p v-if="erreur" role="alert" class="alert alert-error">{{ erreur }}</p>
          <label class="block text-sm">Titre<input v-model="f.titre" required minlength="3" maxlength="120" class="input input-bordered mt-1 w-full"></label>
          <label class="block text-sm">Récit<textarea v-model="f.recit" required rows="4" minlength="15" maxlength="1500" class="textarea textarea-bordered mt-1 w-full" /></label>
          <label class="block text-sm">Limite : ce que l’on ne sait pas encore
            <textarea v-model="f.limite" :required="publiable(ouverte)" rows="2" class="textarea textarea-bordered mt-1 w-full" placeholder="Ex. : le chiffre vient de l’association, personne d’autre ne l’a compté." />
          </label>
          <div class="grid gap-3 sm:grid-cols-2">
            <label class="block text-sm">Niveau de preuve
              <select v-model.number="f.niveau" class="select select-bordered mt-1 w-full"><option v-for="(nom, n) in NIVEAUX" :key="n" :value="Number(n)">{{ nom }}</option></select>
            </label>
            <label class="block text-sm">Lieu<input v-model="f.ville" maxlength="120" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Chiffre<input v-model="f.chiffre" maxlength="60" class="input input-bordered mt-1 w-full" placeholder="20 enfants"></label>
            <label class="block text-sm">Légende du chiffre<input v-model="f.legende" maxlength="200" class="input input-bordered mt-1 w-full" placeholder="viennent chaque semaine"></label>
          </div>
          <fieldset>
            <legend class="text-sm">Thèmes, quatre au plus</legend>
            <div class="mt-1 flex flex-wrap gap-1.5">
              <button v-for="t in THEMES_GOODWAYS" :key="t" type="button" class="btn btn-xs" :class="f.themes.includes(t) ? 'btn-primary' : 'btn-ghost border-base-300'" :aria-pressed="f.themes.includes(t)" @click="basculerTheme(t)">{{ $t(`goodways.theme.${t}`) }}</button>
            </div>
          </fieldset>
          <label class="block text-sm">Autre thème proposé<input v-model="f.theme_libre" maxlength="40" class="input input-bordered mt-1 w-full"></label>
          <label class="block text-sm">Comment faire : quatre étapes au plus, une par ligne<textarea v-model="f.pas" rows="4" class="textarea textarea-bordered mt-1 w-full" /></label>
          <div class="grid gap-3 sm:grid-cols-2">
            <label class="block text-sm">Nom de la source<input v-model="f.source_nom" maxlength="200" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Lien de la source<input v-model="f.source_lien" type="url" maxlength="500" placeholder="https://" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Ce que montre la photo<input v-model="f.photo_alt" maxlength="300" class="input input-bordered mt-1 w-full"></label>
            <label class="block text-sm">Crédit de la photo<input v-model="f.photo_credit" maxlength="300" class="input input-bordered mt-1 w-full"></label>
          </div>
          <label class="block text-sm">Groupe WhatsApp des reprises<input v-model="f.whatsapp" maxlength="200" placeholder="https://chat.whatsapp.com/…" class="input input-bordered mt-1 w-full"></label>
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="ouverte = null">Annuler</button>
            <button type="submit" class="btn btn-primary" :disabled="enCours">{{ publiable(ouverte) ? 'Publier' : 'Enregistrer' }}</button>
          </div>
        </form>
        <div class="modal-backdrop" @click="ouverte = null" />
      </div>
    </Teleport>
  </div>
</template>
