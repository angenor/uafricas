<script setup lang="ts">
/**
 * Modération des répliques de la « Bataille des alliances » (feature 017) :
 * la file transversale et la fiche d'une joute partagent ce composant.
 * Une réplique gagnante d'une manche peut être versée dans Codimoi, une fois.
 */
import {
  CLASSES_ETAT_REPLIQUE,
  LIBELLES_ETAT_REPLIQUE,
  messageErreurAlliance,
  type EtatReplique,
  type RepliqueModerationAPI,
} from '~/composables/useAdminAlliances'

const props = withDefaults(defineProps<{ etat?: EtatReplique | '', jouteId?: string }>(), {
  etat: 'en_attente',
  jouteId: undefined,
})
const emit = defineEmits<{ change: [] }>()

const { listerRepliques, accepterReplique, rejeterReplique, retablirReplique, verserCodimoi } = useAdminAlliances()

const filtre = ref<EtatReplique | ''>(props.etat)
watch(() => props.etat, (v) => { filtre.value = v })

const repliques = ref<RepliqueModerationAPI[]>([])
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')
/** Réplique dont on saisit le motif de rejet. */
const rejetEnCours = ref<RepliqueModerationAPI | null>(null)
const motif = ref('')
const erreurMotif = ref('')

const charger = async () => {
  erreur.value = ''
  try {
    repliques.value = await listerRepliques({ etat: filtre.value, joute_id: props.jouteId })
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e, 'Impossible de charger les répliques.')
  }
  finally {
    chargement.value = false
  }
}
watch(filtre, charger)
watch(() => props.jouteId, charger)
onMounted(charger)

const agir = async (action: () => Promise<unknown>, texte: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    await action()
    message.value = texte
    setTimeout(() => { if (message.value === texte) message.value = '' }, 4000)
    await charger()
    emit('change')
    return true
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e)
    return false
  }
  finally {
    enCours.value = false
  }
}

const accepter = (r: RepliqueModerationAPI) =>
  agir(() => accepterReplique(r.id), 'Réplique publiée.')

const retablir = (r: RepliqueModerationAPI) =>
  agir(() => retablirReplique(r.id), 'Réplique rétablie.')

const verser = (r: RepliqueModerationAPI) => {
  if (!confirm('Verser cette réplique gagnante dans Codimoi ? Elle y deviendra une citation.')) return
  agir(() => verserCodimoi(r.id), 'Réplique versée dans Codimoi.')
}

const ouvrirRejet = (r: RepliqueModerationAPI) => {
  rejetEnCours.value = r
  motif.value = ''
  erreurMotif.value = ''
}

const confirmerRejet = async () => {
  const r = rejetEnCours.value
  const m = motif.value.trim()
  if (!r) return
  if (!m) {
    erreurMotif.value = 'Le motif du rejet est obligatoire : l\'auteur le recevra.'
    return
  }
  const ok = await agir(() => rejeterReplique(r.id, m), 'Réplique rejetée, l\'auteur est prévenu.')
  if (ok) rejetEnCours.value = null
}

