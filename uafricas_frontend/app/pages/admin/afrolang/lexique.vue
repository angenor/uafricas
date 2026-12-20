<script setup lang="ts">
import type { FilterDefinition, TableColumn } from '~/types/admin'
import { lireFiltresAdresse } from '~/utils/filtresAdresse'

/**
 * Lexique Afrolang : chaque mot proposé est jugé seul, dans sa langue. Le
 * filtre « Langue » sert à ne relire que celles qu'on connaît. Un mot publié
 * par erreur se retire avec le même motif qu'un refus.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Lexique Afrolang, Admin' })

interface MotAModerer {
  id: string
  signification: string
  langue: string
  mot: string
  prononciation: string | null
  exemple: string | null
  etat: 'en_attente' | 'valide' | 'refuse'
  auteur_id: string | null
  auteur_nom: string | null
  created_at: string
  motif_refus: string | null
  decide_at: string | null
  decide_par_nom: string | null
}

const { adminFetch, listerPagine, appliquerAChacun, pagination, loading, error, allerPage, reinitialiserPagination } = useAdmin()
const { rafraichir: rafraichirFiles } = useAdminATraiter()

const mots = ref<MotAModerer[]>([])
const filtres = reactive({ recherche: '', langue: '', etat: '' })
lireFiltresAdresse(useRoute().query, filtres, ['recherche', 'langue', 'etat'])

const filterDefs: FilterDefinition[] = [
  { key: 'recherche', label: 'Recherche', type: 'text', placeholder: 'Mot, signification, auteur…' },
  { key: 'langue', label: 'Langue', type: 'text', placeholder: 'Wolof, Lingala…' },
  { key: 'etat', label: 'État', type: 'select', placeholder: 'À valider', options: [
    { label: 'Publiés', value: 'valide' },
    { label: 'Refusés ou retirés', value: 'refuse' },
  ] },
]

const enAttente = computed(() => !filtres.etat)
const date = (v: string | null) => (v ? new Date(v).toLocaleDateString('fr-FR') : '')
const colonnes = computed<TableColumn[]>(() => [
  { key: 'mot', label: 'Mot' },
  { key: 'langue', label: 'Langue', width: 'w-36' },
  { key: 'signification', label: 'Signification' },
  { key: 'auteur_nom', label: 'Proposé par', width: 'w-40' },
  { key: 'created_at', label: 'Proposé le', width: 'w-28', format: date },
  ...(enAttente.value ? [] : [{ key: 'decide_at', label: 'Décision', width: 'w-56' }]),
])
const VIDES: Record<string, string> = {
  '': 'Aucun mot n\'attend de validation.',
  valide: 'Aucun mot publié.',
  refuse: 'Aucun mot refusé.',
}

const selection = ref<string[]>([])
const charger = async () => {
  selection.value = []
  const r = await listerPagine<MotAModerer>('/api/admin/afrolang/lexique', { ...filtres })
  if (r) mots.value = r.data
}
const rechercher = () => { reinitialiserPagination(); charger() }
const reinitialiser = () => {
  Object.assign(filtres, { recherche: '', langue: '', etat: '' })
  rechercher()
}
onMounted(charger)
watch([() => pagination.page, () => pagination.parPage], charger)

// ── Décisions, une par une ou groupées ─────────────────────
const MOTIF_MIN = 5
const MOTIFS_PRETS = [
  'Le mot ne correspond pas à cette signification.',
  'Ce mot n\'appartient pas à la langue indiquée.',
  'L\'orthographe est à revoir.',
  'La signification n\'est pas assez précise.',
]
const enCours = ref(false)
const bilanAffiche = ref<{ texte: string, echec: boolean } | null>(null)
const aRefuser = ref<MotAModerer[]>([])
const motif = ref('')

const decider = async (ids: string[], verbe: string, action: (id: string) => Promise<unknown>) => {
  enCours.value = true
  bilanAffiche.value = null
  const { reussis, echecs } = await appliquerAChacun(ids, action)
  const n = reussis.length
  const s = n > 1 ? 's' : ''
  bilanAffiche.value = {
    texte: `${n} mot${s} ${verbe}${s}${echecs.length ? ` ; ${echecs.length} en échec (${echecs[0]!.erreur})` : ''}.`,
    echec: echecs.length > 0,
  }
  enCours.value = false
  rafraichirFiles(true)
  await charger()
}

const valider = (ids: string[]) =>
  decider(ids, 'publié', id => adminFetch(`/api/admin/afrolang/lexique/${id}/valider`, { method: 'POST' }))

const ouvrirRefus = (cibles: MotAModerer[]) => {
  aRefuser.value = cibles
  motif.value = ''
}
const refuser = async () => {
  const texte = motif.value.trim()
  if (texte.length < MOTIF_MIN || !aRefuser.value.length) return
  const retrait = aRefuser.value[0]!.etat === 'valide'
  const ids = aRefuser.value.map(m => m.id)
  await decider(ids, retrait ? 'retiré' : 'refusé', id =>
    adminFetch(`/api/admin/afrolang/lexique/${id}/refuser`, { method: 'POST', body: { motif: texte } }))
  aRefuser.value = []
}
const titreRefus = computed(() => {
  const [premier, ...autres] = aRefuser.value
  if (!premier) return ''
  const verbe = premier.etat === 'valide' ? 'Retirer' : 'Refuser'
  return autres.length ? `${verbe} ces ${autres.length + 1} mots ?` : `${verbe} « ${premier.mot} » (${premier.langue}) ?`
})
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Lexique Afrolang"
      sous-titre="Mots proposés par les membres. Rien ne paraît avant votre validation ; filtrez par langue pour ne juger que celles que vous connaissez."
    />

    <AdminFilters v-model="filtres" :filtres="filterDefs" @rechercher="rechercher" @reinitialiser="reinitialiser" />

    <p
      v-if="bilanAffiche"
      class="mb-3 text-sm font-semibold"
      :class="bilanAffiche.echec ? 'text-error' : 'text-success'"
      :role="bilanAffiche.echec ? 'alert' : 'status'"
    >
      {{ bilanAffiche.texte }}
    </p>

    <AdminDataTable
      v-model:selection="selection"
      :colonnes="colonnes"
      :donnees="mots"
      :pagination="pagination"
      :loading="loading"
      :erreur="error"
      :selectable="enAttente"
      :vide="VIDES[filtres.etat]"
      @aller-page="allerPage"
      @reessayer="charger"
    >
      <template #cell-mot="{ item }">
        <p class="font-semibold">
          {{ item.mot }}
          <span v-if="item.prononciation" class="font-normal text-base-content/60">[{{ item.prononciation }}]</span>
        </p>
        <p v-if="item.exemple" class="text-sm italic text-base-content/70">{{ item.exemple }}</p>
      </template>
      <template #cell-auteur_nom="{ item }">{{ item.auteur_nom || 'Compte supprimé' }}</template>
      <template #cell-decide_at="{ item }">
        <p v-if="item.motif_refus">{{ item.motif_refus }}</p>
        <p class="text-xs text-base-content/60">{{ item.decide_par_nom }}, le {{ date(item.decide_at) }}</p>
      </template>
      <template #actions="{ item }">
        <button v-if="item.etat === 'en_attente'" type="button" class="btn btn-ghost btn-xs text-success" :disabled="enCours" @click="valider([item.id])">
          Publier
        </button>
        <button v-if="item.etat !== 'refuse'" type="button" class="btn btn-ghost btn-xs text-error" :disabled="enCours" @click="ouvrirRefus([item])">
          {{ item.etat === 'valide' ? 'Retirer' : 'Refuser' }}
        </button>
      </template>
      <template #actions-groupees="{ ids }">
        <button type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="valider(ids)">
          <font-awesome-icon icon="check" /> Publier
        </button>
        <button type="button" class="btn btn-sm" :disabled="enCours" @click="ouvrirRefus(mots.filter(m => ids.includes(m.id)))">
          <font-awesome-icon icon="xmark" /> Refuser…
        </button>
      </template>
    </AdminDataTable>

    <div v-if="aRefuser.length" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-refus" @keydown.esc="aRefuser = []">
      <div class="modal-box">
        <h2 id="titre-refus" class="font-display text-lg">{{ titreRefus }}</h2>
        <p class="mt-1 text-sm text-base-content/70">Le motif est transmis à l'auteur, qui peut proposer le mot à nouveau.</p>
        <div class="mt-4 flex flex-wrap gap-2">
          <button v-for="m in MOTIFS_PRETS" :key="m" type="button" class="btn btn-xs" @click="motif = m">{{ m }}</button>
        </div>
        <label class="mt-4 block text-sm font-semibold" for="motif-refus">Motif</label>
        <textarea id="motif-refus" v-model="motif" class="textarea textarea-bordered mt-1 w-full" rows="3" maxlength="1000" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost" :disabled="enCours" @click="aRefuser = []">Annuler</button>
          <button type="button" class="btn btn-error" :disabled="enCours || motif.trim().length < MOTIF_MIN" @click="refuser">
            {{ aRefuser[0]!.etat === 'valide' ? 'Retirer' : 'Refuser' }}
          </button>
        </div>
      </div>
      <div class="modal-backdrop" @click="aRefuser = []" />
    </div>
  </div>
</template>
