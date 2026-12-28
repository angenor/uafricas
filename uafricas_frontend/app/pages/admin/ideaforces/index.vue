<script setup lang="ts">
/**
 * La vie d'Ideaforces (migration 100) : le concours de la semaine et la
 * consultation du mois, les contenus signalés, les récompenses des sponsors,
 * les notes, alertes et études de l'Observatoire. Les idées elles-mêmes se
 * modifient dans `/admin/idea-forces`.
 */
import type {
  ContenuSignale, DocumentObservatoire, RecompenseIdeaforces, RendezVousIdeaforces, SaisieRendezVous,
} from '~/composables/useAdminVieIdeaforces'
import { THEMES } from '~/ideaforces/reference'
import { SUJETS_PAR_THEME } from '~/ideaforces/sujets'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Vie d’Ideaforces, Admin' })

const api = useAdminVieIdeaforces()
const { peut } = useAccesAdmin()
const modifiable = computed(() => peut('gouvernance.modifier'))

const VOLETS = { rendez_vous: 'Concours et consultations', signalements: 'Signalements', recompenses: 'Récompenses', documents: 'Observatoire' } as const
const volet = ref<keyof typeof VOLETS>('rendez_vous')

const rendezVous = ref<RendezVousIdeaforces[]>([])
const signalements = ref<ContenuSignale[]>([])
const recompenses = ref<RecompenseIdeaforces[]>([])
const documents = ref<DocumentObservatoire[]>([])
const etudes = ref<{ titre: string, suivis: number }[]>([])
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')

const dire = (e: any, defaut: string) =>
  (e?.data?.error || defaut).replace(/^(Validation|Conflit|Non trouv[ée]+|Erreur de validation|Acc[èe]s interdit)\s*:\s*/i, '')

async function charger() {
  chargement.value = true
  erreur.value = ''
  try {
    if (volet.value === 'rendez_vous') rendezVous.value = await api.listerRendezVous()
    else if (volet.value === 'signalements') signalements.value = await api.listerSignalements()
    else if (volet.value === 'recompenses') recompenses.value = await api.listerRecompenses()
    else ({ documents: documents.value, etudes: etudes.value } = await api.listerDocuments())
  }
  catch (e) { erreur.value = dire(e, 'La liste n’a pas pu être chargée.') }
  finally { chargement.value = false }
}
onMounted(() => watch(volet, charger, { immediate: true }))

async function faire(action: () => Promise<unknown>): Promise<boolean> {
  enCours.value = true
  erreur.value = ''
  try {
    await action()
    await charger()
    return true
  }
  catch (e) {
    erreur.value = dire(e, 'L’action n’a pas pu être faite.')
    return false
  }
  finally { enCours.value = false }
}

const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' })
const nomTheme = (id: string) => THEMES.find((t: any) => t.id === id)?.nom ?? id

// ── Concours et consultations ───────────────────────────────────────────────
const VIDE = (): SaisieRendezVous => ({
  genre: 'concours', question: '', theme: '', sujet: '', choix: ['Oui', 'Non'], favorables: ['Oui'],
  jour: new Date().toISOString().slice(0, 10), suite: '',
})
const saisie = ref<SaisieRendezVous | null>(null)
const modifie = ref<RendezVousIdeaforces | null>(null)
const fige = computed(() => !!modifie.value?.participations)
const lignesChoix = ref('')
const choixSaisis = computed(() => [...new Set(lignesChoix.value.split('\n').map(c => c.trim()).filter(Boolean))])
const defis = computed(() => Object.entries(SUJETS_PAR_THEME as Record<string, string[][]>)
  .map(([id, l]) => ({ nom: nomTheme(id), titres: l.map(s => s[0]!) })))

function ouvrir(r?: RendezVousIdeaforces) {
  modifie.value = r ?? null
  erreur.value = ''
  saisie.value = r
    ? { genre: r.genre, question: r.question, theme: r.theme, sujet: r.sujet ?? '', choix: r.choix, favorables: [...r.favorables], jour: r.debut, suite: r.suite ?? '' }
    : VIDE()
  lignesChoix.value = saisie.value.choix.join('\n')
}
async function enregistrer() {
  const s = saisie.value
  if (!s) return
  if (await faire(() => api.enregistrerRendezVous({ ...s, choix: choixSaisis.value }, modifie.value?.id))) saisie.value = null
}
const aSupprimer = ref<RendezVousIdeaforces | null>(null)

const ETATS_RDV = { a_venir: 'À venir', en_cours: 'En cours', termine: 'Terminé' }
const GENRES = { idee: 'Idée', commentaire: 'Commentaire', avis: 'Avis', contribution: 'Contribution' }
const ETATS_LOT = { promis: 'Promise', remis: 'Remise', retire: 'Retirée', sans_gagnant: 'Sans gagnant' }

