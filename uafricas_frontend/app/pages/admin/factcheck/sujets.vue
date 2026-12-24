<script setup lang="ts">
/**
 * Afrofactcheck (migration 97) : les sujets de membres que l'agent n'a pas pu
 * confirmer, les jeux d'AfricanS encore à vérifier, et les jeux publiés.
 * Rien ne devient jouable sans une réponse et une source sûre en https://.
 */
import type { FicheFactcheck, FileFactcheck, SujetFactcheckAdmin, VerdictFactcheck } from '~/composables/useAdminFactcheckSujets'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Afrofactcheck : sujets et jeux, Admin' })

const api = useAdminFactcheckSujets()
const { peut } = useAccesAdmin()
const modifiable = computed(() => peut('gouvernance.modifier'))

const FILES: { cle: FileFactcheck, nom: string, vide: string }[] = [
  { cle: 'relecture', nom: 'Sujets de membres à relire', vide: 'Aucun sujet n’attend votre décision.' },
  { cle: 'a_verifier', nom: 'Jeux à vérifier', vide: 'Tous les jeux de la liste sont vérifiés.' },
  { cle: 'verifies', nom: 'Jeux publiés', vide: 'Aucun jeu publié.' },
]
const VERDICTS: Record<VerdictFactcheck, string> = { vrai: 'Vrai', faux: 'Faux', partiellement_vrai: 'Nuance' }
const CONTROLES: Record<string, [string, string]> = {
  vert: ['Confirmé', 'badge-success'],
  orange: ['À relire', 'badge-warning'],
  rouge: ['Contredit un jeu vérifié', 'badge-error'],
}

const file = ref<FileFactcheck>('relecture')
const q = ref('')
const page = ref(1)
const sujets = ref<SujetFactcheckAdmin[]>([])
const total = ref(0)
const parPage = ref(25)
const chargement = ref(true)
const erreur = ref<string | null>(null)
const pages = computed(() => Math.max(1, Math.ceil(total.value / parPage.value)))

