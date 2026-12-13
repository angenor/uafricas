<script setup lang="ts">
/**
 * Fiche d'une joute de la « Bataille des alliances » (feature 017) : fiche et
 * défis, cycle de vie, calendrier des trois manches et répliques de la joute.
 * Une joute publiée ne se modifie plus une fois ouverte (le serveur répond 409).
 */
import {
  CLASSES_ETAT_JOUTE,
  LIBELLES_ETAT_JOUTE,
  NOMBRE_MANCHES_JOUTE,
  calendrierManches,
  isoVersLocal,
  localVersIsoUtc,
  messageErreurAlliance,
  peupleDuCamp,
  type AllianceAPI,
  type JouteAdminDetailAPI,
} from '~/composables/useAdminAlliances'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const route = useRoute()
const id = computed(() => String(route.params.id))

const api = useAdminAlliances()

const vue = ref<JouteAdminDetailAPI | null>(null)
const alliances = ref<AllianceAPI[]>([])
const chargement = ref(true)
const enCours = ref(false)
const erreur = ref('')
const message = ref('')

const form = ref({
  alliance_id: '',
  titre: '',
  ouverture: '',
  duree_manche_heures: 24 as number | null,
  defis: Array.from({ length: NOMBRE_MANCHES_JOUTE }, () => ''),
})

const joute = computed(() => vue.value?.joute ?? null)
const alliance = computed(() => vue.value?.alliance ?? null)

/** Une joute publiée et ouverte ne se modifie plus ; une joute annulée non plus. */
const verrouillee = computed(() => {
  const j = joute.value
  if (!j) return true
  if (j.etat === 'annulee') return true
  return j.etat === 'publiee' && new Date(j.ouverture_at).getTime() <= Date.now()
})

const manches = computed(() => {
  const j = joute.value
  if (!j) return []
  const maintenant = Date.now()
  return calendrierManches(j.ouverture_at, j.duree_manche_heures).map((m, i) => ({
    ...m,
    defi: vue.value?.defis[i] ?? '',
    statut: maintenant < m.ouverture.getTime() ? 'À venir' : maintenant < m.cloture.getTime() ? 'Ouverte' : 'Close',
  }))
})

const notifier = (texte: string) => {
  message.value = texte
  setTimeout(() => { if (message.value === texte) message.value = '' }, 5000)
}

const remplir = (v: JouteAdminDetailAPI | null | undefined) => {
  if (!v) return
  vue.value = v
  form.value = {
    alliance_id: v.joute.alliance_id,
    titre: v.joute.titre,
    ouverture: isoVersLocal(v.joute.ouverture_at),
    duree_manche_heures: v.joute.duree_manche_heures,
    defis: Array.from({ length: NOMBRE_MANCHES_JOUTE }, (_, i) => v.defis[i] ?? ''),
  }
}

const executer = async (action: () => Promise<JouteAdminDetailAPI | null | undefined>, succes: string, defaut?: string) => {
  enCours.value = true
  erreur.value = ''
  try {
    remplir(await action())
    notifier(succes)
    return true
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e, defaut)
    return false
  }
  finally {
    enCours.value = false
  }
}

const enregistrer = () => {
  if (!form.value.ouverture) {
    erreur.value = 'Indiquez la date d\'ouverture.'
    return
  }
  executer(
    () => api.modifierJoute(id.value, {
      alliance_id: form.value.alliance_id,
      titre: form.value.titre,
      ouverture_at: localVersIsoUtc(form.value.ouverture),
      duree_manche_heures: form.value.duree_manche_heures || null,
      defis: form.value.defis,
    }),
    'Joute enregistrée.',
    'La joute n\'a pas pu être enregistrée.',
  )
}

const publier = () => {
  if (!confirm('Publier cette joute ? Elle s\'ouvrira aux membres à la date prévue.')) return
  executer(() => api.publierJoute(id.value), 'Joute publiée.')
}

const annuler = () => {
  if (!confirm('Annuler cette joute ? Elle disparaîtra pour les membres ; ce choix est définitif.')) return
  executer(() => api.annulerJoute(id.value), 'Joute annulée.')
}

const recharger = async () => {
  try {
    remplir(await api.obtenirJoute(id.value))
  }
  catch {
    // L'erreur de modération est déjà affichée par le composant.
  }
}

