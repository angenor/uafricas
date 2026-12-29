<script setup lang="ts">
import { DESSINS_QUESTION } from '~/utils/questionsFil'

/**
 * Les questions d'engagement du fil (dossier « Engager sur le fil »). L'équipe
 * lit ce qui marche, arrête une question, corrige un texte. La réponse d'un
 * membre à une invitation n'est jamais enregistrée : on ne lit que des totaux.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Questions du fil, Admin' })

const VERSIONS = { pour_tous: 'Pour tous', continent: 'Continent', diaspora: 'Diaspora', afrodescendant: 'Afrodescendant' } as const
type Version = keyof typeof VERSIONS
type Ligne = { [v in Version]: string | null } & {
  cle: string, application: string, format: string, reponses: { choix: string, mot?: string }[], bouton: string, lien: string
  actif: boolean, vues: number, reponses_recues: number, ouvertures: number, moins: number, au_repos: boolean
}
interface Manque { recherche: string, terme: string, nombre: number, dernier_le: string }
const FORMATS: Record<string, string> = { inviter: 'Inviter', verifier: 'Vérifier', voter: 'Voter', illustrer: 'Illustrer', mot: 'Donner un mot' }

const { adminFetch } = useAdmin()
const questions = ref<Ligne[]>([])
const manques = ref<Manque[]>([])
const chargement = ref(true)
const erreur = ref('')
const application = ref('afrolang')
const format = ref('')

const charger = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    const r = await adminFetch<{ data: { questions: Ligne[], manques: Manque[] } }>('/api/admin/fil/questions')
    questions.value = r.data.questions
    manques.value = r.data.manques
  }
  catch (e) { erreur.value = (e as Error).message || 'La liste n\'a pas pu être lue.' }
  finally { chargement.value = false }
}
onMounted(charger)

const visibles = computed(() => questions.value.filter(q => (!application.value || q.application === application.value) && (!format.value || q.format === format.value)))
const versions = (q: Ligne) => (Object.keys(VERSIONS) as Version[]).filter(v => q[v])
const part = (q: Ligne) => q.vues ? `${Math.round(100 * Math.max(q.reponses_recues, q.ouvertures) / q.vues)} %` : ''

const enCours = ref('')
const basculer = async (q: Ligne) => {
  enCours.value = q.cle
  erreur.value = ''
  try {
    await adminFetch(`/api/admin/fil/questions/${q.cle}`, { method: 'PUT', body: { actif: !q.actif } })
    q.actif = !q.actif
  }
  catch (e) { erreur.value = (e as Error).message }
  finally { enCours.value = '' }
}

const editee = ref<Ligne | null>(null)
const textes = ref<Partial<Record<Version, string>>>({})
const editer = (q: Ligne) => {
  editee.value = q
  textes.value = Object.fromEntries(versions(q).map(v => [v, q[v]!]))
}
const enregistrer = async () => {
  const q = editee.value
  if (!q) return
  enCours.value = q.cle
  erreur.value = ''
  try {
    await adminFetch(`/api/admin/fil/questions/${q.cle}`, { method: 'PUT', body: { textes: textes.value } })
    Object.assign(q, textes.value)
    editee.value = null
  }
  catch (e) { erreur.value = (e as Error).message }
  finally { enCours.value = '' }
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Questions du fil" sous-titre="Une question toutes les vingt publications au moins. Une réponse à une invitation n'est jamais enregistrée, seulement comptée." />

    <div v-if="erreur" class="alert alert-error mb-4" role="alert">
      <span>{{ erreur }}</span>
      <button v-if="!questions.length" type="button" class="btn btn-sm" @click="charger">Réessayer</button>
    </div>
    <div v-if="chargement" class="flex flex-col gap-3"><div v-for="n in 4" :key="n" class="h-24 animate-pulse rounded-lg bg-base-200" /></div>

    <template v-else>
      <div class="mb-4 flex flex-wrap gap-3">
        <select v-model="application" class="select select-bordered" aria-label="Application">
          <option value="">Toutes les applications</option>
          <option v-for="(_, id) in DESSINS_QUESTION" :key="id" :value="id">{{ id }}</option>
        </select>
        <select v-model="format" class="select select-bordered" aria-label="Format">
          <option value="">Tous les formats</option>
          <option v-for="(nom, id) in FORMATS" :key="id" :value="id">{{ nom }}</option>
        </select>
        <p class="self-center text-sm text-base-content/70">{{ visibles.length }} questions</p>
      </div>

      <ul class="flex flex-col gap-3">
        <li v-for="q in visibles" :key="q.cle" class="rounded-lg border border-base-300 bg-base-100 p-4" :class="{ 'opacity-60': !q.actif }">
          <div class="flex flex-wrap items-center gap-2 text-sm">
            <span class="badge badge-ghost">{{ FORMATS[q.format] }}</span>
            <span class="text-base-content/70">{{ q.cle }}</span>
            <span v-if="q.au_repos" class="badge badge-warning">Au repos : moins de 2 % de réponses en un mois</span>
            <span class="ms-auto tabular-nums">{{ q.vues }} vues, {{ q.reponses_recues }} réponses, {{ q.ouvertures }} ouvertures<template v-if="part(q)"> ({{ part(q) }})</template>, {{ q.moins }} « moins »</span>
          </div>
          <form v-if="editee?.cle === q.cle" class="mt-3 flex flex-col gap-3" @submit.prevent="enregistrer">
            <label v-for="v in versions(q)" :key="v" class="text-sm font-semibold">
              {{ VERSIONS[v] }}
              <textarea v-model="textes[v]" rows="2" maxlength="300" class="textarea textarea-bordered mt-1 w-full font-normal" />
            </label>
            <p class="text-sm text-base-content/70">Un mot entre accolades, comme {langues_danger}, est remplacé par le chiffre du jour.</p>
            <div class="flex gap-2">
              <button type="submit" class="btn btn-primary btn-sm" :disabled="!!enCours">Enregistrer</button>
              <button type="button" class="btn btn-ghost btn-sm" @click="editee = null">Annuler</button>
            </div>
          </form>
          <template v-else>
            <p v-for="v in versions(q)" :key="v" class="mt-2"><span v-if="v !== 'pour_tous'" class="text-sm text-base-content/70">{{ VERSIONS[v] }} : </span>{{ q[v] }}</p>
            <p v-if="q.reponses.length" class="mt-2 text-sm text-base-content/70">{{ q.reponses.map(r => r.mot ? `${r.choix} → ${r.mot}` : r.choix).join(' · ') }}</p>
            <p class="mt-1 text-sm">Bouton : <NuxtLink :to="q.lien" target="_blank" class="link">{{ q.bouton }}</NuxtLink></p>
            <div class="mt-3 flex gap-2">
              <button type="button" class="btn btn-sm" :disabled="!!enCours" @click="editer(q)">Corriger le texte</button>
              <button type="button" class="btn btn-ghost btn-sm" :disabled="!!enCours" @click="basculer(q)">{{ q.actif ? 'Ne plus poser' : 'Poser de nouveau' }}</button>
            </div>
          </template>
        </li>
      </ul>

      <h2 class="mt-10 mb-3 text-xl font-semibold">Cherché, et absent</h2>
      <p v-if="!manques.length" class="text-base-content/70">Rien pour l'instant.</p>
      <table v-else class="table">
        <thead><tr><th>Terme</th><th>Recherche</th><th>Fois</th><th>Dernière fois</th></tr></thead>
        <tbody>
          <tr v-for="m in manques" :key="m.recherche + m.terme">
            <td>{{ m.terme }}</td><td>{{ m.recherche }}</td><td class="tabular-nums">{{ m.nombre }}</td><td>{{ new Date(m.dernier_le).toLocaleDateString('fr-FR') }}</td>
          </tr>
        </tbody>
      </table>
    </template>
  </div>
</template>