let tour = 0
async function charger() {
  const moi = ++tour
  chargement.value = true
  try {
    const r = await api.lister(file.value, q.value.trim(), page.value)
    if (moi !== tour) return
    sujets.value = r.sujets
    total.value = r.total
    parPage.value = r.par_page
    // La dernière ligne d'une page vient de partir : revenir d'une page.
    if (!r.sujets.length && page.value > 1) page.value = Math.min(page.value - 1, pages.value)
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
watch(file, () => { erreur.value = null; revenirAuDebut() })
let attente: ReturnType<typeof setTimeout> | undefined
watch(q, () => { clearTimeout(attente); attente = setTimeout(revenirAuDebut, 300) })
onBeforeUnmount(() => clearTimeout(attente))

// ── Décisions ────────────────────────────────────────────────
const enCours = ref(false)
async function agir(action: () => Promise<unknown>, apres?: () => void) {
  enCours.value = true
  erreur.value = null
  try {
    await action()
    apres?.()
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'L’action a échoué.'
  }
  finally {
    enCours.value = false
  }
}

const aRefuser = ref<SujetFactcheckAdmin | null>(null)
const motif = ref('')

const aModifier = ref<SujetFactcheckAdmin | null>(null)
const fiche = reactive<FicheFactcheck>({ phrase: '', verdict: 'faux', reponse: '', detail: '', source_nom: '', source_lien: '' })
function ouvrir(s: SujetFactcheckAdmin) {
  erreur.value = null
  Object.assign(fiche, {
    phrase: s.phrase,
    verdict: s.verdict && s.verdict in VERDICTS ? s.verdict : 'faux',
    reponse: s.reponse ?? '',
    detail: s.detail ?? '',
    source_nom: s.source_nom ?? '',
    source_lien: s.source_lien ?? '',
  })
  aModifier.value = s
}
/** Changer la phrase ou le verdict retire « Le mot qui ment », écrit pour elle. */
const perdLeMot = computed(() => !!aModifier.value?.morceaux
  && (fiche.phrase.trim() !== aModifier.value.phrase || fiche.verdict !== 'faux'))

const verdict = (v: string | null) => (v && v in VERDICTS ? VERDICTS[v as VerdictFactcheck] : 'Sans verdict')
const lienSur = (l: string | null) => (l?.startsWith('https://') ? l : null)
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Afrofactcheck : sujets et jeux"
      sous-titre="L’agent compare chaque sujet de membre aux jeux déjà vérifiés. Dans le doute, c’est ici que l’on tranche."
    />

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <div role="tablist" class="tabs tabs-bordered">
        <button
          v-for="f in FILES" :key="f.cle" type="button" role="tab" class="tab"
          :class="{ 'tab-active': file === f.cle }" :aria-selected="file === f.cle" @click="file = f.cle"
        >
          {{ f.nom }}
        </button>
      </div>
      <input v-model="q" type="search" class="input input-bordered input-sm ms-auto w-full sm:w-64" placeholder="Chercher une phrase" aria-label="Chercher une phrase">
    </div>

    <p v-if="erreur && !aModifier && !aRefuser" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>

    <div v-if="chargement && !sujets.length" class="space-y-2">
      <div v-for="n in 4" :key="n" class="skeleton h-24 w-full" />
    </div>
    <p v-else-if="!sujets.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">
      {{ q ? 'Aucune phrase ne correspond.' : FILES.find(f => f.cle === file)?.vide }}
    </p>
    <ul v-else class="space-y-3">
      <li v-for="s in sujets" :key="s.id" class="rounded border border-base-300 bg-base-100 p-4">
        <div class="flex flex-wrap items-center gap-2 text-sm text-base-content/70">
          <span class="badge badge-outline">{{ verdict(s.verdict) }}</span>
          <span v-if="s.origine === 'membre' && s.controle" class="badge" :class="CONTROLES[s.controle]?.[1]">{{ CONTROLES[s.controle]?.[0] }}</span>
          <span v-if="s.source_a_remplacer" class="badge badge-warning">Source à remplacer</span>
          <span>{{ $t(cleTheme(s.theme)) }}</span>
          <span v-if="s.pays?.length">{{ s.pays.map(iso => nomPaysMonde(iso, 'fr-FR')).join(', ') }}</span>
          <span v-if="s.auteur">par {{ s.auteur }}</span>
          <span v-if="s.code" class="ms-auto tabular-nums">{{ s.code }}</span>
        </div>
        <p class="mt-2 font-semibold">« {{ s.phrase }} »</p>
        <p class="mt-1 text-sm">{{ s.reponse || 'Pas encore de réponse.' }}</p>
        <p v-if="s.detail" class="mt-1 text-sm text-base-content/70">{{ s.detail }}</p>
        <p class="mt-1 text-sm">
          Source :
          <a v-if="lienSur(s.source_lien)" :href="s.source_lien!" target="_blank" rel="noopener noreferrer nofollow" class="link break-all">{{ s.source_nom || s.source_lien }}</a>
          <span v-else class="text-base-content/60">{{ s.source_nom || 'aucune' }}</span>
        </p>
        <p v-if="s.proche" class="mt-1 text-sm text-base-content/70">Jeu vérifié le plus proche : « {{ s.proche }} »</p>
        <p v-if="s.controle_detail?.note" class="mt-1 text-sm text-base-content/70">Note de l’agent : {{ s.controle_detail.note }}</p>

        <div v-if="modifiable" class="mt-3 flex flex-wrap gap-2">
          <template v-if="file === 'relecture'">
            <button type="button" class="btn btn-primary btn-sm" :disabled="enCours" @click="agir(() => api.accepter(s.id))">Publier</button>
            <button type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="aRefuser = s; motif = ''; erreur = null">Refuser</button>
          </template>
          <button v-else-if="file === 'a_verifier'" type="button" class="btn btn-primary btn-sm" :disabled="enCours || s.source_a_remplacer" @click="agir(() => api.verifier(s.id))">Marquer vérifié et publier</button>
          <button v-else type="button" class="btn btn-ghost btn-sm text-error" :disabled="enCours" @click="agir(() => api.retirer(s.id))">Remettre en vérification</button>
          <button type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="ouvrir(s)">Corriger</button>
        </div>
      </li>
    </ul>

    <div v-if="total > parPage" class="mt-4 flex items-center justify-between text-sm">
      <span class="tabular-nums text-base-content/70">Page {{ page }} sur {{ pages }}, {{ total }} sujets</span>
      <div class="join">
        <button type="button" class="btn join-item btn-sm" :disabled="page <= 1" @click="page--">Précédente</button>
        <button type="button" class="btn join-item btn-sm" :disabled="page >= pages" @click="page++">Suivante</button>
      </div>
    </div>

    <Teleport to="body">
      <div v-if="aRefuser" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-refus" @keydown.esc="aRefuser = null">
        <div class="modal-box max-w-md">
          <h3 id="titre-refus" class="mb-1 text-lg font-bold">Refuser ce sujet</h3>
          <p class="mb-4 text-sm text-base-content/70">Son auteur reçoit ce motif et peut corriger sa réponse.</p>
          <p v-if="erreur" role="alert" class="alert alert-error mb-3">{{ erreur }}</p>
          <textarea v-model="motif" rows="3" maxlength="400" class="textarea textarea-bordered w-full" aria-label="Motif du refus" placeholder="Ex. : la source ne dit pas cela." />
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="aRefuser = null">Annuler</button>
            <button type="button" class="btn btn-error" :disabled="motif.trim().length < 5 || enCours" @click="agir(() => api.refuser(aRefuser!.id, motif.trim()), () => { aRefuser = null })">Refuser</button>
          </div>
        </div>
        <div class="modal-backdrop" @click="aRefuser = null" />
      </div>

      <div v-if="aModifier" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-fiche" @keydown.esc="aModifier = null">
        <form class="modal-box max-w-xl space-y-3" @submit.prevent="agir(() => api.modifier(aModifier!.id, { ...fiche }), () => { aModifier = null })">
          <h3 id="titre-fiche" class="text-lg font-bold">Corriger la fiche</h3>
          <p v-if="erreur" role="alert" class="alert alert-error">{{ erreur }}</p>
          <label class="block text-sm">La phrase
            <textarea v-model="fiche.phrase" rows="2" minlength="10" maxlength="200" required class="textarea textarea-bordered mt-1 w-full" />
          </label>
          <label class="block text-sm">Le verdict
            <select v-model="fiche.verdict" class="select select-bordered mt-1 w-full">
              <option v-for="(nom, cle) in VERDICTS" :key="cle" :value="cle">{{ nom }}</option>
            </select>
          </label>
          <p v-if="perdLeMot" class="text-sm text-warning">« Le mot qui ment » a été écrit pour l’ancienne phrase : ce jeu sera retiré du sujet.</p>
          <label class="block text-sm">La réponse
            <textarea v-model="fiche.reponse" rows="3" required class="textarea textarea-bordered mt-1 w-full" />
          </label>
          <label class="block text-sm">Pour aller plus loin
            <textarea v-model="fiche.detail" rows="2" class="textarea textarea-bordered mt-1 w-full" />
          </label>
          <label class="block text-sm">Nom de la source
            <input v-model="fiche.source_nom" class="input input-bordered mt-1 w-full">
          </label>
          <label class="block text-sm">Lien de la source
            <input v-model="fiche.source_lien" type="url" placeholder="https://" class="input input-bordered mt-1 w-full">
          </label>
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="aModifier = null">Annuler</button>
            <button type="submit" class="btn btn-primary" :disabled="enCours">Enregistrer</button>
          </div>
        </form>
        <div class="modal-backdrop" @click="aModifier = null" />
      </div>
    </Teleport>
  </div>
</template>
