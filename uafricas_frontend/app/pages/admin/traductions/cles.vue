<script setup lang="ts">
/**
 * Back-office : écran de travail du traducteur (feature 015-i18n, daisyUI autorisé ici).
 *
 * Les saisies sont des BROUILLONS tenus par clé (ils survivent au changement de page
 * et de filtre) puis envoyés en un seul lot par « Enregistrer (N) ». Une saisie vidée
 * supprime la traduction : la clé retombe alors sur le français.
 * Le serveur refuse le lot entier (400) si les paramètres `{xxx}` d'une saisie
 * diffèrent de ceux du français ; l'écran le signale avant l'envoi.
 */
import type { Directive } from 'vue'
import {
  useAdminTraductions,
  messageErreurApi,
  parametresMessage,
  type AdminCleTraduction,
  type AdminLangue,
  type AdminModuleTraduction,
  type StatutTraduction,
} from '~/composables/useAdminTraductions'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

useHead({ title: 'Clés — Traductions' })

const route = useRoute()
const router = useRouter()

const {
  pagination, loading, allerPage,
  listerLangues, listerModules, listerCles,
  enregistrerTraductions, modifierDescriptionCle,
} = useAdminTraductions()

// ── Référentiels ─────────────────────────────────────────
const langues = ref<AdminLangue[]>([])
const modules = ref<AdminModuleTraduction[]>([])
const langue = ref('')
const langueCourante = computed(() => langues.value.find(l => l.code === langue.value) ?? null)

// ── Filtres ──────────────────────────────────────────────
const moduleFiltre = ref(typeof route.query.module === 'string' ? route.query.module : '')
const statut = ref<StatutTraduction>('toutes')
const recherche = ref('')
const rechercheAppliquee = ref('')

const lignes = ref<AdminCleTraduction[]>([])
const message = ref('')
const erreur = ref('')
/** Clés citées dans la dernière erreur 400 du serveur */
const clesEnErreur = ref<Set<string>>(new Set())

// ── Brouillons (suivi des lignes modifiées) ──────────────
interface Brouillon {
  valeur: string
  /** Valeur en base au moment de la saisie ('' si manquante) */
  origine: string
  /** Référence pour le contrôle des paramètres */
  reference: string
}
const brouillons = ref<Map<string, Brouillon>>(new Map())
const nbModifiees = computed(() => brouillons.value.size)

const referenceDe = (l: AdminCleTraduction) =>
  langueCourante.value?.est_defaut ? l.valeur_source : l.valeur_fr

const valeurAffichee = (l: AdminCleTraduction) =>
  brouillons.value.get(l.cle)?.valeur ?? l.valeur ?? ''

const estModifiee = (l: AdminCleTraduction) => brouillons.value.has(l.cle)

const saisir = (l: AdminCleTraduction, valeur: string) => {
  const origine = l.valeur ?? ''
  const suivant = new Map(brouillons.value)
  if (valeur === origine) suivant.delete(l.cle)
  else suivant.set(l.cle, { valeur, origine, reference: referenceDe(l) })
  brouillons.value = suivant
  if (clesEnErreur.value.has(l.cle)) {
    const s = new Set(clesEnErreur.value)
    s.delete(l.cle)
    clesEnErreur.value = s
  }
}

const copierFrancais = (l: AdminCleTraduction) => saisir(l, referenceDe(l))

const annulerLigne = (l: AdminCleTraduction) => saisir(l, l.valeur ?? '')

const toutAnnuler = () => {
  if (!confirm(`Abandonner les ${nbModifiees.value} modification(s) non enregistrée(s) ?`)) return
  brouillons.value = new Map()
  clesEnErreur.value = new Set()
}

// ── Contrôle des paramètres et du pluriel ────────────────
const memeListe = (a: string[], b: string[]) => a.length === b.length && a.every((x, i) => x === b[i])

/** Écart de paramètres `{xxx}` entre la saisie et le français ; null si conforme */
const ecartParametres = (saisie: string, reference: string) => {
  if (!saisie.trim()) return null
  const attendus = parametresMessage(reference)
  const trouves = parametresMessage(saisie)
  if (memeListe(attendus, trouves)) return null
  return {
    manquants: attendus.filter(p => !trouves.includes(p)),
    superflus: trouves.filter(p => !attendus.includes(p)),
  }
}