// ── Observatoire ────────────────────────────────────────────────────────────
const nouveau = ref({ type: 'Note', titre: '', pour: '', image: 'note-alerte', lien: '' })
async function ajouterDocument() {
  if (await faire(() => api.ajouterDocument(nouveau.value))) nouveau.value = { type: nouveau.value.type, titre: '', pour: '', image: 'note-alerte', lien: '' }
}
const aRetirer = ref<RecompenseIdeaforces | null>(null)
</script>

<template>
  <div>
    <AdminPageHeader
      titre="Vie d’Ideaforces"
      sous-titre="Le concours de la semaine, la consultation du mois, ce que les membres signalent et ce que publie l’Observatoire."
    />

    <div role="tablist" class="tabs tabs-border mb-4">
      <button v-for="(nom, id) in VOLETS" :key="id" type="button" role="tab" class="tab" :class="{ 'tab-active': volet === id }" :aria-selected="volet === id" @click="volet = id">
        {{ nom }}
      </button>
    </div>

    <p v-if="erreur && !saisie" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>
    <div v-if="chargement" class="space-y-2">
      <div v-for="n in 3" :key="n" class="skeleton h-14 w-full" />
    </div>

    <!-- Concours et consultations -->
    <section v-else-if="volet === 'rendez_vous'">
      <button v-if="modifiable" type="button" class="btn btn-primary btn-sm mb-4" @click="ouvrir()">Programmer</button>
      <p v-if="!rendezVous.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">
        Rien de programmé : la page n’affiche ni concours ni consultation.
      </p>
      <div v-else class="overflow-x-auto rounded border border-base-300">
        <table class="table">
          <thead><tr><th>Question</th><th>Période</th><th>État</th><th class="text-end">Participations</th><th /></tr></thead>
          <tbody>
            <tr v-for="r in rendezVous" :key="r.id">
              <td>
                <p class="font-semibold">{{ r.question }}</p>
                <p class="text-sm text-base-content/70">{{ r.genre === 'concours' ? 'Concours' : 'Consultation' }} · {{ r.sujet || nomTheme(r.theme) }}</p>
                <p v-if="r.suite" class="text-sm text-base-content/70">Suite : {{ r.suite }}</p>
              </td>
              <td class="whitespace-nowrap">{{ date(r.debut) }} – {{ date(r.fin) }}</td>
              <td><span class="badge badge-sm" :class="{ 'badge-success': r.etat === 'en_cours' }">{{ ETATS_RDV[r.etat] }}</span></td>
              <td class="text-end tabular-nums">{{ r.participations }}</td>
              <td class="whitespace-nowrap text-end">
                <template v-if="modifiable">
                  <button type="button" class="btn btn-ghost btn-xs" @click="ouvrir(r)">Modifier</button>
                  <button v-if="!r.participations" type="button" class="btn btn-ghost btn-xs text-error" @click="aSupprimer = r">Supprimer</button>
                </template>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Signalements -->
    <section v-else-if="volet === 'signalements'">
      <p class="mb-4 text-sm text-base-content/70">
        Une idée se cache seule à trois signalements (davantage si elle est très soutenue), et reparaît quand son auteur la corrige. Remettre en ligne efface les signalements reçus.
      </p>
      <p v-if="!signalements.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">Aucun contenu signalé.</p>
      <div v-else class="overflow-x-auto rounded border border-base-300">
        <table class="table">
          <thead><tr><th>Contenu</th><th>Motifs</th><th>Auteur</th><th /></tr></thead>
          <tbody>
            <tr v-for="c in signalements" :key="c.genre + c.id">
              <td>
                <p class="line-clamp-3">{{ c.texte }}</p>
                <span class="badge badge-ghost badge-sm">{{ GENRES[c.genre] }}</span>
                <span v-if="c.cache" class="badge badge-warning badge-sm ms-1">{{ c.cacheePar === 'equipe' ? 'Cachée par l’équipe' : 'Caché' }}</span>
                <NuxtLink v-if="c.idee && !(c.genre === 'commentaire' && c.cache)" :to="`/universite/gouvernance/ideaforces/idee/${c.idee}`" target="_blank" class="link ms-2 text-sm">Voir l’idée</NuxtLink>
              </td>
              <td class="text-sm">{{ c.motifs.join(', ') || 'Aucun' }} <span class="tabular-nums text-base-content/60">× {{ c.nombre }}</span></td>
              <td><NuxtLink :to="`/profil/${c.auteurId}`" target="_blank" class="link">{{ c.auteur }}</NuxtLink></td>
              <td class="whitespace-nowrap text-end">
                <button v-if="modifiable" type="button" class="btn btn-ghost btn-xs" :class="{ 'text-error': !c.cache }" :disabled="enCours" @click="faire(() => api.cacher(c, !c.cache))">
                  {{ c.cache ? 'Remettre en ligne' : 'Cacher' }}
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Récompenses -->
    <section v-else-if="volet === 'recompenses'">
      <p v-if="!recompenses.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">Aucune récompense proposée.</p>
      <div v-else class="overflow-x-auto rounded border border-base-300">
        <table class="table">
          <thead><tr><th>Récompense</th><th>Pour</th><th>Gagnant</th><th>État</th><th /></tr></thead>
          <tbody>
            <tr v-for="r in recompenses" :key="r.id">
              <td>
                <p class="font-semibold">{{ r.lot }}</p>
                <p class="text-sm text-base-content/70">{{ r.sponsor }}, par <NuxtLink :to="`/profil/${r.membreId}`" target="_blank" class="link">{{ r.membre }}</NuxtLink></p>
              </td>
              <td>{{ r.cible === 'concours' ? 'Concours de la semaine' : r.cible === 'consultation' ? 'Consultation du mois' : r.cible }}</td>
              <td>
                <NuxtLink v-if="r.gagnantId" :to="`/profil/${r.gagnantId}`" target="_blank" class="link">{{ r.gagnant }}</NuxtLink>
                <span v-else class="text-base-content/60">Vote jusqu’au {{ date(r.voteFin) }}</span>
                <p v-if="r.etat === 'promis' && r.echeance" class="text-sm text-base-content/60">à remettre avant le {{ date(r.echeance) }}</p>
              </td>
              <td><span class="badge badge-sm">{{ ETATS_LOT[r.etat] }}</span></td>
              <td class="text-end"><button v-if="modifiable && r.etat === 'promis'" type="button" class="btn btn-ghost btn-xs text-error" @click="aRetirer = r">Retirer</button></td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Observatoire -->
    <section v-else class="space-y-6">
      <form v-if="modifiable" class="grid gap-3 rounded border border-base-300 p-4 sm:grid-cols-2" @submit.prevent="ajouterDocument">
        <label class="flex flex-col gap-1 text-sm">Type
          <select v-model="nouveau.type" class="select select-bordered w-full" @change="nouveau.titre = ''">
            <option value="Note">Note générale</option>
            <option value="Alerte">Alerte</option>
            <option value="Rapport">Parution d’une étude</option>
          </select>
        </label>
        <label class="flex flex-col gap-1 text-sm">Titre
          <select v-if="nouveau.type === 'Rapport'" v-model="nouveau.titre" required class="select select-bordered w-full">
            <option v-for="e in etudes" :key="e.titre" :value="e.titre">{{ e.titre }} ({{ e.suivis }} à prévenir)</option>
          </select>
          <input v-else v-model.trim="nouveau.titre" required minlength="3" maxlength="140" class="input input-bordered w-full">
        </label>
        <template v-if="nouveau.type !== 'Rapport'">
          <label class="flex flex-col gap-1 text-sm">Pour qui ?
            <input v-model.trim="nouveau.pour" maxlength="120" class="input input-bordered w-full" placeholder="Pour les ministères du Commerce">
          </label>
          <label class="flex flex-col gap-1 text-sm">Image
            <select v-model="nouveau.image" class="select select-bordered w-full">
              <option value="note-alerte">Alerte</option>
              <option value="note-frontiere">Frontière</option>
              <option value="note-diplome">Diplôme</option>
            </select>
          </label>
        </template>
        <label v-else class="flex flex-col gap-1 text-sm">Lien vers l’étude
          <input v-model.trim="nouveau.lien" type="url" maxlength="500" class="input input-bordered w-full" placeholder="https://">
        </label>
        <p v-if="nouveau.type === 'Rapport'" class="text-sm text-base-content/70 sm:col-span-2">Les membres qui suivent cette étude sont prévenus aussitôt.</p>
        <div class="sm:col-span-2"><button class="btn btn-primary btn-sm" :disabled="enCours">Publier</button></div>
      </form>
      <p v-if="!documents.length" class="rounded border border-base-300 p-6 text-center text-base-content/70">Aucun document publié.</p>
      <ul v-else class="divide-y divide-base-300 rounded border border-base-300">
        <li v-for="d in documents" :key="d.id" class="flex flex-wrap items-center gap-3 p-3">
          <span class="badge badge-sm">{{ d.type }}</span>
          <p class="min-w-0 flex-1">
            <a v-if="d.lien" :href="d.lien" target="_blank" rel="noopener" class="link">{{ d.titre }}</a>
            <template v-else>{{ d.titre }}</template>
            <span class="block text-sm text-base-content/60">{{ d.pays || d.pour || 'Général' }} · {{ date(d.date) }}</span>
          </p>
          <button v-if="modifiable" type="button" class="btn btn-ghost btn-xs text-error" :disabled="enCours" @click="faire(() => api.retirerDocument(d.id))">Retirer</button>
        </li>
      </ul>
    </section>

    <Teleport to="body">
      <div v-if="saisie" class="modal modal-open" role="dialog" aria-modal="true" @keydown.esc="saisie = null">
        <form class="modal-box max-w-lg space-y-3" @submit.prevent="enregistrer">
          <h3 class="text-lg font-bold">{{ modifie ? 'Modifier' : 'Programmer' }}</h3>
          <p v-if="erreur" role="alert" class="alert alert-error text-sm">{{ erreur }}</p>
          <p v-if="fige" class="text-sm text-base-content/70">Des membres ont déjà participé : seules la question et la suite donnée se modifient.</p>
          <label class="flex flex-col gap-1 text-sm">Genre
            <select v-model="saisie.genre" class="select select-bordered w-full" :disabled="!!modifie">
              <option value="concours">Concours de la semaine</option>
              <option value="consultation">Consultation du mois</option>
            </select>
          </label>
          <label class="flex flex-col gap-1 text-sm">Question
            <input v-model.trim="saisie.question" required minlength="5" maxlength="200" class="input input-bordered w-full">
          </label>
          <label v-if="saisie.genre === 'concours'" class="flex flex-col gap-1 text-sm">Défi
            <select v-model="saisie.sujet" required class="select select-bordered w-full" :disabled="fige">
              <optgroup v-for="g in defis" :key="g.nom" :label="g.nom"><option v-for="s in g.titres" :key="s">{{ s }}</option></optgroup>
            </select>
          </label>
          <template v-else>
            <label class="flex flex-col gap-1 text-sm">Thème
              <select v-model="saisie.theme" required class="select select-bordered w-full" :disabled="fige">
                <option v-for="t in THEMES" :key="t.id" :value="t.id">{{ t.nom }}</option>
              </select>
            </label>
            <label class="flex flex-col gap-1 text-sm">Réponses possibles, une par ligne (2 à 6)
              <textarea v-model="lignesChoix" rows="4" required class="textarea textarea-bordered w-full" :disabled="fige" />
            </label>
            <fieldset class="text-sm" :disabled="fige">
              <legend class="mb-1">Lesquelles comptent comme favorables ?</legend>
              <label v-for="c in choixSaisis" :key="c" class="me-4 inline-flex items-center gap-2">
                <input v-model="saisie.favorables" type="checkbox" :value="c" class="checkbox checkbox-sm">{{ c }}
              </label>
            </fieldset>
          </template>
          <label class="flex flex-col gap-1 text-sm">{{ saisie.genre === 'concours' ? 'Un jour de la semaine voulue (du lundi au dimanche)' : 'Un jour du mois voulu' }}
            <input v-model="saisie.jour" type="date" required class="input input-bordered w-full" :disabled="fige">
          </label>
          <label v-if="modifie" class="flex flex-col gap-1 text-sm">Suite donnée
            <input v-model.trim="saisie.suite" maxlength="120" class="input input-bordered w-full" placeholder="Présentée sur Africalive">
          </label>
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="saisie = null">Annuler</button>
            <button class="btn btn-primary" :disabled="enCours">Enregistrer</button>
          </div>
        </form>
        <div class="modal-backdrop" @click="saisie = null" />
      </div>
      <div v-if="aSupprimer || aRetirer" class="modal modal-open" role="dialog" aria-modal="true">
        <div class="modal-box max-w-md">
          <h3 class="mb-1 text-lg font-bold">{{ aRetirer ? 'Retirer cette récompense ?' : 'Supprimer ce rendez-vous ?' }}</h3>
          <p class="text-sm text-base-content/70">
            {{ aRetirer ? `« ${aRetirer.lot} » disparaît de la page, et ${aRetirer.membre} ne pourra plus en proposer.` : aSupprimer?.question }}
          </p>
          <div class="modal-action">
            <button type="button" class="btn btn-ghost" @click="aSupprimer = null; aRetirer = null">Annuler</button>
            <button
              type="button" class="btn btn-error" :disabled="enCours"
              @click="faire(() => aRetirer ? api.retirerRecompense(aRetirer.id) : api.supprimerRendezVous(aSupprimer!.id)).then(() => { aSupprimer = null; aRetirer = null })"
            >
              {{ aRetirer ? 'Retirer' : 'Supprimer' }}
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
