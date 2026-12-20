<script setup lang="ts">
import type { FilterDefinition, TableColumn } from '~/types/admin'

/**
 * Ce que les membres déposent dans les salles Afrolang. Tout paraît aussitôt ;
 * la modération relit ici et retire ce qui n'a pas sa place, motif à l'appui.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Publications des salles Afrolang, Admin' })

interface Publication {
  id: string
  type: 'document' | 'video_youtube' | 'lien_web'
  titre: string
  description: string | null
  url: string | null
  salle_id: string
  salle_titre: string
  auteur_id: string
  auteur_nom: string
  created_at: string
  retiree_at: string | null
  retiree_par: string | null
  motif_retrait: string | null
}

const { adminFetch, listerPagine, pagination, loading, error, allerPage, reinitialiserPagination } = useAdmin()

const publications = ref<Publication[]>([])
const filtres = reactive({ recherche: '', type: '', etat: '' })

const TYPES: Record<Publication['type'], { libelle: string, icone: string }> = {
  document: { libelle: 'Document', icone: 'file-lines' },
  video_youtube: { libelle: 'Vidéo', icone: 'film' },
  lien_web: { libelle: 'Lien', icone: 'link' },
}

const filterDefs: FilterDefinition[] = [
  { key: 'recherche', label: 'Recherche', type: 'text', placeholder: 'Titre, salle, auteur…' },
  { key: 'type', label: 'Type', type: 'select', placeholder: 'Tous', options: [
    { label: 'Document', value: 'document' },
    { label: 'Vidéo', value: 'video_youtube' },
    { label: 'Lien', value: 'lien_web' },
  ] },
  { key: 'etat', label: 'État', type: 'select', placeholder: 'Publiées', options: [
    { label: 'Retirées', value: 'retiree' },
  ] },
]

const retirees = computed(() => filtres.etat === 'retiree')
const date = (v: string) => new Date(v).toLocaleDateString('fr-FR')
const colonnes = computed<TableColumn[]>(() => [
  { key: 'titre', label: 'Publication' },
  { key: 'salle_titre', label: 'Salle', width: 'w-40' },
  { key: 'auteur_nom', label: 'Auteur', width: 'w-40' },
  { key: 'created_at', label: 'Publiée le', width: 'w-28', format: date },
  ...(retirees.value ? [{ key: 'motif_retrait', label: 'Retrait', width: 'w-64' }] : []),
])

const charger = async () => {
  const r = await listerPagine<Publication>('/api/admin/afrolang/publications', { ...filtres })
  if (r) publications.value = r.data
}
const rechercher = () => { reinitialiserPagination(); charger() }
const reinitialiser = () => {
  Object.assign(filtres, { recherche: '', type: '', etat: '' })
  rechercher()
}
onMounted(charger)
watch([() => pagination.page, () => pagination.parPage], charger)

/** Adresse à ouvrir pour juger ; rien d'autre que le web ou nos fichiers. */
const adresse = (p: Publication): string | null => {
  if (!p.url) return null
  return /^https?:\/\//i.test(p.url) ? p.url : p.url.startsWith('/uploads/') ? urlMedia(p.url) : null
}

// ── Retrait ────────────────────────────────────────────────
const MOTIF_MIN = 5
const aRetirer = ref<Publication | null>(null)
const motif = ref('')
const enCours = ref(false)
const erreurRetrait = ref<string | null>(null)
const ouvrirRetrait = (p: Publication) => {
  aRetirer.value = p
  motif.value = ''
  erreurRetrait.value = null
}
const retirer = async () => {
  if (!aRetirer.value || motif.value.trim().length < MOTIF_MIN) return
  enCours.value = true
  erreurRetrait.value = null
  try {
    await adminFetch(`/api/admin/afrolang/publications/${aRetirer.value.id}/retirer`, {
      method: 'POST',
      body: { motif: motif.value.trim() },
    })
    aRetirer.value = null
    await charger()
  }
  catch (e: any) {
    erreurRetrait.value = e?.data?.error || 'Le retrait a échoué. Réessayez.'
  }
  finally {
    enCours.value = false
  }
}
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Publications des salles"
      sous-titre="Documents, vidéos et liens déposés par les membres. Ils paraissent aussitôt ; retirez ceux qui n'ont pas leur place."
    />

    <AdminFilters v-model="filtres" :filtres="filterDefs" @rechercher="rechercher" @reinitialiser="reinitialiser" />

    <AdminDataTable
      :colonnes="colonnes"
      :donnees="publications"
      :pagination="pagination"
      :loading="loading"
      :erreur="error"
      :vide="retirees ? 'Aucune publication retirée.' : 'Aucune publication dans les salles.'"
      @aller-page="allerPage"
      @reessayer="charger"
    >
      <template #cell-titre="{ item }">
        <div class="flex items-start gap-2">
          <font-awesome-icon
            :icon="['fas', TYPES[item.type as Publication['type']].icone]"
            :title="TYPES[item.type as Publication['type']].libelle"
            class="mt-1 size-3.5 shrink-0 text-base-content/50"
          />
          <div class="min-w-0">
            <a v-if="adresse(item)" :href="adresse(item)!" target="_blank" rel="noopener noreferrer" class="link link-hover font-semibold">{{ item.titre }}</a>
            <span v-else class="font-semibold">{{ item.titre }}</span>
            <p v-if="item.description" class="line-clamp-2 text-sm text-base-content/60">{{ item.description }}</p>
          </div>
        </div>
      </template>
      <template #cell-motif_retrait="{ item }">
        <p>{{ item.motif_retrait }}</p>
        <p class="text-xs text-base-content/60">{{ item.retiree_par }}, le {{ date(item.retiree_at) }}</p>
      </template>
      <template #actions="{ item }">
        <button v-if="!item.retiree_at" type="button" class="btn btn-ghost btn-xs text-error" @click="ouvrirRetrait(item)">
          Retirer
        </button>
      </template>
    </AdminDataTable>

    <div v-if="aRetirer" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-retrait" @keydown.esc="aRetirer = null">
      <div class="modal-box">
        <h2 id="titre-retrait" class="font-display text-lg">Retirer « {{ aRetirer.titre }} » ?</h2>
        <p class="mt-1 text-sm text-base-content/70">
          La publication disparaît de la salle {{ aRetirer.salle_titre }}. {{ aRetirer.auteur_nom }} reçoit le motif.
        </p>
        <label class="mt-4 block text-sm font-semibold" for="motif-retrait">Motif</label>
        <textarea
          id="motif-retrait"
          v-model="motif"
          class="textarea textarea-bordered mt-1 w-full"
          rows="3"
          maxlength="1000"
          placeholder="Ce qui ne convient pas, en une phrase"
        />
        <p v-if="erreurRetrait" role="alert" class="mt-2 text-sm text-error">{{ erreurRetrait }}</p>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost" :disabled="enCours" @click="aRetirer = null">Annuler</button>
          <button type="button" class="btn btn-error" :disabled="enCours || motif.trim().length < MOTIF_MIN" @click="retirer">
            Retirer
          </button>
        </div>
      </div>
      <div class="modal-backdrop" @click="aRetirer = null" />
    </div>
  </div>
</template>
