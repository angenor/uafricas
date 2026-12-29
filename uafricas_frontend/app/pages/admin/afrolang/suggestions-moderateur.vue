<script setup lang="ts">
import type { FilterDefinition, TableColumn } from '~/types/admin'
import { lireFiltresAdresse } from '~/utils/filtresAdresse'

/**
 * Modérateurs proposés depuis la page AfroLang : un membre se propose, ou en
 * propose un autre (qui a donné son accord avant d'arriver ici). Accepter le
 * nomme modérateur attitré de la salle ; refuser lui écrit le motif.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Modérateurs proposés, Admin' })

interface ModerateurPropose {
  id: string
  salle_id: string
  salle_titre: string
  salle_pays: string | null
  salle_moderateurs: number
  candidat_id: string
  candidat_nom: string
  candidat_email: string
  candidat_photo: string | null
  candidat_salles: number
  auteur_nom: string | null
  motivation: string
  disponibilite: string | null
  etat: 'en_attente' | 'acceptee' | 'refusee'
  soumise_at: string
  motif_refus: string | null
  decide_at: string | null
  decide_par_nom: string | null
}

const { adminFetch, listerPagine, appliquerAChacun, pagination, loading, error, allerPage, reinitialiserPagination } = useAdmin()
const { rafraichir: rafraichirFiles } = useAdminATraiter()

const proposes = ref<ModerateurPropose[]>([])
const filtres = reactive({ recherche: '', etat: '' })
lireFiltresAdresse(useRoute().query, filtres, ['recherche', 'etat'])

const filterDefs: FilterDefinition[] = [
  { key: 'recherche', label: 'Recherche', type: 'text', placeholder: 'Salle, membre…' },
  { key: 'etat', label: 'État', type: 'select', placeholder: 'À examiner', options: [
    { label: 'Acceptés', value: 'acceptee' },
    { label: 'Refusés', value: 'refusee' },
  ] },
]

const enAttente = computed(() => !filtres.etat)
const date = (v: string | null) => (v ? new Date(v).toLocaleDateString('fr-FR') : '')
const colonnes = computed<TableColumn[]>(() => [
  { key: 'candidat_nom', label: 'Membre', width: 'w-56' },
  { key: 'salle_titre', label: 'Salle', width: 'w-48' },
  { key: 'motivation', label: 'Pourquoi' },
  { key: 'soumise_at', label: 'Reçu le', width: 'w-28', format: date },
  ...(enAttente.value ? [] : [{ key: 'decide_at', label: 'Décision', width: 'w-56' }]),
])
const VIDES: Record<string, string> = {
  '': 'Aucun modérateur proposé pour le moment.',
  acceptee: 'Aucune proposition acceptée.',
  refusee: 'Aucune proposition refusée.',
}
const compter = (n: number, un: string, plusieurs: string) => `${n} ${n > 1 ? plusieurs : un}`

const selection = ref<string[]>([])
const charger = async () => {
  selection.value = []
  const r = await listerPagine<ModerateurPropose>('/api/admin/afrolang/suggestions-moderateur', { ...filtres })
  if (r) proposes.value = r.data
}
const rechercher = () => { reinitialiserPagination(); charger() }
const reinitialiser = () => {
  Object.assign(filtres, { recherche: '', etat: '' })
  rechercher()
}
onMounted(charger)
watch([() => pagination.page, () => pagination.parPage], charger)

// ── Décisions, une par une ou groupées ─────────────────────
const MOTIF_MIN = 5
const MOTIFS_PRETS = [
  'Cette salle a déjà assez de modérateurs.',
  'Précisez quand vous êtes disponible et ce que vous feriez dans cette salle.',
  'Participez d\'abord à quelques séances de cette salle, puis proposez-vous à nouveau.',
]
const enCours = ref(false)
const bilanAffiche = ref<{ texte: string, echec: boolean } | null>(null)
const aRefuser = ref<ModerateurPropose[]>([])
const motif = ref('')

const decider = async (ids: string[], verbe: string, action: (id: string) => Promise<unknown>) => {
  enCours.value = true
  bilanAffiche.value = null
  const { reussis, echecs } = await appliquerAChacun(ids, action)
  const n = reussis.length
  const s = n > 1 ? 's' : ''
  bilanAffiche.value = {
    texte: `${n} proposition${s} ${verbe}${s}${echecs.length ? ` ; ${echecs.length} en échec (${echecs[0]!.erreur})` : ''}.`,
    echec: echecs.length > 0,
  }
  enCours.value = false
  rafraichirFiles(true)
  await charger()
}

const accepter = (ids: string[]) =>
  decider(ids, 'acceptée', id => adminFetch(`/api/admin/afrolang/suggestions-moderateur/${id}/accepter`, { method: 'POST', body: {} }))

const ouvrirRefus = (cibles: ModerateurPropose[]) => {
  aRefuser.value = cibles
  motif.value = ''
}
const refuser = async () => {
  const texte = motif.value.trim()
  if (texte.length < MOTIF_MIN || !aRefuser.value.length) return
  await decider(aRefuser.value.map(p => p.id), 'refusée', id =>
    adminFetch(`/api/admin/afrolang/suggestions-moderateur/${id}/refuser`, { method: 'POST', body: { motif: texte } }))
  aRefuser.value = []
}
const titreRefus = computed(() => {
  const [premier, ...autres] = aRefuser.value
  if (!premier) return ''
  return autres.length ? `Refuser ces ${autres.length + 1} propositions ?` : `Refuser ${premier.candidat_nom} pour la salle « ${premier.salle_titre} » ?`
})
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Modérateurs proposés"
      sous-titre="Membres qui veulent modérer une salle publique d'AfroLang. Accepter les ajoute aux modérateurs attitrés de la salle."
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
      :donnees="proposes"
      :pagination="pagination"
      :loading="loading"
      :erreur="error"
      :selectable="enAttente"
      :vide="VIDES[filtres.etat]"
      @aller-page="allerPage"
      @reessayer="charger"
    >
      <template #cell-candidat_nom="{ item }">
        <NuxtLink :to="`/profil/${item.candidat_id}`" target="_blank" class="link link-hover font-semibold">{{ item.candidat_nom }}</NuxtLink>
        <p class="text-xs text-base-content/60">{{ item.candidat_email }}</p>
        <p v-if="item.candidat_salles" class="text-xs text-base-content/60">Modère déjà {{ compter(item.candidat_salles, 'salle', 'salles') }}</p>
      </template>
      <template #cell-salle_titre="{ item }">
        <p class="font-semibold">{{ item.salle_titre }}</p>
        <p v-if="item.salle_pays" class="text-xs text-base-content/60">{{ item.salle_pays }}</p>
        <p class="text-xs text-base-content/60">
          {{ item.salle_moderateurs ? compter(item.salle_moderateurs, 'modérateur attitré', 'modérateurs attitrés') : 'Aucun modérateur attitré' }}
        </p>
      </template>
      <template #cell-motivation="{ item }">
        <p class="whitespace-pre-line">{{ item.motivation }}</p>
        <p v-if="item.disponibilite" class="text-xs text-base-content/70">Disponible : {{ item.disponibilite }}</p>
        <p v-if="item.auteur_nom" class="text-xs text-base-content/70">Proposé par {{ item.auteur_nom }}, avec son accord</p>
      </template>
      <template #cell-decide_at="{ item }">
        <p v-if="item.motif_refus">{{ item.motif_refus }}</p>
        <p class="text-xs text-base-content/60">{{ item.decide_par_nom }}, le {{ date(item.decide_at) }}</p>
      </template>
      <template #actions="{ item }">
        <template v-if="item.etat === 'en_attente'">
          <button type="button" class="btn btn-ghost btn-xs text-success" :disabled="enCours" @click="accepter([item.id])">Accepter</button>
          <button type="button" class="btn btn-ghost btn-xs text-error" :disabled="enCours" @click="ouvrirRefus([item])">Refuser</button>
        </template>
      </template>
      <template #actions-groupees="{ ids }">
        <button type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="accepter(ids)">
          <font-awesome-icon icon="check" /> Accepter
        </button>
        <button type="button" class="btn btn-sm" :disabled="enCours" @click="ouvrirRefus(proposes.filter(p => ids.includes(p.id)))">
          <font-awesome-icon icon="xmark" /> Refuser…
        </button>
      </template>
    </AdminDataTable>

    <div v-if="aRefuser.length" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-refus" @keydown.esc="aRefuser = []">
      <div class="modal-box">
        <h2 id="titre-refus" class="font-display text-lg">{{ titreRefus }}</h2>
        <p class="mt-1 text-sm text-base-content/70">Le motif est envoyé au membre concerné. S'il a été proposé par quelqu'un, cette personne apprend seulement que ce n'est pas retenu.</p>
        <div class="mt-4 flex flex-wrap gap-2">
          <button v-for="m in MOTIFS_PRETS" :key="m" type="button" class="btn btn-xs h-auto py-1 text-start" @click="motif = m">{{ m }}</button>
        </div>
        <label class="mt-4 block text-sm font-semibold" for="motif-refus">Motif</label>
        <textarea id="motif-refus" v-model="motif" class="textarea textarea-bordered mt-1 w-full" rows="3" maxlength="1000" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost" :disabled="enCours" @click="aRefuser = []">Annuler</button>
          <button type="button" class="btn btn-error" :disabled="enCours || motif.trim().length < MOTIF_MIN" @click="refuser">Refuser</button>
        </div>
      </div>
      <div class="modal-backdrop" @click="aRefuser = []" />
    </div>
  </div>
</template>