/** Nombre de formes plurielles (séparateur `|` hors littéral `{'|'}`) */
const formesPluriel = (t: string) => t.replace(/\{'[^']*'\}/g, '').split('|').length

const avertissementLigne = (l: AdminCleTraduction): string | null => {
  const saisie = valeurAffichee(l)
  if (!saisie.trim()) return null
  const ref = referenceDe(l)
  const ecart = ecartParametres(saisie, ref)
  if (ecart) {
    const parts: string[] = []
    if (ecart.manquants.length) parts.push(`manquant(s) : ${ecart.manquants.map(p => `{${p}}`).join(', ')}`)
    if (ecart.superflus.length) parts.push(`inconnu(s) : ${ecart.superflus.map(p => `{${p}}`).join(', ')}`)
    return `Paramètres différents du français — ${parts.join(' ; ')}`
  }
  if (formesPluriel(ref) !== formesPluriel(saisie)) {
    return `Le français a ${formesPluriel(ref)} forme(s) séparée(s) par « | », la saisie ${formesPluriel(saisie)}.`
  }
  return null
}

const brouillonsEnEcart = computed(() =>
  [...brouillons.value.entries()]
    .filter(([, b]) => ecartParametres(b.valeur, b.reference))
    .map(([cle]) => cle),
)

// ── Chargement ───────────────────────────────────────────
const charger = async () => {
  if (!langue.value) return
  erreur.value = ''
  const r = await listerCles({
    langue: langue.value,
    module: moduleFiltre.value,
    statut: statut.value,
    q: rechercheAppliquee.value,
  })
  if (r) lignes.value = r.data
  else erreur.value = 'Impossible de charger les clés.'
}

const relancer = () => {
  pagination.page = 1
  charger()
}

const changerPage = (p: number) => {
  allerPage(p)
  charger()
}

onMounted(async () => {
  try {
    const [ls, ms] = await Promise.all([listerLangues(), listerModules()])
    langues.value = ls
    modules.value = ms
  }
  catch (e) {
    erreur.value = messageErreurApi(e)
    return
  }
  const demandee = typeof route.query.langue === 'string' ? route.query.langue : ''
  langue.value = langues.value.find(l => l.code === demandee)?.code
    ?? langues.value.find(l => !l.est_defaut && l.actif)?.code
    ?? langues.value.find(l => !l.est_defaut)?.code
    ?? langues.value[0]?.code
    ?? ''
  await charger()
})

/** Changer de langue invalide les brouillons (ils sont propres à une langue). */
const choisirLangue = (ev: Event) => {
  const select = ev.target as HTMLSelectElement
  const code = select.value
  if (code === langue.value) return
  if (nbModifiees.value && !confirm(`${nbModifiees.value} modification(s) non enregistrée(s) seront perdues. Changer de langue ?`)) {
    select.value = langue.value
    return
  }
  brouillons.value = new Map()
  clesEnErreur.value = new Set()
  langue.value = code
  router.replace({ query: { ...route.query, langue: code } })
  relancer()
}

watch([moduleFiltre, statut], relancer)

let minuterie: ReturnType<typeof setTimeout> | null = null
watch(recherche, (v) => {
  if (minuterie) clearTimeout(minuterie)
  minuterie = setTimeout(() => {
    if (v.trim() === rechercheAppliquee.value) return
    rechercheAppliquee.value = v.trim()
    relancer()
  }, 350)
})

const reinitialiserFiltres = () => {
  moduleFiltre.value = ''
  statut.value = 'toutes'
  recherche.value = ''
}

// ── Enregistrement du lot ────────────────────────────────
const enregistrement = ref(false)

const enregistrer = async () => {
  if (!nbModifiees.value || !langue.value) return
  if (brouillonsEnEcart.value.length) {
    const liste = brouillonsEnEcart.value.slice(0, 8).join('\n• ')
    const suite = brouillonsEnEcart.value.length > 8 ? `\n… et ${brouillonsEnEcart.value.length - 8} autre(s)` : ''
    if (!confirm(`Paramètres {…} différents du français sur :\n• ${liste}${suite}\n\nLe serveur refusera probablement tout le lot. Envoyer quand même ?`)) return
  }
  enregistrement.value = true
  erreur.value = ''
  clesEnErreur.value = new Set()
  const lot = [...brouillons.value.entries()].map(([cle, b]) => ({
    cle,
    valeur: b.valeur.trim() === '' ? null : b.valeur,
  }))
  try {
    const r = await enregistrerTraductions(langue.value, lot)
    for (const l of lignes.value) {
      const b = brouillons.value.get(l.cle)
      if (b) l.valeur = b.valeur.trim() === '' ? null : b.valeur
    }
    brouillons.value = new Map()
    message.value = `${r.mis_a_jour} traduction(s) enregistrée(s)${r.supprimees ? `, ${r.supprimees} supprimée(s) (repli sur le français)` : ''}.`
    setTimeout(() => { message.value = '' }, 4000)
    // Rafraîchit couverture et filtre de statut ; les brouillons sont vides, rien n'est perdu.
    await charger()
  }
  catch (e) {
    const texte = messageErreurApi(e, 'L\'enregistrement a échoué.')
    erreur.value = texte
    clesEnErreur.value = new Set(lot.map(x => x.cle).filter(c => texte.includes(c)))
  }
  finally { enregistrement.value = false }
}

// ── Description (enregistrée immédiatement) ──────────────
const descriptionEditee = ref<string | null>(null)
const descriptionSaisie = ref('')
const descriptionEnCours = ref(false)

const editerDescription = (l: AdminCleTraduction) => {
  descriptionEditee.value = l.cle
  descriptionSaisie.value = l.description ?? ''
}

const enregistrerDescription = async (l: AdminCleTraduction) => {
  if (descriptionEditee.value !== l.cle || descriptionEnCours.value) return
  const valeur = descriptionSaisie.value.trim()
  if (valeur === (l.description ?? '')) {
    descriptionEditee.value = null
    return
  }
  descriptionEnCours.value = true
  try {
    await modifierDescriptionCle(l.cle, valeur || null)
    l.description = valeur || null
    descriptionEditee.value = null
  }
  catch (e) { erreur.value = messageErreurApi(e) }
  finally { descriptionEnCours.value = false }
}

// ── Garde de navigation ──────────────────────────────────
onBeforeRouteLeave(() => {
  if (nbModifiees.value && !confirm(`${nbModifiees.value} modification(s) non enregistrée(s) seront perdues. Quitter la page ?`)) {
    return false
  }
})

const avantDechargement = (e: BeforeUnloadEvent) => {
  if (!nbModifiees.value) return
  e.preventDefault()
  e.returnValue = ''
}
onMounted(() => window.addEventListener('beforeunload', avantDechargement))
onBeforeUnmount(() => {
  window.removeEventListener('beforeunload', avantDechargement)
  if (minuterie) clearTimeout(minuterie)
})

// ── Textarea auto-dimensionnée ───────────────────────────
const ajuster = (el: HTMLTextAreaElement) => {
  el.style.height = 'auto'
  el.style.height = `${el.scrollHeight + 2}px`
}
const vAutoTaille: Directive<HTMLTextAreaElement> = {
  mounted: el => ajuster(el),
  updated: el => ajuster(el),
}

// ── Pagination ───────────────────────────────────────────
const pages = computed(() => {
  const total = pagination.totalPages
  const courante = pagination.page
  const r: (number | '...')[] = []
  if (total <= 7) {
    for (let i = 1; i <= total; i++) r.push(i)
    return r
  }
  r.push(1)
  if (courante > 3) r.push('...')
  for (let i = Math.max(2, courante - 1); i <= Math.min(total - 1, courante + 1); i++) r.push(i)
  if (courante < total - 2) r.push('...')
  r.push(total)
  return r
})
</script>

<template>
  <div class="p-6">
    <AdminBreadcrumb :items="[{ label: 'Traductions', to: '/admin/traductions/langues' }, { label: 'Clés' }]" />

    <AdminPageHeader
      titre="Traduction des clés"
      sous-titre="Saisissez les traductions puis enregistrez le lot. Une saisie vidée retombe sur le français."
    >
      <template #actions>
        <NuxtLink to="/admin/traductions/langues" class="btn btn-sm btn-outline">
          <font-awesome-icon icon="language" class="mr-1" /> Langues
        </NuxtLink>
        <button
          v-if="nbModifiees"
          class="btn btn-sm btn-ghost"
          :disabled="enregistrement"
          @click="toutAnnuler"
        >
          <font-awesome-icon icon="rotate-left" class="mr-1" /> Tout annuler
        </button>
        <button
          class="btn btn-sm btn-primary"
          :disabled="!nbModifiees || enregistrement"
          @click="enregistrer"
        >
          <span v-if="enregistrement" class="loading loading-spinner loading-xs" />
          <font-awesome-icon v-else icon="floppy-disk" class="mr-1" />
          Enregistrer ({{ nbModifiees }})
        </button>
      </template>
    </AdminPageHeader>

    <!-- Rappel de syntaxe -->
    <details class="collapse collapse-arrow bg-base-200/60 mb-4 text-sm">
      <summary class="collapse-title min-h-0 py-2 font-medium">
        <font-awesome-icon icon="circle-info" class="mr-1 text-info" /> Règles de syntaxe des messages
      </summary>
      <div class="collapse-content text-base-content/80">
        <ul class="list-disc pl-5 space-y-1">
          <li>
            Paramètres : conservez tels quels les <code>{n}</code>, <code>{nom}</code>… du français
            (mêmes noms, ordre libre). Ex. <code>{n} points</code> → <code>{n} points</code>.
          </li>
          <li>
            Pluriel : formes séparées par <code>|</code>, dans le même nombre que le français.
            Ex. <code>aucun programme | un programme | {n} programmes</code>.
          </li>
          <li>
            Caractères réservés <code>@ { } | $</code> : écrivez-les <code>{'@'}</code>, <code>{'|'}</code>…
            Ex. <code>contact{'@'}africans-world.org</code>.
          </li>
          <li>Ne traduisez pas les noms propres et marques (UAfricas, Afrolang, Vidafrica, Championship…).</li>
        </ul>
      </div>
    </details>

    <!-- Filtres -->
    <div class="card bg-base-100 shadow-sm mb-4">
      <div class="card-body p-4">
        <div class="flex flex-wrap gap-3 items-end">
          <label class="form-control w-full sm:w-56">
            <span class="label-text text-xs pb-1">Langue cible</span>
            <select class="select select-bordered select-sm w-full" :value="langue" @change="choisirLangue">
              <option v-for="l in langues" :key="l.code" :value="l.code">
                {{ l.libelle }} ({{ l.code }}){{ l.est_defaut ? ' — source' : '' }}{{ !l.actif ? ' — inactive' : '' }}
              </option>
            </select>
          </label>
          <label class="form-control w-full sm:w-48">
            <span class="label-text text-xs pb-1">Module</span>
            <select v-model="moduleFiltre" class="select select-bordered select-sm w-full">
              <option value="">Tous les modules</option>
              <option v-for="m in modules" :key="m.module" :value="m.module">{{ m.module }} ({{ m.total }})</option>
            </select>
          </label>
          <label class="form-control w-full sm:w-40">
            <span class="label-text text-xs pb-1">Statut</span>
            <select v-model="statut" class="select select-bordered select-sm w-full">
              <option value="toutes">Toutes</option>
              <option value="manquantes">Manquantes</option>
              <option value="traduites">Traduites</option>
            </select>
          </label>
          <label class="form-control w-full sm:flex-1 sm:min-w-56">
            <span class="label-text text-xs pb-1">Recherche (clé, français, traduction)</span>
            <label class="input input-bordered input-sm flex items-center gap-2 w-full">
              <font-awesome-icon icon="magnifying-glass" class="text-base-content/40" />
              <input v-model="recherche" type="search" class="grow" placeholder="ex. vedette, Se connecter…">
            </label>
          </label>
          <button class="btn btn-sm btn-ghost" title="Réinitialiser les filtres" @click="reinitialiserFiltres">
            <font-awesome-icon icon="rotate-left" />
          </button>
        </div>
        <div v-if="langueCourante && !langueCourante.est_defaut" class="flex items-center gap-2 text-xs text-base-content/60 mt-2">
          <span>Couverture {{ langueCourante.libelle }} :</span>
          <progress class="progress progress-success w-32" :value="langueCourante.couverture" max="100" />
          <span class="tabular-nums">{{ langueCourante.couverture.toFixed(1) }} % ({{ langueCourante.traduites }}/{{ langueCourante.total_cles }})</span>
          <span class="opacity-70">— au dernier chargement de la page</span>
        </div>
        <div v-else-if="langueCourante?.est_defaut" class="text-xs text-warning mt-2">
          <font-awesome-icon icon="triangle-exclamation" class="mr-1" />
          Langue source : une saisie ici remplace le texte français affiché (référence d'origine conservée).
        </div>
      </div>
    </div>

    <div v-if="message" class="alert alert-success py-2 mb-4">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error py-2 mb-4 items-start">
      <font-awesome-icon icon="triangle-exclamation" class="mt-0.5" />
      <span class="whitespace-pre-line break-words text-sm">{{ erreur }}</span>
      <button class="btn btn-ghost btn-xs" @click="erreur = ''"><font-awesome-icon icon="xmark" /></button>
    </div>

    <!-- Tableau -->
    <div class="card bg-base-100 shadow-sm">
      <div class="overflow-x-auto">
        <table class="table table-sm align-top">
          <thead>
            <tr>
              <th class="w-64">Clé</th>
              <th class="w-[28%]">Français</th>
              <th>Traduction{{ langueCourante ? ` — ${langueCourante.libelle}` : '' }}</th>
              <th class="w-56">Description</th>
            </tr>
          </thead>
          <tbody>
            <tr v-if="loading">
              <td colspan="4" class="text-center py-12">
                <span class="loading loading-spinner loading-md" />
              </td>
            </tr>
            <tr v-else-if="!lignes.length">
              <td colspan="4" class="text-center py-12 text-sm text-base-content/50">
                <font-awesome-icon icon="inbox" class="text-3xl text-base-content/20 mb-2 block mx-auto" />
                Aucune clé ne correspond à ces filtres.
              </td>
            </tr>
            <tr
              v-for="l in lignes"
              v-else
              :key="l.cle"
              :class="{
                'bg-warning/10': estModifiee(l) && !clesEnErreur.has(l.cle),
                'bg-error/10': clesEnErreur.has(l.cle),
              }"
            >
              <td class="align-top">
                <div class="font-mono text-xs break-all">{{ l.cle }}</div>
                <span class="badge badge-ghost badge-xs mt-1">{{ l.module }}</span>
                <span v-if="!l.valeur && !estModifiee(l)" class="badge badge-error badge-outline badge-xs mt-1 ml-1">manquante</span>
                <span v-if="estModifiee(l)" class="badge badge-warning badge-xs mt-1 ml-1">modifiée</span>
              </td>
              <td class="align-top">
                <div class="text-sm whitespace-pre-wrap break-words">{{ referenceDe(l) }}</div>
                <div
                  v-if="langueCourante?.est_defaut && l.valeur_fr !== l.valeur_source"
                  class="text-xs text-base-content/50 mt-1"
                >
                  Servie actuellement : {{ l.valeur_fr }}
                </div>
              </td>
              <td class="align-top">
                <div class="flex gap-1 items-start">
                  <textarea
                    v-auto-taille
                    class="textarea textarea-bordered textarea-sm w-full min-h-9 resize-none leading-snug"
                    :class="{
                      'textarea-warning': avertissementLigne(l),
                      'textarea-error': clesEnErreur.has(l.cle),
                    }"
                    rows="1"
                    :dir="langueCourante?.direction ?? 'ltr'"
                    :lang="langue"
                    :placeholder="l.valeur ? '' : 'Non traduite — le français est affiché'"
                    :value="valeurAffichee(l)"
                    @input="saisir(l, ($event.target as HTMLTextAreaElement).value)"
                  />
                  <div class="flex flex-col gap-0.5">
                    <button
                      class="btn btn-ghost btn-xs"
                      title="Copier le français"
                      tabindex="-1"
                      @click="copierFrancais(l)"
                    >
                      <font-awesome-icon icon="copy" />
                    </button>
                    <button
                      v-if="estModifiee(l)"
                      class="btn btn-ghost btn-xs"
                      title="Annuler la modification"
                      tabindex="-1"
                      @click="annulerLigne(l)"
                    >
                      <font-awesome-icon icon="rotate-left" />
                    </button>
                  </div>
                </div>
                <p v-if="avertissementLigne(l)" class="text-xs text-warning mt-1">
                  <font-awesome-icon icon="triangle-exclamation" class="mr-1" />{{ avertissementLigne(l) }}
                </p>
                <p v-else-if="estModifiee(l) && !valeurAffichee(l).trim()" class="text-xs text-base-content/60 mt-1">
                  La traduction sera supprimée : le français sera affiché.
                </p>
              </td>
              <td class="align-top">
                <div v-if="descriptionEditee === l.cle" class="flex flex-col gap-1">
                  <textarea
                    v-model="descriptionSaisie"
                    v-auto-taille
                    class="textarea textarea-bordered textarea-xs w-full resize-none"
                    rows="2"
                    placeholder="Contexte pour le traducteur"
                    :disabled="descriptionEnCours"
                    @keydown.enter.exact.prevent="enregistrerDescription(l)"
                    @keydown.esc="descriptionEditee = null"
                  />
                  <div class="flex gap-1">
                    <button class="btn btn-primary btn-xs" :disabled="descriptionEnCours" @click="enregistrerDescription(l)">
                      <span v-if="descriptionEnCours" class="loading loading-spinner loading-xs" />
                      <font-awesome-icon v-else icon="check" />
                    </button>
                    <button class="btn btn-ghost btn-xs" :disabled="descriptionEnCours" @click="descriptionEditee = null">
                      <font-awesome-icon icon="xmark" />
                    </button>
                  </div>
                </div>
                <button
                  v-else
                  class="text-left text-xs w-full group"
                  title="Modifier la description"
                  @click="editerDescription(l)"
                >
                  <span v-if="l.description" class="text-base-content/70 whitespace-pre-wrap">{{ l.description }}</span>
                  <span v-else class="text-base-content/30 italic">Ajouter un contexte…</span>
                  <font-awesome-icon icon="pen" class="ml-1 text-base-content/30 opacity-0 group-hover:opacity-100" />
                </button>
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="flex flex-wrap items-center justify-between gap-2 px-4 py-3 border-t border-base-200">
        <p class="text-sm text-base-content/60">
          {{ pagination.total }} clé{{ pagination.total > 1 ? 's' : '' }}
          <template v-if="pagination.totalPages > 1"> · page {{ pagination.page }} / {{ pagination.totalPages }}</template>
          <template v-if="nbModifiees"> · <span class="text-warning font-medium">{{ nbModifiees }} modification(s) en attente</span></template>
        </p>
        <div v-if="pagination.totalPages > 1" class="join">
          <button class="join-item btn btn-sm" :disabled="pagination.page <= 1 || loading" @click="changerPage(pagination.page - 1)">
            <font-awesome-icon icon="chevron-left" />
          </button>
          <template v-for="(p, i) in pages" :key="`${p}-${i}`">
            <button v-if="p === '...'" class="join-item btn btn-sm btn-disabled">…</button>
            <button
              v-else
              class="join-item btn btn-sm"
              :class="{ 'btn-active': p === pagination.page }"
              :disabled="loading"
              @click="changerPage(p)"
            >
              {{ p }}
            </button>
          </template>
          <button
            class="join-item btn btn-sm"
            :disabled="pagination.page >= pagination.totalPages || loading"
            @click="changerPage(pagination.page + 1)"
          >
            <font-awesome-icon icon="chevron-right" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