const dateLisible = (d: Date | string | null | undefined) =>
  d ? new Date(d).toLocaleString('fr-FR', { weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' }) : '—'

onMounted(async () => {
  try {
    const [v, liste] = await Promise.all([api.obtenirJoute(id.value), api.listerAlliances()])
    alliances.value = liste
    remplir(v)
  }
  catch (e) {
    erreur.value = messageErreurAlliance(e, 'Joute introuvable.')
  }
  finally {
    chargement.value = false
  }
})
</script>

<template>
  <div>
    <AdminPageHeader
      :titre="joute?.titre ?? 'Joute'"
      :sous-titre="alliance ? `${alliance.peuple_a} contre ${alliance.peuple_b}` : 'Bataille des alliances'"
    >
      <template #actions>
        <NuxtLink to="/admin/activites/joutes" class="btn btn-ghost btn-sm">Retour à la liste</NuxtLink>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success mb-4 text-sm">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error mb-4 text-sm" role="alert">{{ erreur }}</div>
    <div v-if="chargement" class="skeleton h-64 w-full" />

    <template v-else-if="joute && alliance">
      <!-- Cycle de vie -->
      <div class="card mb-6 bg-base-100 shadow-sm">
        <div class="card-body flex-row flex-wrap items-center gap-3">
          <span class="badge" :class="CLASSES_ETAT_JOUTE[joute.etat]">{{ LIBELLES_ETAT_JOUTE[joute.etat] }}</span>
          <span class="text-sm text-base-content/70">Ouverture {{ dateLisible(joute.ouverture_at) }} · {{ joute.duree_manche_heures }} h par manche</span>
          <span v-if="joute.close_at" class="text-sm text-base-content/70">
            Close le {{ dateLisible(joute.close_at) }} ·
            <strong>{{ joute.vainqueur ? `Victoire : ${peupleDuCamp(joute.vainqueur, alliance.peuple_a, alliance.peuple_b)}` : 'Égalité' }}</strong>
          </span>
          <div class="ml-auto flex flex-wrap gap-2">
            <button v-if="joute.etat === 'brouillon'" type="button" class="btn btn-success btn-sm" :disabled="enCours" @click="publier">Publier</button>
            <button v-if="joute.etat === 'publiee' && !joute.close_at" type="button" class="btn btn-outline btn-error btn-sm" :disabled="enCours" @click="annuler">Annuler la joute</button>
          </div>
        </div>
      </div>

      <div class="grid gap-6 xl:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]">
        <!-- Fiche -->
        <form class="card bg-base-100 shadow-sm" @submit.prevent="enregistrer">
          <fieldset class="card-body gap-4" :disabled="verrouillee || enCours">
            <h2 class="card-title text-base">Fiche</h2>
            <p v-if="verrouillee" class="text-xs text-base-content/60">
              {{ joute.etat === 'annulee' ? 'Une joute annulée ne se modifie plus.' : 'La joute est ouverte : elle ne se modifie plus.' }}
            </p>
            <div class="grid gap-4 md:grid-cols-2">
              <label class="flex flex-col">
                <span class="label-text mb-1 font-medium">Alliance *</span>
                <select v-model="form.alliance_id" required class="select select-bordered select-sm w-full">
                  <option v-for="a in alliances" :key="a.id" :value="a.id">{{ a.peuple_a }} / {{ a.peuple_b }}</option>
                  <option v-if="!alliances.some(a => a.id === alliance!.id)" :value="alliance.id">{{ alliance.peuple_a }} / {{ alliance.peuple_b }}</option>
                </select>
              </label>
              <label class="flex flex-col">
                <span class="label-text mb-1 font-medium">Titre *</span>
                <input v-model="form.titre" type="text" maxlength="120" required class="input input-bordered input-sm w-full">
              </label>
              <label class="flex flex-col">
                <span class="label-text mb-1 font-medium">Ouverture *</span>
                <input v-model="form.ouverture" type="datetime-local" required class="input input-bordered input-sm w-full">
                <span class="mt-1 text-xs text-base-content/60">Heure locale.</span>
              </label>
              <label class="flex flex-col">
                <span class="label-text mb-1 font-medium">Durée d'une manche (heures)</span>
                <input v-model.number="form.duree_manche_heures" type="number" min="12" max="72" class="input input-bordered input-sm w-full">
                <span class="mt-1 text-xs text-base-content/60">De 12 à 72 heures.</span>
              </label>
            </div>
            <label v-for="(_, i) in form.defis" :key="i" class="flex flex-col">
              <span class="label-text mb-1 font-medium">Défi de la manche {{ i + 1 }} *</span>
              <textarea v-model="form.defis[i]" rows="2" required class="textarea textarea-bordered textarea-sm w-full" />
            </label>
            <div v-if="!verrouillee" class="flex justify-end">
              <button type="submit" class="btn btn-primary btn-sm">Enregistrer</button>
            </div>
          </fieldset>
        </form>

        <!-- Calendrier -->
        <section class="card bg-base-100 shadow-sm">
          <div class="card-body gap-3">
            <h2 class="card-title text-base">Calendrier des manches</h2>
            <p class="text-xs text-base-content/60">Calculé depuis la date d'ouverture enregistrée et la durée d'une manche.</p>
            <ol class="flex flex-col divide-y divide-base-200">
              <li v-for="m in manches" :key="m.numero" class="flex flex-col gap-1 py-3">
                <div class="flex items-center gap-2">
                  <span class="font-medium">Manche {{ m.numero }}</span>
                  <span
                    class="badge badge-sm"
                    :class="m.statut === 'Ouverte' ? 'badge-success' : m.statut === 'Close' ? 'badge-ghost' : 'badge-info'"
                  >{{ m.statut }}</span>
                </div>
                <div class="text-xs text-base-content/70">{{ dateLisible(m.ouverture) }} → {{ dateLisible(m.cloture) }}</div>
                <p class="text-sm">{{ m.defi }}</p>
              </li>
            </ol>
            <p class="text-xs text-base-content/60">
              Camp A : {{ alliance.peuple_a }} · Camp B : {{ alliance.peuple_b }}
            </p>
          </div>
        </section>
      </div>

      <!-- Répliques -->
      <section class="card mt-6 bg-base-100 shadow-sm">
        <div class="card-body gap-3">
          <h2 class="card-title text-base">Répliques de la joute</h2>
          <AdminJeuRepliquesModeration etat="" :joute-id="joute.id" @change="recharger" />
        </div>
      </section>
    </template>
  </div>
</template>
