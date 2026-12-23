<script setup lang="ts">
/**
 * Signalements d'Afrodiapertise : annonces (offres d'emploi, congés), fiches
 * d'experts et commentaires. Rien n'est retiré tout seul ; l'équipe ouvre la
 * fiche, puis classe le signalement, et peut retirer un commentaire du même
 * geste. Une annonce ou une fiche se refuse depuis la page elle-même (« À vérifier »
 * de l'espace, ou `/admin/experts`). Routes `GET|PUT /api/afrodiapertise/signalements`.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Signalements d\'Afrodiapertise, Admin' })

interface Signalement {
  id: string
  genre: 'besoin' | 'expert' | 'commentaire'
  fiche: string
  raison: string
  texte: string
  etat: 'nouveau' | 'traite'
  le: string
  auteur: string
  titre: string
  lien: string | null
  retire: boolean
}

const { adminFetch } = useAdmin()

const signalements = ref<Signalement[]>([])
const chargement = ref(true)
const erreur = ref<string | null>(null)
const voirTraites = ref(false)

const GENRES: Record<Signalement['genre'], string> = {
  besoin: 'Annonce',
  expert: 'Fiche d\'expert',
  commentaire: 'Commentaire',
}

const visibles = computed(() => signalements.value.filter(s => voirTraites.value || s.etat === 'nouveau'))

async function charger() {
  chargement.value = true
  erreur.value = null
  try {
    const r = await adminFetch<{ success: boolean, data: Signalement[] }>('/api/afrodiapertise/signalements')
    signalements.value = r.data || []
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'Les signalements n\'ont pas pu être chargés.'
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const enCours = ref<string | null>(null)
async function traiter(s: Signalement, retirer: boolean) {
  enCours.value = s.id
  try {
    await adminFetch(`/api/afrodiapertise/signalements/${s.id}`, { method: 'PUT', body: { retirer } })
    await charger()
  }
  catch (e: any) {
    erreur.value = e?.data?.error || 'Le signalement n\'a pas pu être classé. Réessayez.'
  }
  finally {
    enCours.value = null
  }
}
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Signalements d'Afrodiapertise"
      sous-titre="Annonces, fiches d'experts et commentaires signalés par les membres. Ouvrez la fiche, puis classez le signalement."
    />

    <label class="mb-4 flex items-center gap-2 text-sm">
      <input v-model="voirTraites" type="checkbox" class="checkbox checkbox-sm">
      Montrer aussi les signalements traités
    </label>

    <p v-if="erreur" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>

    <div v-if="chargement" class="space-y-2">
      <div v-for="n in 3" :key="n" class="skeleton h-14 w-full" />
    </div>
    <p v-else-if="!visibles.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">
      {{ voirTraites ? 'Aucun signalement.' : 'Aucun signalement à traiter.' }}
    </p>
    <div v-else class="overflow-x-auto rounded border border-base-300">
      <table class="table">
        <thead>
          <tr>
            <th>Signalé</th>
            <th class="w-48">Raison</th>
            <th class="w-40">Par</th>
            <th class="w-36">Le</th>
            <th class="w-56" />
          </tr>
        </thead>
        <tbody>
          <tr v-for="s in visibles" :key="s.id" :class="{ 'opacity-60': s.etat === 'traite' }">
            <td>
              <span class="badge badge-ghost badge-sm">{{ GENRES[s.genre] }}</span>
              <a v-if="s.lien" :href="s.lien" target="_blank" rel="noopener" class="link link-hover ms-2 font-semibold">{{ s.titre || 'Voir' }}</a>
              <span v-else class="ms-2 text-base-content/60">Fiche supprimée</span>
              <span v-if="s.retire" class="badge badge-sm ms-2">Retiré</span>
            </td>
            <td>
              <p>{{ s.raison }}</p>
              <p v-if="s.texte" class="line-clamp-2 text-sm text-base-content/60">{{ s.texte }}</p>
            </td>
            <td>{{ s.auteur }}</td>
            <td class="tabular-nums">{{ s.le }}</td>
            <td class="text-end">
              <template v-if="s.etat === 'nouveau'">
                <button
                  v-if="s.genre === 'commentaire' && !s.retire"
                  type="button"
                  class="btn btn-ghost btn-xs text-error"
                  :disabled="enCours === s.id"
                  @click="traiter(s, true)"
                >
                  Retirer le commentaire
                </button>
                <button type="button" class="btn btn-ghost btn-xs" :disabled="enCours === s.id" @click="traiter(s, false)">
                  Classer
                </button>
              </template>
              <span v-else class="text-sm text-base-content/60">Traité</span>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
