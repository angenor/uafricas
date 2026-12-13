<script setup lang="ts">
/**
 * Fiche d'un Match en direct (feature 018) : programmation, cycle de vie,
 * score et, pour le format « créateurs », modération des deux créateurs à
 * l'antenne. Un match commencé ne se modifie plus (le serveur répond 409).
 */
import {
  CLASSES_ETAT_DIRECT,
  LIBELLES_ETAT_DIRECT,
  LIBELLES_FORMAT_MATCH,
  dateLisibleDirect,
  finDuMatch,
  formDepuisMatchSaisie,
  matchSaisieVide,
  messageErreurDirect,
  saisieDepuisMatch,
  verifierMatchSaisie,
  type CampMatch,
  type MatchAdminAPI,
  type PaysDirect,
} from '~/composables/useAdminDirect'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = computed(() => String(route.params.id))

const api = useAdminDirect()

const match = ref<MatchAdminAPI | null>(null)
const pays = ref<PaysDirect[]>([])
const saisie = ref(matchSaisieVide())
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')

/** Horloge locale rafraîchie pour la phase affichée. */
const maintenant = ref(Date.now())
let minuterie: ReturnType<typeof setInterval> | null = null

const commence = computed(() => !!match.value && new Date(match.value.debut_at).getTime() <= maintenant.value)
const verrouille = computed(() => !match.value || match.value.etat === 'annule' || commence.value)

const phase = computed(() => {
  const m = match.value
  if (!m) return ''
  if (m.etat === 'annule') return 'Annulé'
  if (m.etat === 'brouillon') return commence.value ? 'Brouillon jamais publié' : 'À programmer'
  if (m.close_at) return 'Terminé'
  if (maintenant.value < new Date(m.debut_at).getTime()) return 'À venir'
  if (maintenant.value < finDuMatch(m).getTime()) return 'En cours'
  return 'Terminé (résultat en attente)'
})

const vainqueur = computed(() => {
  const m = match.value
  if (!m) return null
  return m.vainqueur === 'a' ? m.pays_a : m.vainqueur === 'b' ? m.pays_b : null
})

const createurs = computed(() => {
  const m = match.value
  if (!m || m.format !== 'createurs') return []
  const ligne = (camp: CampMatch, uid: string | null, nom: string | null, paysNom: string) =>
    uid ? [{ camp, uid, nom: nom ?? 'Créateur', pays: paysNom, exclu: m.createurs_exclus.includes(uid) }] : []
  return [
    ...ligne('a', m.createur_a_id, m.createur_a, m.pays_a),
    ...ligne('b', m.createur_b_id, m.createur_b, m.pays_b),
  ]
})

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 5000)
}

const remplir = (m: MatchAdminAPI | null | undefined) => {
  if (!m) return
  match.value = m
  saisie.value = saisieDepuisMatch(m)
}

const executer = async (action: () => Promise<MatchAdminAPI | null | undefined>, succes: string, defaut?: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    remplir(await action())
    notifier(succes)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, defaut)
  }
  finally {
    enCours.value = false
  }
}

const enregistrer = () => {
  const invalide = verifierMatchSaisie(saisie.value)
  if (invalide) {
    erreur.value = invalide
    return
  }
  executer(() => api.modifierMatch(id.value, formDepuisMatchSaisie(saisie.value)), 'Match enregistré.', 'Le match n\'a pas pu être enregistré.')
}

const publier = () => {
  if (!confirm('Publier ce match ? Il sera annoncé aux membres et se jouera à la date prévue.')) return
  executer(() => api.publierMatch(id.value), 'Match publié.')
}

const annuler = () => {
  if (!confirm('Annuler ce match ? Il disparaîtra pour les membres ; ce choix est définitif.')) return
  executer(() => api.annulerMatch(id.value), 'Match annulé.')
}

const couperMicro = async (uid: string, nom: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    const r = await api.couperMicro(id.value, uid)
    notifier(r?.coupe ? `Micro de ${nom} coupé.` : `${nom} n'avait pas de micro actif.`)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Le micro n\'a pas pu être coupé.')
  }
  finally {
    enCours.value = false
  }
}

const exclure = (uid: string, nom: string) => {
  if (!confirm(`Exclure ${nom} de ce direct ? Il ne pourra plus publier pour ce match ; ce choix est définitif.`)) return
  executer(() => api.exclureCreateur(id.value, uid), `${nom} est exclu du direct.`)
}

onMounted(async () => {
  minuterie = setInterval(() => { maintenant.value = Date.now() }, 15_000)
  try {
    const [m, liste] = await Promise.all([api.obtenirMatch(id.value), api.listerPays()])
    pays.value = liste
    remplir(m)
  }
  catch (e) {
    erreur.value = messageErreurDirect(e, 'Match introuvable.')
  }
  finally {
    chargement.value = false
  }
})

onBeforeUnmount(() => {
  if (minuterie) clearInterval(minuterie)
})
</script>

