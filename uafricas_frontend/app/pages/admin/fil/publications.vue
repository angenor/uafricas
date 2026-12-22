<script setup lang="ts">
import { NOMS_RESEAUX } from '~/utils/liensVideo'
import { preparerPublication, type Publication } from '~/composables/usePublications'

/**
 * Relecture des publications libres du fil (étape 3). Les trois premières
 * publications d'un membre attendent ici avant de paraître (décision n° 6),
 * comme celles que plus de 10 signalements ont suspendues. Publier les fait
 * paraître ; refuser exige un motif, transmis à l'auteur.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Publications du fil, Admin' })

type AModerer = Publication & { nombre_signalements: number, motifs: string[] }

const config = useRuntimeConfig()
const apiBase = config.public.apiBaseUrl as string
const { adminFetch } = useAdmin()
const { rafraichir: rafraichirFiles } = useAdminATraiter()
const route = useRoute()

const etat = ref<'relecture' | 'suspendue'>(route.query.etat === 'suspendue' ? 'suspendue' : 'relecture')
const liste = ref<AModerer[]>([])
const chargement = ref(false)
const erreur = ref('')
const bilan = ref<{ texte: string, echec: boolean } | null>(null)
const enCours = ref(false)

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    const r = await adminFetch<{ data: AModerer[] }>(`/api/admin/fil/publications?etat=${etat.value}`)
    liste.value = (r?.data ?? []).map(p => ({ ...p, ...preparerPublication(p, apiBase) }))
  }
  catch (e) {
    erreur.value = (e as Error).message || 'La liste n\'a pas pu être lue.'
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)
watch(etat, (e) => {
  navigateTo({ query: { ...route.query, etat: e === 'relecture' ? undefined : e } }, { replace: true })
  charger()
})

const date = (v: string) => new Date(v).toLocaleString('fr-FR', { dateStyle: 'medium', timeStyle: 'short' })
const nom = (p: AModerer) => [p.auteur.prenom, p.auteur.nom].filter(Boolean).join(' ') || 'Compte supprimé'
const AUDIENCES: Record<string, string> = { public: 'Public', amis: 'Ses amis', moi: 'Lui seul', choix: 'Personnes choisies' }

const decider = async (p: AModerer, decision: 'publier' | 'refuser', motif?: string) => {
  enCours.value = true
  bilan.value = null
  try {
    await adminFetch(`/api/admin/fil/publications/${p.id}/decision`, { method: 'PUT', body: { decision, motif } })
    bilan.value = { texte: decision === 'publier' ? `La publication de ${nom(p)} est parue.` : `La publication de ${nom(p)} est refusée ; le motif lui est transmis.`, echec: false }
    liste.value = liste.value.filter(x => x.id !== p.id)
    rafraichirFiles(true)
  }
  catch (e) {
    bilan.value = { texte: (e as Error).message || 'La décision n\'a pas été enregistrée.', echec: true }
  }
  finally {
    enCours.value = false
  }
}

// ── Refus motivé ─────────────────────────────────────────────
const MOTIF_MIN = 5
const MOTIFS_PRETS = [
  'Propos blessants ou haineux.',
  'Information fausse ou trompeuse.',
  'Publicité ou arnaque.',
  'Image choquante ou violente.',
  'Atteinte à la vie privée d\'une personne.',
]
const aRefuser = ref<AModerer | null>(null)
const motif = ref('')
const refuser = async () => {
  if (!aRefuser.value || motif.value.trim().length < MOTIF_MIN) return
  await decider(aRefuser.value, 'refuser', motif.value.trim())
  aRefuser.value = null
  motif.value = ''
}
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Publications du fil"
      sous-titre="Les trois premières publications d'un membre, et celles que les signalements ont suspendues. Rien de ce qui attend ici n'est visible des autres membres."
    />

    <div role="tablist" class="tabs tabs-boxed mb-4 inline-flex">
      <button type="button" role="tab" class="tab" :class="{ 'tab-active': etat === 'relecture' }" :aria-selected="etat === 'relecture'" @click="etat = 'relecture'">
        À relire
      </button>
      <button type="button" role="tab" class="tab" :class="{ 'tab-active': etat === 'suspendue' }" :aria-selected="etat === 'suspendue'" @click="etat = 'suspendue'">
        Suspendues
      </button>
    </div>

    <p v-if="bilan" class="mb-3 text-sm font-semibold" :class="bilan.echec ? 'text-error' : 'text-success'" :role="bilan.echec ? 'alert' : 'status'">
      {{ bilan.texte }}
    </p>

    <div v-if="chargement" class="flex flex-col gap-3">
      <div v-for="n in 3" :key="n" class="h-40 animate-pulse rounded-lg bg-base-200" />
    </div>
    <div v-else-if="erreur" class="alert alert-error">
      <span>{{ erreur }}</span>
      <button type="button" class="btn btn-sm" @click="charger">Réessayer</button>
    </div>
    <p v-else-if="!liste.length" class="rounded-lg border border-base-300 p-8 text-center text-base-content/70">
      {{ etat === 'relecture' ? 'Aucune publication n\'attend de relecture.' : 'Aucune publication suspendue.' }}
    </p>

    <ul v-else class="flex flex-col gap-4">
      <li v-for="p in liste" :key="p.id" class="card border border-base-300 bg-base-100">
        <div class="card-body gap-3">
          <div class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
            <NuxtLink :to="`/profil/${p.auteur.id}`" target="_blank" class="font-semibold hover:underline">{{ nom(p) }}</NuxtLink>
            <span class="text-sm text-base-content/60">{{ date(p.created_at) }}</span>
            <span class="badge badge-ghost">{{ AUDIENCES[p.audience] }}</span>
            <span v-if="p.pays" class="badge badge-ghost">{{ p.pays.nom }}</span>
            <span v-if="p.nombre_signalements" class="badge badge-warning">{{ p.nombre_signalements }} signalement{{ p.nombre_signalements > 1 ? 's' : '' }}</span>
          </div>

          <p v-if="p.texte" class="whitespace-pre-line">{{ p.texte }}</p>

          <div v-if="p.medias.some(m => m.sorte === 'photo')" class="grid grid-cols-2 gap-2 sm:grid-cols-4">
            <template v-for="(m, i) in p.medias" :key="i">
              <figure v-if="m.sorte === 'photo'" class="overflow-hidden rounded">
                <img :src="m.url" :alt="m.alt || ''" class="aspect-square w-full object-cover">
                <figcaption v-if="m.alt" class="mt-1 text-xs text-base-content/70">{{ m.alt }}</figcaption>
              </figure>
            </template>
          </div>
          <template v-for="(m, i) in p.medias" :key="`v${i}`">
            <video v-if="m.sorte === 'video' && m.prete && m.url" :src="m.url" :poster="m.affiche ?? undefined" controls preload="metadata" class="max-h-80 rounded bg-black" />
            <p v-else-if="m.sorte === 'video'" class="text-sm text-base-content/70">Vidéo en cours de conversion.</p>
            <a v-else-if="m.sorte === 'lien'" :href="m.url" target="_blank" rel="noopener noreferrer" class="link">
              Vidéo {{ NOMS_RESEAUX[m.reseau] }} : {{ m.url }}
            </a>
          </template>

          <div v-if="p.motifs.length" class="rounded bg-base-200 p-3 text-sm">
            <p class="font-semibold">Motifs des signalements</p>
            <ul class="list-disc ps-5">
              <li v-for="(m, i) in p.motifs" :key="i">{{ m }}</li>
            </ul>
          </div>

          <div class="card-actions justify-end">
            <button type="button" class="btn btn-sm" :disabled="enCours" @click="aRefuser = p; motif = ''">
              <font-awesome-icon icon="xmark" /> Refuser…
            </button>
            <button type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="decider(p, 'publier')">
              <font-awesome-icon icon="check" /> {{ etat === 'suspendue' ? 'Rétablir' : 'Publier' }}
            </button>
          </div>
        </div>
      </li>
    </ul>

    <div v-if="aRefuser" class="modal modal-open" role="dialog" aria-modal="true" aria-labelledby="titre-refus" @keydown.esc="aRefuser = null">
      <div class="modal-box">
        <h2 id="titre-refus" class="font-display text-lg">Refuser la publication de {{ nom(aRefuser) }} ?</h2>
        <p class="mt-1 text-sm text-base-content/70">Le motif est transmis à l'auteur. La publication ne paraîtra pas.</p>
        <div class="mt-4 flex flex-wrap gap-2">
          <button v-for="m in MOTIFS_PRETS" :key="m" type="button" class="btn btn-xs" @click="motif = m">{{ m }}</button>
        </div>
        <label class="mt-4 block text-sm font-semibold" for="motif-refus">Motif</label>
        <textarea id="motif-refus" v-model="motif" class="textarea textarea-bordered mt-1 w-full" rows="3" maxlength="500" />
        <div class="modal-action">
          <button type="button" class="btn btn-ghost" :disabled="enCours" @click="aRefuser = null">Annuler</button>
          <button type="button" class="btn btn-error" :disabled="enCours || motif.trim().length < MOTIF_MIN" @click="refuser">Refuser</button>
        </div>
      </div>
    </div>
  </div>
</template>
