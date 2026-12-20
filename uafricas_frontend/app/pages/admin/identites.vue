<script setup lang="ts">
import type { FilterDefinition, TableColumn } from '~/types/admin'

/**
 * Contrôle des pièces d'identité. On compare la pièce au nom et à la date de
 * naissance du compte, puis on tranche : la pièce est effacée aussitôt.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: "Pièces d'identité, Admin" })

interface Piece {
  id: string
  utilisateur_id: string
  nom: string
  prenom: string
  email: string
  date_naissance: string | null
  type_piece: 'passeport' | 'carte_identite'
  etat: 'en_attente' | 'validee' | 'refusee' | 'caduque'
  motif_refus: string | null
  decide_par: string | null
  decide_at: string | null
  created_at: string
  faces: ('recto' | 'verso')[]
}

const { adminFetch, listerPagine, pagination, loading, error, allerPage, reinitialiserPagination } = useAdmin()
const { rafraichir } = useAdminATraiter()
const userStore = useUserStore()
const apiBase = useRuntimeConfig().public.apiBaseUrl as string

const pieces = ref<Piece[]>([])
const filtres = reactive({ recherche: '', etat: '' })
const filterDefs: FilterDefinition[] = [
  { key: 'recherche', label: 'Recherche', type: 'text', placeholder: 'Nom, e-mail…' },
  { key: 'etat', label: 'État', type: 'select', placeholder: 'À contrôler', options: [
    { label: 'Validées', value: 'validee' },
    { label: 'Refusées', value: 'refusee' },
    { label: "Caduques (changement d'identité)", value: 'caduque' },
  ] },
]
const TYPES = { passeport: 'Passeport', carte_identite: "Carte d'identité" }
const date = (v: string | null) => (v ? new Date(v).toLocaleDateString('fr-FR') : '')
const colonnes = computed<TableColumn[]>(() => [
  { key: 'nom', label: 'Membre' },
  { key: 'type_piece', label: 'Pièce', width: 'w-36', format: (v: keyof typeof TYPES) => TYPES[v] },
  { key: 'created_at', label: 'Déposée le', width: 'w-28', format: date },
  ...(filtres.etat ? [{ key: 'decide_at', label: 'Décision', width: 'w-64' }] : []),
])

const charger = async () => {
  const r = await listerPagine<Piece>('/api/admin/identites', { ...filtres })
  if (r) pieces.value = r.data
}
const rechercher = () => { reinitialiserPagination(); charger() }
const reinitialiser = () => { Object.assign(filtres, { recherche: '', etat: '' }); rechercher() }
onMounted(charger)
watch([() => pagination.page, () => pagination.parPage], charger)

// ── Lecture d'une pièce ────────────────────────────────────
const ouverte = ref<Piece | null>(null)
const images = ref<{ face: string, url: string, pdf: boolean }[]>([])
const erreurPiece = ref<string | null>(null)
const lecture = ref(false)

const oublierImages = () => {
  images.value.forEach(i => URL.revokeObjectURL(i.url))
  images.value = []
}
const ouvrir = async (p: Piece) => {
  oublierImages()
  ouverte.value = p
  refus.value = false
  motif.value = ''
  erreurPiece.value = null
  lecture.value = p.faces.length > 0
  try {
    for (const face of p.faces) {
      const blob = await $fetch<Blob>(`${apiBase}/api/admin/identites/${p.id}/fichiers/${face}`, {
        responseType: 'blob', headers: { Authorization: `Bearer ${userStore.accessToken}` },
      })
      if (ouverte.value?.id !== p.id) return
      images.value.push({ face, url: URL.createObjectURL(blob), pdf: blob.type === 'application/pdf' })
    }
  }
  catch {
    erreurPiece.value = "La pièce n'a pas pu être ouverte."
  }
  finally {
    lecture.value = false
  }
}
const fermer = () => { ouverte.value = null; oublierImages() }
onBeforeUnmount(oublierImages)

// ── Décision ───────────────────────────────────────────────
const MOTIFS = [
  'La photo est illisible ou coupée.',
  'Le nom de la pièce ne correspond pas à celui du compte.',
  'La pièce est périmée.',
  "Le document n'est ni un passeport ni une carte d'identité.",
]
const refus = ref(false)
const motif = ref('')
const enCours = ref(false)
const decider = async (valider: boolean) => {
  if (!ouverte.value) return
  enCours.value = true
  erreurPiece.value = null
  try {
    await adminFetch(`/api/admin/identites/${ouverte.value.id}/decision`, {
      method: 'POST', body: { valider, motif: valider ? null : motif.value.trim() },
    })
    fermer()
    await charger()
    rafraichir(true)
  }
  catch (e: any) {
    erreurPiece.value = e?.data?.error || "La décision n'a pas été enregistrée. Réessayez."
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Pièces d'identité"
      sous-titre="Comparez la pièce au nom du compte. Elle est effacée dès votre décision, et chaque ouverture est journalisée."
    />
    <AdminFilters v-model="filtres" :filtres="filterDefs" @rechercher="rechercher" @reinitialiser="reinitialiser" />

    <AdminDataTable
      :colonnes="colonnes"
      :donnees="pieces"
      :pagination="pagination"
      :loading="loading"
      :erreur="error"
      :vide="filtres.etat ? 'Aucune pièce dans cet état.' : 'Aucune pièce à contrôler.'"
      cliquable
      @ouvrir="ouvrir"
      @aller-page="allerPage"
      @reessayer="charger"
    >
      <template #cell-nom="{ item }">
        <p class="font-semibold">{{ item.prenom }} {{ item.nom }}</p>
        <p class="text-sm text-base-content/60">{{ item.email }}</p>
      </template>
      <template #cell-decide_at="{ item }">
        <p v-if="item.motif_refus">{{ item.motif_refus }}</p>
        <p class="text-sm text-base-content/60">{{ item.decide_par }}, le {{ date(item.decide_at) }}</p>
      </template>
    </AdminDataTable>

    <AdminPanneau
      :ouvert="!!ouverte"
      largeur="lg"
      :titre="ouverte ? `${ouverte.prenom} ${ouverte.nom}` : ''"
      :sous-titre="ouverte ? TYPES[ouverte.type_piece] : ''"
      @fermer="fermer"
    >
      <div v-if="ouverte" class="space-y-5">
        <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
          <dt class="text-base-content/60">Nom</dt><dd class="font-semibold">{{ ouverte.nom }}</dd>
          <dt class="text-base-content/60">Prénom</dt><dd class="font-semibold">{{ ouverte.prenom }}</dd>
          <dt class="text-base-content/60">Né(e) le</dt><dd>{{ date(ouverte.date_naissance) || 'non renseigné' }}</dd>
        </dl>

        <div v-if="lecture" class="skeleton h-64" />
        <figure v-for="i in images" :key="i.face">
          <figcaption class="mb-1 text-sm text-base-content/60">{{ i.face === 'recto' ? 'Recto' : 'Verso' }}</figcaption>
          <iframe v-if="i.pdf" :src="i.url" :title="i.face" class="h-[70vh] w-full rounded border border-base-300" />
          <img v-else :src="i.url" :alt="`Pièce, ${i.face}`" class="w-full rounded border border-base-300">
        </figure>
        <p v-if="ouverte.etat !== 'en_attente'" class="text-sm text-base-content/70">
          La pièce a été effacée après la décision<template v-if="ouverte.decide_par"> de {{ ouverte.decide_par }}, le {{ date(ouverte.decide_at) }}</template>.
        </p>
        <p v-if="ouverte.motif_refus" class="text-sm">Motif : {{ ouverte.motif_refus }}</p>
        <p v-if="erreurPiece" role="alert" class="text-sm text-error">{{ erreurPiece }}</p>

        <div v-if="refus" class="space-y-2">
          <label for="motif-refus" class="block text-sm font-semibold">Motif, envoyé au membre</label>
          <div class="flex flex-wrap gap-2">
            <button v-for="m in MOTIFS" :key="m" type="button" class="btn btn-xs btn-outline h-auto py-1 text-start" @click="motif = m">{{ m }}</button>
          </div>
          <textarea id="motif-refus" v-model="motif" class="textarea textarea-bordered w-full" rows="3" maxlength="1000" />
          <div class="flex justify-end gap-2">
            <button type="button" class="btn btn-ghost btn-sm" @click="refus = false">Annuler</button>
            <button type="button" class="btn btn-error btn-sm" :disabled="enCours || motif.trim().length < 5" @click="decider(false)">
              {{ ouverte.etat === 'validee' ? 'Retirer la validation' : 'Refuser' }}
            </button>
          </div>
        </div>
        <div v-else-if="ouverte.etat === 'en_attente'" class="flex justify-end gap-2">
          <button type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="refus = true">Refuser…</button>
          <button type="button" class="btn btn-primary btn-sm" :disabled="enCours || !images.length" @click="decider(true)">Valider l'identité</button>
        </div>
        <div v-else-if="ouverte.etat === 'validee'" class="flex justify-end">
          <button type="button" class="btn btn-outline btn-error btn-sm" @click="refus = true">Retirer la validation…</button>
        </div>
      </div>
    </AdminPanneau>
  </div>
</template>