<template>
  <div>
    <AdminPageHeader
      :titre="match?.titre ?? 'Match en direct'"
      :sous-titre="match ? `${match.pays_a} contre ${match.pays_b} · ${match.theme}` : 'Matchs en direct'"
    >
      <template #actions>
        <NuxtLink v-if="match && match.etat === 'publie'" :to="`/activites/directs/${match.id}`" target="_blank" class="btn btn-ghost btn-sm">
          <font-awesome-icon icon="arrow-up-right-from-square" class="mr-1" /> Page publique
        </NuxtLink>
        <NuxtLink to="/admin/activites/directs" class="btn btn-ghost btn-sm">Retour à la liste</NuxtLink>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-64 w-full" />

    <template v-else-if="match">
      <!-- Cycle de vie -->
      <div class="card mb-6 bg-base-100 shadow-sm">
        <div class="card-body flex-row flex-wrap items-center gap-3">
          <span class="badge" :class="CLASSES_ETAT_DIRECT[match.etat]">{{ LIBELLES_ETAT_DIRECT[match.etat] }}</span>
          <span class="badge badge-outline">{{ phase }}</span>
          <span class="text-sm text-base-content/70">
            {{ dateLisibleDirect(match.debut_at) }} · {{ match.duree_minutes }} min · sprint final de {{ match.sprint_secondes }} s
          </span>
          <div class="ml-auto flex flex-wrap gap-2">
            <button v-if="match.etat === 'brouillon' && !commence" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="publier">Publier</button>
            <button v-if="match.etat !== 'annule' && !commence" type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="annuler">Annuler le match</button>
          </div>
        </div>
      </div>

      <div class="grid gap-6 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <!-- Fiche -->
        <form class="card bg-base-100 shadow-sm" @submit.prevent="enregistrer">
          <fieldset class="card-body gap-4" :disabled="verrouille || enCours">
            <h2 class="card-title text-base">Programmation</h2>
            <p v-if="verrouille" class="text-xs text-base-content/60">
              {{ match.etat === 'annule' ? 'Un match annulé ne se modifie plus.' : 'Le match a commencé : il ne se modifie plus.' }}
            </p>
            <AdminJeuFormulaireMatchDirect
              v-model="saisie"
              :pays="pays"
              :nom-createur-a="match.createur_a"
              :nom-createur-b="match.createur_b"
              :disabled="verrouille || enCours"
            />
            <div v-if="!verrouille" class="flex justify-end">
              <button type="submit" class="btn btn-primary btn-sm">Enregistrer</button>
            </div>
          </fieldset>
        </form>

        <div class="flex flex-col gap-6">
          <!-- Score -->
          <section class="card bg-base-100 shadow-sm">
            <div class="card-body gap-3">
              <h2 class="card-title text-base">Score</h2>
              <div class="grid grid-cols-2 gap-3 text-center">
                <div class="rounded-box bg-base-200 p-3" :class="match.vainqueur === 'a' ? 'ring-2 ring-success' : ''">
                  <div class="text-sm font-medium">{{ match.pays_a }}</div>
                  <div class="text-3xl font-bold tabular-nums">{{ match.points_a }}</div>
                  <div class="text-xs text-base-content/60">{{ match.soutiens_a }} soutien{{ match.soutiens_a > 1 ? 's' : '' }}</div>
                </div>
                <div class="rounded-box bg-base-200 p-3" :class="match.vainqueur === 'b' ? 'ring-2 ring-success' : ''">
                  <div class="text-sm font-medium">{{ match.pays_b }}</div>
                  <div class="text-3xl font-bold tabular-nums">{{ match.points_b }}</div>
                  <div class="text-xs text-base-content/60">{{ match.soutiens_b }} soutien{{ match.soutiens_b > 1 ? 's' : '' }}</div>
                </div>
              </div>
              <p class="text-sm">
                <template v-if="match.close_at">
                  Clos le {{ dateLisibleDirect(match.close_at) }} ·
                  <strong>{{ vainqueur ? `Victoire : ${vainqueur}` : 'Égalité' }}</strong>
                </template>
                <span v-else class="text-base-content/60">Le résultat est arrêté à la fin du match.</span>
              </p>
              <p class="text-xs text-base-content/60">Format : {{ LIBELLES_FORMAT_MATCH[match.format] }}</p>
            </div>
          </section>

          <!-- Créateurs -->
          <section v-if="match.format === 'createurs'" class="card bg-base-100 shadow-sm">
            <div class="card-body gap-3">
              <h2 class="card-title text-base">Créateurs à l'antenne</h2>
              <p class="text-xs text-base-content/60">
                Couper le micro est réversible par le créateur ; l'exclusion est définitive pour ce match.
              </p>
              <ul class="flex flex-col divide-y divide-base-200">
                <li v-for="c in createurs" :key="c.uid" class="flex flex-wrap items-center gap-2 py-3">
                  <div class="flex min-w-0 flex-col">
                    <span class="font-medium">{{ c.nom }}</span>
                    <span class="text-xs text-base-content/60">Pays {{ c.camp.toUpperCase() }} : {{ c.pays }}</span>
                  </div>
                  <span v-if="c.exclu" class="badge badge-error badge-sm">Exclu</span>
                  <div class="ml-auto flex flex-wrap gap-2">
                    <button
                      type="button"
                      class="btn btn-outline btn-warning btn-xs"
                      :disabled="enCours || c.exclu || match.etat !== 'publie'"
                      @click="couperMicro(c.uid, c.nom)"
                    >
                      <font-awesome-icon icon="microphone-slash" class="mr-1" /> Couper le micro
                    </button>
                    <button
                      type="button"
                      class="btn btn-outline btn-error btn-xs"
                      :disabled="enCours || c.exclu || match.etat !== 'publie'"
                      @click="exclure(c.uid, c.nom)"
                    >
                      <font-awesome-icon icon="user-slash" class="mr-1" /> Exclure du direct
                    </button>
                  </div>
                </li>
              </ul>
              <p v-if="!createurs.length" class="text-sm text-base-content/60">Aucun créateur désigné.</p>
            </div>
          </section>
        </div>
      </div>
    </template>
  </div>
</template>