const dateLisible = (iso: string) =>
  new Date(iso).toLocaleString('fr-FR', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' })

defineExpose({ charger })
</script>

<template>
  <div>
    <div class="mb-4 flex flex-wrap items-center gap-3">
      <select v-model="filtre" class="select select-bordered select-sm" aria-label="État des répliques">
        <option value="">Tous les états</option>
        <option v-for="(libelle, code) in LIBELLES_ETAT_REPLIQUE" :key="code" :value="code">{{ libelle }}</option>
      </select>
      <button type="button" class="btn btn-ghost btn-sm" :disabled="enCours" @click="charger">
        <font-awesome-icon icon="rotate-right" class="mr-1" /> Actualiser
      </button>
      <span class="ml-auto text-sm text-base-content/60">{{ repliques.length }} réplique{{ repliques.length > 1 ? 's' : '' }}</span>
    </div>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-40 w-full" />
    <p v-else-if="!repliques.length" class="py-10 text-center text-base-content/60">Aucune réplique.</p>

    <div v-else class="grid gap-4 lg:grid-cols-2">
      <article v-for="r in repliques" :key="r.id" class="card bg-base-100 shadow-sm">
        <div class="card-body gap-3 p-4">
          <div class="flex flex-wrap items-center gap-2 text-xs">
            <span class="badge badge-sm" :class="CLASSES_ETAT_REPLIQUE[r.etat]">{{ LIBELLES_ETAT_REPLIQUE[r.etat] }}</span>
            <span v-if="r.gagnante" class="badge badge-warning badge-sm">
              <font-awesome-icon icon="trophy" class="mr-1" /> gagnante
            </span>
            <span v-if="r.codimoi_id" class="badge badge-info badge-sm">versée dans Codimoi</span>
            <span v-if="r.nombre_signalements" class="badge badge-error badge-outline badge-sm">
              {{ r.nombre_signalements }} signalement{{ r.nombre_signalements > 1 ? 's' : '' }}
            </span>
            <span class="ml-auto text-base-content/60">{{ dateLisible(r.created_at) }}</span>
          </div>

          <div class="text-sm">
            <NuxtLink v-if="!jouteId" :to="`/admin/activites/joutes/${r.joute_id}`" class="link font-medium">{{ r.joute }}</NuxtLink>
            <span v-if="!jouteId"> · </span>
            <span>Manche {{ r.numero }}</span>
            <span> · camp {{ r.camp.toUpperCase() }} ({{ r.peuple }})</span>
          </div>

          <blockquote class="whitespace-pre-line rounded-lg bg-base-200 p-3 text-sm">{{ r.texte }}</blockquote>

          <audio v-if="r.audio_url" :src="urlMedia(r.audio_url) ?? undefined" controls preload="none" class="w-full" />

          <div class="flex flex-wrap items-center gap-2 text-xs text-base-content/70">
            <span>Par <strong>{{ r.auteur || 'Membre' }}</strong></span>
            <span>· {{ r.voix }} voix</span>
          </div>

          <p v-if="r.motif_rejet" class="text-xs text-error">Motif du rejet : {{ r.motif_rejet }}</p>

          <div class="card-actions justify-end">
            <button v-if="r.etat === 'en_attente'" type="button" class="btn btn-success btn-xs" :disabled="enCours" @click="accepter(r)">Accepter</button>
            <button v-if="r.etat === 'suspendue'" type="button" class="btn btn-success btn-xs" :disabled="enCours" @click="retablir(r)">Rétablir</button>
            <button v-if="r.etat !== 'rejetee'" type="button" class="btn btn-outline btn-error btn-xs" :disabled="enCours" @click="ouvrirRejet(r)">Rejeter</button>
            <button v-if="r.gagnante && !r.codimoi_id" type="button" class="btn btn-primary btn-xs" :disabled="enCours" @click="verser(r)">Verser dans Codimoi</button>
          </div>
        </div>
      </article>
    </div>

    <div v-if="rejetEnCours" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex flex-col gap-4" @submit.prevent="confirmerRejet">
        <h3 class="text-lg font-bold">Rejeter la réplique</h3>
        <p class="line-clamp-3 text-sm text-base-content/70">« {{ rejetEnCours.texte }} »</p>
        <div v-if="erreurMotif" class="alert alert-error text-sm" role="alert">{{ erreurMotif }}</div>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Motif *</span>
          <textarea v-model="motif" rows="3" required class="textarea textarea-bordered textarea-sm w-full" placeholder="Visible par l'auteur" />
        </label>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="rejetEnCours = null">Annuler</button>
          <button type="submit" class="btn btn-error btn-sm" :disabled="enCours">Rejeter</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="rejetEnCours = null" />
    </div>
  </div>
</template>
