<script setup lang="ts">
/**
 * Back-office : journal des points.
 *
 * Filtres immédiats (membre, action du barème, catégorie) gardés dans
 * l'adresse ; l'ajustement manuel passe par une fenêtre qui exige un motif
 * et montre le solde avant et après, puis confirme le nouveau solde renvoyé
 * par le serveur.
 */
import { ref, computed, watch, onMounted } from 'vue'
import type { TableColumn } from '~/types/admin'
import {
  useAdminEngagement,
  type AdminJournalRow,
  type AdminCategorie,
  type AdminRegle,
} from '~/composables/useAdminEngagement'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Journal des points, Administration' })

const route = useRoute()
const router = useRouter()
const { pagination } = useAdmin()
const { listerJournal, ajuster, listerCategories, listerRegles } = useAdminEngagement()

const lignes = ref<AdminJournalRow[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const categories = ref<AdminCategorie[]>([])
const regles = ref<AdminRegle[]>([])
const message = ref('')

const lire = (cle: string) => (typeof route.query[cle] === 'string' ? route.query[cle] as string : '')
const filtres = ref({ utilisateur_id: lire('membre'), type_action: lire('action'), categorie: lire('categorie') })

const libelleAction = (code: string) => regles.value.find(r => r.type_action === code)?.libelle ?? code

const reglesParCategorie = computed(() => {
  const groupes = new Map<string, AdminRegle[]>()
  for (const r of regles.value) {
    const cle = r.categorie_libelle || 'Sans catégorie'
    if (!groupes.has(cle)) groupes.set(cle, [])
    groupes.get(cle)!.push(r)
  }
  return [...groupes.entries()].map(([libelle, liste]) => ({ libelle, liste }))
})

const colonnes: TableColumn[] = [
  { key: 'created_at', label: 'Date', width: 'w-32' },
  { key: 'utilisateur_nom', label: 'Membre' },
  { key: 'type_action', label: 'Action' },
  { key: 'categorie_libelle', label: 'Catégorie' },
  { key: 'points', label: 'Points', align: 'right' },
  { key: 'reputation_delta', label: 'Réputation', align: 'right' },
  { key: 'solde_apres', label: 'Solde après', align: 'right' },
]

const charger = async () => {
  chargement.value = true
  erreur.value = null
  try {
    const res = await listerJournal({
      page: pagination.page,
      taille: pagination.parPage,
      utilisateur_id: filtres.value.utilisateur_id || undefined,
      type_action: filtres.value.type_action || undefined,
      categorie: filtres.value.categorie || undefined,
    })
    lignes.value = res.elements
    pagination.total = res.total
    pagination.totalPages = Math.max(1, Math.ceil(res.total / pagination.parPage))
  } catch {
    erreur.value = 'Le journal n\'a pas pu être chargé.'
  } finally {
    chargement.value = false
  }
}

onMounted(async () => {
  ;[categories.value, regles.value] = await Promise.all([
    listerCategories().catch(() => []),
    listerRegles().catch(() => []),
  ])
  await charger()
})

watch(() => [pagination.page, pagination.parPage], charger)

// Un filtre changé repart de la première page et s'écrit dans l'adresse
watch(filtres, (f) => {
  router.replace({
    query: {
      ...route.query,
      membre: f.utilisateur_id || undefined,
      action: f.type_action || undefined,
      categorie: f.categorie || undefined,
    },
  })
  if (pagination.page !== 1) pagination.page = 1
  else charger()
}, { deep: true })

const filtresActifs = computed(() => Object.values(filtres.value).some(Boolean))
const effacer = () => { filtres.value = { utilisateur_id: '', type_action: '', categorie: '' } }

const formaterDate = (iso: string) =>
  new Date(iso).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', year: '2-digit', hour: '2-digit', minute: '2-digit' })
const nombre = (n: number) => n.toLocaleString('fr-FR')

// ── Ajustement manuel ───────────────────────────────────────────────────────

const fenetre = ref<HTMLDialogElement | null>(null)
const MOTIF_MIN = 5
const ajust = ref({ utilisateur_id: '', points: 0, reputation_delta: 0, motif: '' })
const membre = ref<{ nom?: string, prenom?: string } | null>(null)
/** Dernier solde connu du membre choisi, lu dans le journal ; nul = jamais crédité */
const soldeActuel = ref<number | null>(null)
const lectureSolde = ref(false)
const erreurAjust = ref('')
const envoi = ref(false)
/** Solde renvoyé par le serveur après l'ajustement : la fenêtre le confirme */
const soldeFinal = ref<number | null>(null)

const nomMembre = computed(() => [membre.value?.prenom, membre.value?.nom].filter(Boolean).join(' ') || 'Le membre')

const ouvrirAjustement = () => {
  ajust.value = { utilisateur_id: filtres.value.utilisateur_id, points: 0, reputation_delta: 0, motif: '' }
  erreurAjust.value = ''
  soldeFinal.value = null
  fenetre.value?.showModal()
}

watch(() => ajust.value.utilisateur_id, async (id) => {
  soldeActuel.value = null
  if (!id) return
  lectureSolde.value = true
  try {
    const res = await listerJournal({ utilisateur_id: id, page: 1, taille: 1 })
    soldeActuel.value = res.elements[0]?.solde_apres ?? 0
  } catch {
    soldeActuel.value = null
  } finally {
    lectureSolde.value = false
  }
})

const soldePrevu = computed(() => soldeActuel.value == null ? null : soldeActuel.value + (Number(ajust.value.points) || 0))

const pretAEnvoyer = computed(() =>
  !!ajust.value.utilisateur_id
  && ((Number(ajust.value.points) || 0) !== 0 || (Number(ajust.value.reputation_delta) || 0) !== 0)
  && ajust.value.motif.trim().length >= MOTIF_MIN,
)

const appliquer = async () => {
  if (!pretAEnvoyer.value) return
  envoi.value = true
  erreurAjust.value = ''
  try {
    soldeFinal.value = await ajuster(
      ajust.value.utilisateur_id,
      Number(ajust.value.points) || 0,
      Number(ajust.value.reputation_delta) || 0,
      ajust.value.motif.trim(),
    )
    message.value = `${nomMembre.value} : solde porté à ${nombre(soldeFinal.value)} points.`
    setTimeout(() => { message.value = '' }, 4000)
    await charger()
  } catch (e) {
    erreurAjust.value = (e as { data?: { error?: string } })?.data?.error || 'L\'ajustement a échoué.'
  } finally {
    envoi.value = false
  }
}
</script>

<template>
  <div class="space-y-5 p-6">
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <h1 class="text-2xl font-bold">Journal des points</h1>
        <p class="text-sm text-base-content/70">Chaque point gagné ou retiré, avec le solde qui en résulte.</p>
      </div>
      <div class="flex gap-2">
        <NuxtLink to="/admin/engagement/regles" class="btn btn-sm btn-ghost">Barème</NuxtLink>
        <button class="btn btn-sm btn-primary" @click="ouvrirAjustement">
          <font-awesome-icon icon="fa-solid fa-sliders" /> Ajuster un solde
        </button>
      </div>
    </div>

    <div v-if="message" role="status" class="alert alert-success py-2 text-sm">{{ message }}</div>

    <div class="flex flex-wrap items-end gap-2">
      <AdminSelecteurMembre v-model="filtres.utilisateur_id" libelle="Filtrer par membre" placeholder="Tous les membres" />
      <select v-model="filtres.type_action" class="select select-sm select-bordered w-64" aria-label="Action">
        <option value="">Toutes les actions</option>
        <optgroup v-for="g in reglesParCategorie" :key="g.libelle" :label="g.libelle">
          <option v-for="r in g.liste" :key="r.id" :value="r.type_action">{{ r.libelle }}</option>
        </optgroup>
      </select>
      <select v-model="filtres.categorie" class="select select-sm select-bordered w-48" aria-label="Catégorie">
        <option value="">Toutes les catégories</option>
        <option v-for="c in categories" :key="c.id" :value="c.code">{{ c.libelle }}</option>
      </select>
      <button v-if="filtresActifs" type="button" class="btn btn-sm btn-ghost" @click="effacer">Tout effacer</button>
    </div>

    <AdminDataTable
      :colonnes="colonnes"
      :donnees="lignes"
      :pagination="pagination"
      :loading="chargement"
      :erreur="erreur"
      :vide="filtresActifs ? 'Aucun mouvement pour ces filtres.' : 'Aucun mouvement de points pour l\'instant.'"
      @aller-page="(p: number) => (pagination.page = p)"
      @reessayer="charger"
    >
      <template #cell-created_at="{ item }">
        <span class="whitespace-nowrap text-xs tabular-nums">{{ formaterDate(item.created_at) }}</span>
      </template>
      <template #cell-utilisateur_nom="{ item }">
        <button
          type="button"
          class="link-hover text-start"
          :title="`Voir les mouvements de ${item.utilisateur_nom || 'ce membre'}`"
          @click="filtres.utilisateur_id = item.utilisateur_id"
        >{{ item.utilisateur_nom || 'Membre supprimé' }}</button>
      </template>
      <template #cell-type_action="{ item }">
        <span>{{ libelleAction(item.type_action) }}</span>
        <span v-if="item.plafond_atteint" class="badge badge-warning badge-xs ms-1" title="La limite de la règle a écrêté ce crédit">limite atteinte</span>
      </template>
      <template #cell-categorie_libelle="{ item }">
        <span class="text-xs">{{ item.categorie_libelle || '-' }}</span>
      </template>
      <template #cell-points="{ item }">
        <span class="font-semibold" :class="item.points > 0 ? 'text-success' : item.points < 0 ? 'text-error' : 'text-base-content/40'">
          {{ signe(item.points) }}
        </span>
      </template>
      <template #cell-reputation_delta="{ item }">
        <span :class="{ 'text-base-content/40': item.reputation_delta === 0 }">{{ signe(item.reputation_delta) }}</span>
      </template>
      <template #cell-solde_apres="{ item }">{{ nombre(item.solde_apres) }}</template>
    </AdminDataTable>

    <!-- ─── Ajustement manuel ─── -->
    <dialog ref="fenetre" class="modal" aria-labelledby="titre-ajustement">
      <div class="modal-box max-w-lg">
        <h2 id="titre-ajustement" class="text-lg font-bold">Ajuster un solde</h2>

        <div v-if="soldeFinal != null" class="mt-4 space-y-3">
          <p role="status" class="alert alert-success py-2 text-sm">
            Ajustement appliqué. {{ nomMembre }} a maintenant {{ nombre(soldeFinal) }} points.
          </p>
          <div class="modal-action">
            <button type="button" class="btn btn-sm btn-primary" @click="fenetre?.close()">Fermer</button>
          </div>
        </div>

        <form v-else class="mt-4 space-y-4" @submit.prevent="appliquer">
          <div class="flex flex-col gap-1">
            <span class="text-sm font-semibold">Membre</span>
            <AdminSelecteurMembre v-model="ajust.utilisateur_id" libelle="Membre à ajuster" @choisi="(m: any) => membre = m" />
          </div>
          <div class="grid grid-cols-2 gap-3">
            <label class="flex flex-col gap-1">
              <span class="text-sm font-semibold">Points</span>
              <input v-model.number="ajust.points" type="number" class="input input-bordered tabular-nums">
              <span class="text-xs text-base-content/60">Négatif : retire des points.</span>
            </label>
            <label class="flex flex-col gap-1">
              <span class="text-sm font-semibold">Réputation</span>
              <input v-model.number="ajust.reputation_delta" type="number" class="input input-bordered tabular-nums">
            </label>
          </div>
          <label class="flex flex-col gap-1">
            <span class="text-sm font-semibold">Motif</span>
            <input v-model="ajust.motif" class="input input-bordered" placeholder="ex. Points d'un concours mal crédités">
            <span class="text-xs text-base-content/60">Gardé dans le journal d'audit ({{ MOTIF_MIN }} caractères au moins).</span>
          </label>

          <p v-if="ajust.utilisateur_id" class="rounded-box bg-base-200 px-3 py-2 text-sm tabular-nums" aria-live="polite">
            <template v-if="lectureSolde">Lecture du solde…</template>
            <template v-else-if="soldeActuel != null">
              Solde actuel {{ nombre(soldeActuel) }} points → après l'ajustement
              <strong>{{ nombre(soldePrevu ?? 0) }}</strong>
              <span v-if="(soldePrevu ?? 0) < 0" class="block text-xs text-warning">Le solde deviendrait négatif.</span>
            </template>
          </p>

          <p v-if="erreurAjust" role="alert" class="text-sm text-error">{{ erreurAjust }}</p>

          <div class="modal-action">
            <button type="button" class="btn btn-sm btn-ghost" @click="fenetre?.close()">Annuler</button>
            <button type="submit" class="btn btn-sm btn-primary" :disabled="!pretAEnvoyer || envoi">
              <span v-if="envoi" class="loading loading-spinner loading-xs" />
              Appliquer
            </button>
          </div>
        </form>
      </div>
      <form method="dialog" class="modal-backdrop"><button>Fermer</button></form>
    </dialog>
  </div>
</template>
