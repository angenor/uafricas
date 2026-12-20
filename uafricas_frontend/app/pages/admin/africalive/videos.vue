<script setup lang="ts">
import type { FilterDefinition, TableColumn } from '~/types/admin'
import { dureeVideo, type VideoAfricaliveAPI } from '~/composables/useVideosAfricalive'
import { lireFiltresAdresse } from '~/utils/filtresAdresse'

/**
 * Vidéos d'Africalive : rien ne paraît avant d'avoir été regardé. Le panneau lit
 * la vidéo ; la suivante s'ouvre après chaque décision. Une vidéo publiée se
 * retire avec le même motif qu'un refus, et ses fichiers sont alors effacés.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Vidéos Africalive, Admin' })

const { adminFetch, listerPagine, pagination, loading, error, allerPage, reinitialiserPagination } = useAdmin()
const { rafraichir: rafraichirFiles } = useAdminATraiter()
const { resoudre } = useVideosAfricalive()
const { themes, libelleInitiative } = useThemesAfricalive()

const videos = ref<VideoAfricaliveAPI[]>([])
const filtres = reactive({ recherche: '', theme: '', etat: '' })
lireFiltresAdresse(useRoute().query, filtres, ['recherche', 'theme', 'etat'])

const filterDefs = computed<FilterDefinition[]>(() => [
  { key: 'recherche', label: 'Recherche', type: 'text', placeholder: 'Titre, description, auteur…' },
  { key: 'theme', label: 'Thème', type: 'select', placeholder: 'Tous', options: themes.value.map(t => ({ label: t.nom, value: t.id })) },
  { key: 'etat', label: 'État', type: 'select', placeholder: 'À regarder', options: [
    { label: 'Publiées', value: 'publie' },
    { label: 'Refusées ou retirées', value: 'refuse' },
  ] },
])

const date = (v: string | null) => (v ? new Date(v).toLocaleDateString('fr-FR') : '')
const colonnes: TableColumn[] = [
  { key: 'titre', label: 'Vidéo' },
  { key: 'theme', label: 'Thème', width: 'w-48', format: (_v: string, v: VideoAfricaliveAPI) => libelleInitiative(v.theme, v.theme_autre) },
  { key: 'duree_ms', label: 'Durée', width: 'w-24', format: (v: number | null) => dureeVideo(v) || 'YouTube' },
  { key: 'auteur_nom', label: 'Proposée par', width: 'w-40' },
  { key: 'created_at', label: 'Le', width: 'w-28', format: date },
]
const VIDES: Record<string, string> = {
  '': 'Aucune vidéo n\'attend d\'être regardée.',
  publie: 'Aucune vidéo publiée.',
  refuse: 'Aucune vidéo refusée.',
}

const charger = async () => {
  const r = await listerPagine<VideoAfricaliveAPI>('/api/admin/africalive/videos', { ...filtres })
  if (r) videos.value = r.data.map(resoudre)
}
const rechercher = () => { reinitialiserPagination(); charger() }
const reinitialiser = () => { Object.assign(filtres, { recherche: '', theme: '', etat: '' }); rechercher() }
onMounted(charger)
watch([() => pagination.page, () => pagination.parPage], charger)

// ── Décision ──
const MOTIF_MIN = 5
const MOTIFS_PRETS = [
  'Le son ou l\'image ne permettent pas de suivre la vidéo.',
  'La vidéo ne montre pas de solution concrète.',
  'Des personnes apparaissent sans avoir donné leur accord.',
  'La vidéo reprend un contenu qui n\'est pas à vous.',
  'Le thème ne correspond pas à la vidéo.',
]
const ouverte = ref<VideoAfricaliveAPI | null>(null)
const refus = ref(false)
const motif = ref('')
const enCours = ref(false)
const bilan = ref<{ texte: string, echec: boolean } | null>(null)

const ouvrir = (v: VideoAfricaliveAPI | null) => {
  ouverte.value = v
  refus.value = false
  motif.value = ''
}

const decider = async (action: 'publier' | 'refuser') => {
  const video = ouverte.value
  if (!video) return
  enCours.value = true
  try {
    await adminFetch(`/api/admin/africalive/videos/${video.id}/${action}`, {
      method: 'POST',
      ...(action === 'refuser' && { body: { motif: motif.value.trim() } }),
    })
    const verbe = action === 'publier' ? 'publiée' : video.etat === 'publie' ? 'retirée' : 'refusée'
    bilan.value = { texte: `« ${video.titre} » ${verbe}.`, echec: false }
    const rang = videos.value.findIndex(v => v.id === video.id)
    rafraichirFiles(true)
    await charger()
    ouvrir(video.etat === 'en_attente' ? videos.value[Math.min(rang, videos.value.length - 1)] ?? null : null)
  }
  catch (e) {
    bilan.value = { texte: (e as { data?: { error?: string } }).data?.error?.replace(/^[^:]{1,30}:\s*/, '') || 'La décision n\'a pas été enregistrée.', echec: true }
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Vidéos Africalive"
      sous-titre="Vidéos courtes envoyées par les membres, seules ou avec une initiative. Rien ne paraît avant votre décision."
    />
    <AdminFilters v-model="filtres" :filtres="filterDefs" @rechercher="rechercher" @reinitialiser="reinitialiser" />
    <p v-if="bilan" class="mb-3 text-sm font-semibold" :class="bilan.echec ? 'text-error' : 'text-success'" :role="bilan.echec ? 'alert' : 'status'">
      {{ bilan.texte }}
    </p>

    <AdminDataTable
      :colonnes="colonnes"
      :donnees="videos"
      :pagination="pagination"
      :loading="loading"
      :erreur="error"
      :vide="VIDES[filtres.etat]"
      @aller-page="allerPage"
      @reessayer="charger"
    >
      <template #cell-titre="{ item }">
        <button type="button" class="text-start font-semibold hover:underline" @click="ouvrir(item)">{{ item.titre }}</button>
        <p v-if="item.motif_refus" class="text-sm text-base-content/70">{{ item.motif_refus }}</p>
      </template>
      <template #cell-auteur_nom="{ item }">{{ item.auteur_nom || 'Compte supprimé' }}</template>
      <template #actions="{ item }">
        <button type="button" class="btn btn-ghost btn-xs" @click="ouvrir(item)">{{ item.etat === 'en_attente' ? 'Regarder' : 'Ouvrir' }}</button>
      </template>
    </AdminDataTable>

    <AdminPanneau :ouvert="!!ouverte" largeur="lg" :titre="ouverte?.titre" :sous-titre="ouverte ? libelleInitiative(ouverte.theme, ouverte.theme_autre) : ''" @fermer="ouvrir(null)">
      <div v-if="ouverte" class="space-y-4">
        <AfricaliveLecteur v-if="ouverte.video_url && ouverte.etat !== 'refuse'" :key="ouverte.id" :url="ouverte.video_url" :titre="ouverte.titre" :poster="ouverte.vignette_url" />
        <p v-else class="text-sm text-base-content/70">Les fichiers d'une vidéo refusée sont effacés.</p>
        <p class="text-sm text-base-content/70">
          {{ [ouverte.auteur_nom || 'Compte supprimé', ouverte.ville, ouverte.pays, date(ouverte.created_at)].filter(Boolean).join(' · ') }}
        </p>
        <p class="whitespace-pre-line">{{ ouverte.description }}</p>
        <NuxtLink v-if="ouverte.africantive_id" :to="`/africantives/${ouverte.africantive_id}`" target="_blank" class="link">Initiative : {{ ouverte.africantive_titre }}</NuxtLink>
        <p v-if="ouverte.motif_refus" class="font-semibold">Motif : {{ ouverte.motif_refus }}</p>

        <template v-if="ouverte.etat !== 'refuse'">
          <div v-if="refus" class="space-y-3 border-t border-base-300 pt-4">
            <div class="flex flex-wrap gap-2">
              <button v-for="m in MOTIFS_PRETS" :key="m" type="button" class="btn btn-xs" @click="motif = m">{{ m }}</button>
            </div>
            <label class="block text-sm font-semibold" for="motif-video">Motif, transmis à l'auteur</label>
            <textarea id="motif-video" v-model="motif" class="textarea textarea-bordered w-full" rows="3" maxlength="1000" />
            <div class="flex justify-end gap-2">
              <button type="button" class="btn btn-ghost" :disabled="enCours" @click="refus = false">Annuler</button>
              <button type="button" class="btn btn-error" :disabled="enCours || motif.trim().length < MOTIF_MIN" @click="decider('refuser')">
                {{ ouverte.etat === 'publie' ? 'Retirer la vidéo' : 'Refuser la vidéo' }}
              </button>
            </div>
          </div>
          <div v-else class="flex justify-end gap-2 border-t border-base-300 pt-4">
            <button type="button" class="btn" :disabled="enCours" @click="refus = true">{{ ouverte.etat === 'publie' ? 'Retirer…' : 'Refuser…' }}</button>
            <button v-if="ouverte.etat === 'en_attente'" type="button" class="btn btn-success" :disabled="enCours" @click="decider('publier')">Publier</button>
          </div>
        </template>
      </div>
    </AdminPanneau>
  </div>
</template>
