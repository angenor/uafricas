<script setup lang="ts">
/**
 * Back-office : langues de l'interface publique (feature 015-i18n, daisyUI autorisé ici).
 *
 * Une langue ajoutée ici est servie au site sans redéploiement : ses clés manquantes
 * retombent sur le français. La langue par défaut (fr) ne peut être ni désactivée
 * ni supprimée — le serveur le refuse aussi (400).
 */
import {
  useAdminTraductions,
  messageErreurApi,
  type AdminLangue,
  type CreerLangueForm,
  type ResultatImport,
} from '~/composables/useAdminTraductions'
import type { TableColumn, PaginationState } from '~/types/admin'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

useHead({ title: 'Langues — Traductions' })

const {
  listerLangues, creerLangue, modifierLangue, supprimerLangue,
  exporterLangue, importerLangue,
} = useAdminTraductions()

const langues = ref<AdminLangue[]>([])
const chargement = ref(true)
const message = ref('')
const erreur = ref('')

const colonnes: TableColumn[] = [
  { key: 'libelle', label: 'Langue' },
  { key: 'code', label: 'Code', width: 'w-24' },
  { key: 'direction', label: 'Direction', width: 'w-24' },
  { key: 'ordre', label: 'Ordre', width: 'w-16', align: 'center' },
  { key: 'actif', label: 'Active', width: 'w-20', align: 'center' },
  { key: 'couverture', label: 'Couverture', width: 'w-64' },
]

/** Liste non paginée : un état de pagination neutre suffit au tableau. */
const paginationNeutre = computed<PaginationState>(() => ({
  page: 1, parPage: langues.value.length || 1, total: langues.value.length, totalPages: 1,
}))

const rafraichir = async () => {
  chargement.value = true
  try {
    langues.value = await listerLangues()
  }
  catch (e) { signaler(e) }
  finally { chargement.value = false }
}

onMounted(rafraichir)

const notifier = (m: string) => {
  message.value = m
  erreur.value = ''
  setTimeout(() => { message.value = '' }, 3000)
}

const signaler = (e: unknown) => {
  message.value = ''
  erreur.value = messageErreurApi(e)
}

const classeCouverture = (c: number) =>
  c >= 95 ? 'progress-success' : c >= 50 ? 'progress-warning' : 'progress-error'

// ── Création / modification ──────────────────────────────
const formVisible = ref(false)
const formMode = ref<'creation' | 'edition'>('creation')
const formChargement = ref(false)
const formErreur = ref('')
const formEstDefaut = ref(false)
const formulaireVide = (): CreerLangueForm => ({
  code: '', libelle: '', libelle_natif: '', direction: 'ltr', actif: false,
  ordre: langues.value.length ? Math.max(...langues.value.map(l => l.ordre)) + 1 : 0,
})
const form = ref<CreerLangueForm>(formulaireVide())

const RE_CODE = /^[a-z]{2,3}(-[A-Z]{2})?$/

const ouvrirCreation = () => {
  formMode.value = 'creation'
  form.value = formulaireVide()
  formEstDefaut.value = false
  formErreur.value = ''
  formVisible.value = true
}

const ouvrirEdition = (l: AdminLangue) => {
  formMode.value = 'edition'
  form.value = {
    code: l.code, libelle: l.libelle, libelle_natif: l.libelle_natif,
    direction: l.direction, actif: l.actif, ordre: l.ordre,
  }
  formEstDefaut.value = l.est_defaut
  formErreur.value = ''
  formVisible.value = true
}

const soumettre = async () => {
  const f = form.value
  formErreur.value = ''
  if (!f.libelle.trim() || !f.libelle_natif.trim()) {
    formErreur.value = 'Le libellé et le libellé natif sont obligatoires.'
    return
  }
  if (formMode.value === 'creation' && !RE_CODE.test(f.code.trim())) {
    formErreur.value = 'Code invalide : 2 ou 3 lettres minuscules, éventuellement suivies d\'une région (ex. « pt », « pt-BR »).'
    return
  }
  formChargement.value = true
  try {
    const corps = {
      libelle: f.libelle.trim(),
      libelle_natif: f.libelle_natif.trim(),
      direction: f.direction,
      actif: formEstDefaut.value ? true : f.actif,
      ordre: Number(f.ordre) || 0,
    }
    if (formMode.value === 'creation') {
      await creerLangue({ code: f.code.trim(), ...corps })
      notifier(`Langue « ${corps.libelle} » créée`)
    }
    else {
      await modifierLangue(f.code, corps)
      notifier(`Langue « ${corps.libelle} » enregistrée`)
    }
    formVisible.value = false
    await rafraichir()
  }
  catch (e: any) {
    formErreur.value = e?.response?.status === 409 || e?.statusCode === 409
      ? `Le code « ${f.code} » existe déjà.`
      : messageErreurApi(e)
  }
  finally { formChargement.value = false }
}

// ── Activation ───────────────────────────────────────────
const basculeEnCours = ref<string | null>(null)

const basculerActivation = async (l: AdminLangue) => {
  if (l.est_defaut) return
  basculeEnCours.value = l.code
  try {
    await modifierLangue(l.code, {
      libelle: l.libelle, libelle_natif: l.libelle_natif,
      direction: l.direction, actif: !l.actif, ordre: l.ordre,
    })
    l.actif = !l.actif
    notifier(`« ${l.libelle} » ${l.actif ? 'activée' : 'désactivée'}`)
  }
  catch (e) { signaler(e) }
  finally { basculeEnCours.value = null }
}

// ── Suppression ──────────────────────────────────────────
const suppressionVisible = ref(false)
const suppressionCible = ref<AdminLangue | null>(null)
const suppressionChargement = ref(false)

const demanderSuppression = (l: AdminLangue) => {
  if (l.est_defaut) return
  suppressionCible.value = l
  suppressionVisible.value = true
}

const confirmerSuppression = async () => {
  const l = suppressionCible.value
  if (!l) return
  suppressionChargement.value = true
  try {
    await supprimerLangue(l.code)
    suppressionVisible.value = false
    notifier(`Langue « ${l.libelle} » supprimée`)
    await rafraichir()
  }
  catch (e) {
    suppressionVisible.value = false
    signaler(e)
  }
  finally { suppressionChargement.value = false }
}

// ── Export JSON ──────────────────────────────────────────
const exportEnCours = ref<string | null>(null)

const exporter = async (l: AdminLangue) => {
  exportEnCours.value = l.code
  try {
    const dico = await exporterLangue(l.code, true)
    const blob = new Blob([`${JSON.stringify(dico, null, 2)}\n`], { type: 'application/json;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = `${l.code}.json`
    document.body.appendChild(a)
    a.click()
    a.remove()
    URL.revokeObjectURL(url)
  }
  catch (e) { signaler(e) }
  finally { exportEnCours.value = null }
}

// ── Import JSON ──────────────────────────────────────────
const importVisible = ref(false)
const importCible = ref<AdminLangue | null>(null)
const importFichier = ref<File | null>(null)
const importEcraser = ref(false)
const importChargement = ref(false)
const importErreur = ref('')
const importResultat = ref<ResultatImport | null>(null)
const champFichier = ref<HTMLInputElement | null>(null)

const ouvrirImport = (l: AdminLangue) => {
  importCible.value = l
  importFichier.value = null
  importEcraser.value = false
  importErreur.value = ''
  importResultat.value = null
  if (champFichier.value) champFichier.value.value = ''
  importVisible.value = true
}

const fermerImport = () => {
  if (importChargement.value) return
  importVisible.value = false
  if (importResultat.value) rafraichir()
}

const choisirFichier = (ev: Event) => {
  importFichier.value = (ev.target as HTMLInputElement).files?.[0] ?? null
  importErreur.value = ''
  importResultat.value = null
}

/** Accepte un dictionnaire plat ou imbriqué : l'imbriqué est aplati en clés pointées. */
const aplatir = (obj: unknown, prefixe = '', sortie: Record<string, string> = {}) => {
  if (obj && typeof obj === 'object' && !Array.isArray(obj)) {
    for (const [k, v] of Object.entries(obj as Record<string, unknown>)) {
      const cle = prefixe ? `${prefixe}.${k}` : k
      if (v && typeof v === 'object') aplatir(v, cle, sortie)
      else if (v !== null && v !== undefined) sortie[cle] = String(v)
    }
  }
  return sortie
}

const lancerImport = async () => {
  const l = importCible.value
  if (!l || !importFichier.value) {
    importErreur.value = 'Choisissez un fichier JSON.'
    return
  }
  let messages: Record<string, string>
  try {
    const brut = JSON.parse(await importFichier.value.text())
    if (!brut || typeof brut !== 'object' || Array.isArray(brut)) throw new Error('racine')
    messages = aplatir(brut)
  }
  catch {
    importErreur.value = 'Le fichier n\'est pas un objet JSON valide.'
    return
  }
  if (!Object.keys(messages).length) {
    importErreur.value = 'Le fichier ne contient aucune traduction.'
    return
  }
  importChargement.value = true
  importErreur.value = ''
  try {
    importResultat.value = await importerLangue(l.code, messages, importEcraser.value)
  }
  catch (e) { importErreur.value = messageErreurApi(e) }
  finally { importChargement.value = false }
}
</script>

<template>
  <div class="p-6">
    <AdminBreadcrumb :items="[{ label: 'Traductions' }, { label: 'Langues' }]" />

    <AdminPageHeader
      titre="Langues de l'interface"
      sous-titre="Langues proposées aux visiteurs du site. Une clé non traduite s'affiche en français."
    >
      <template #actions>
        <NuxtLink to="/admin/traductions/cles" class="btn btn-sm btn-outline">
          <font-awesome-icon icon="key" class="mr-1" /> Traduire les clés
        </NuxtLink>
        <button class="btn btn-sm btn-primary" @click="ouvrirCreation">
          <font-awesome-icon icon="plus" class="mr-1" /> Nouvelle langue
        </button>
      </template>
    </AdminPageHeader>

    <div v-if="message" class="alert alert-success py-2 mb-4">{{ message }}</div>
    <div v-if="erreur" class="alert alert-error py-2 mb-4">
      <font-awesome-icon icon="triangle-exclamation" />
      <span>{{ erreur }}</span>
      <button class="btn btn-ghost btn-xs" @click="erreur = ''"><font-awesome-icon icon="xmark" /></button>
    </div>

    <AdminDataTable
      :colonnes="colonnes"
      :donnees="langues"
      :pagination="paginationNeutre"
      :loading="chargement"
      cle-unique="code"
    >
      <template #cell-libelle="{ item }">
        <div class="flex items-center gap-2">
          <div>
            <div class="font-medium">{{ item.libelle }}</div>
            <div class="text-xs text-base-content/60" :dir="item.direction">{{ item.libelle_natif }}</div>
          </div>
          <span v-if="item.est_defaut" class="badge badge-sm badge-primary badge-outline">par défaut</span>
        </div>
      </template>

      <template #cell-code="{ item }">
        <code class="text-sm">{{ item.code }}</code>
      </template>

      <template #cell-direction="{ item }">
        <span class="badge badge-sm badge-ghost uppercase">{{ item.direction }}</span>
      </template>

      <template #cell-actif="{ item }">
        <span v-if="basculeEnCours === item.code" class="loading loading-spinner loading-xs" />
        <input
          v-else
          type="checkbox"
          class="toggle toggle-sm toggle-success"
          :checked="item.actif"
          :disabled="item.est_defaut"
          :title="item.est_defaut ? 'La langue par défaut reste toujours active' : (item.actif ? 'Désactiver' : 'Activer')"
          @change="basculerActivation(item)"
        >
      </template>

      <template #cell-couverture="{ item }">
        <div v-if="item.est_defaut" class="text-xs text-base-content/50">Langue source</div>
        <div v-else class="flex items-center gap-2">
          <progress
            class="progress w-32"
            :class="classeCouverture(item.couverture)"
            :value="item.couverture"
            max="100"
          />
          <span class="text-xs tabular-nums whitespace-nowrap">
            {{ item.couverture.toFixed(1) }} % · {{ item.traduites }}/{{ item.total_cles }}
          </span>
        </div>
      </template>

      <template #actions="{ item }">
        <div class="flex justify-center gap-1">
          <NuxtLink
            :to="{ path: '/admin/traductions/cles', query: { langue: item.code } }"
            class="btn btn-ghost btn-xs"
            title="Traduire"
          >
            <font-awesome-icon icon="language" />
          </NuxtLink>
          <button
            class="btn btn-ghost btn-xs"
            title="Exporter en JSON"
            :disabled="exportEnCours === item.code"
            @click="exporter(item)"
          >
            <span v-if="exportEnCours === item.code" class="loading loading-spinner loading-xs" />
            <font-awesome-icon v-else icon="download" />
          </button>
          <button class="btn btn-ghost btn-xs" title="Importer un JSON" @click="ouvrirImport(item)">
            <font-awesome-icon icon="upload" />
          </button>
          <button class="btn btn-ghost btn-xs" title="Modifier" @click="ouvrirEdition(item)">
            <font-awesome-icon icon="pen" />
          </button>
          <button
            class="btn btn-ghost btn-xs text-error"
            :title="item.est_defaut ? 'La langue par défaut ne peut pas être supprimée' : 'Supprimer'"
            :disabled="item.est_defaut"
            @click="demanderSuppression(item)"
          >
            <font-awesome-icon icon="trash" />
          </button>
        </div>
      </template>
    </AdminDataTable>

    <!-- Création / modification -->
    <AdminFormModal
      v-model:visible="formVisible"
      :titre="formMode === 'creation' ? 'Nouvelle langue' : `Modifier « ${form.libelle} »`"
      :mode="formMode"
      :loading="formChargement"
      taille="md"
      @soumettre="soumettre"
    >
      <div v-if="formErreur" class="alert alert-error py-2 text-sm">{{ formErreur }}</div>

      <label class="form-control w-full">
        <span class="label-text text-sm mb-1">Code (BCP-47 court)</span>
        <input
          v-model="form.code"
          class="input input-bordered input-sm w-full font-mono"
          placeholder="ex. pt, sw, ar, pt-BR"
          :disabled="formMode === 'edition'"
          maxlength="10"
        >
        <span v-if="formMode === 'creation'" class="label-text-alt text-base-content/60 mt-1">
          Immuable après création.
        </span>
      </label>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <label class="form-control w-full">
          <span class="label-text text-sm mb-1">Libellé (en français)</span>
          <input v-model="form.libelle" class="input input-bordered input-sm w-full" placeholder="ex. Portugais" maxlength="80">
        </label>
        <label class="form-control w-full">
          <span class="label-text text-sm mb-1">Libellé natif</span>
          <input
            v-model="form.libelle_natif"
            class="input input-bordered input-sm w-full"
            placeholder="ex. Português"
            maxlength="80"
            :dir="form.direction"
          >
        </label>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <label class="form-control w-full">
          <span class="label-text text-sm mb-1">Sens d'écriture</span>
          <select v-model="form.direction" class="select select-bordered select-sm w-full">
            <option value="ltr">Gauche → droite (ltr)</option>
            <option value="rtl">Droite → gauche (rtl)</option>
          </select>
        </label>
        <label class="form-control w-full">
          <span class="label-text text-sm mb-1">Ordre dans le sélecteur</span>
          <input v-model.number="form.ordre" type="number" min="0" class="input input-bordered input-sm w-full">
        </label>
      </div>

      <label class="label cursor-pointer justify-start gap-3">
        <input
          v-model="form.actif"
          type="checkbox"
          class="toggle toggle-sm toggle-success"
          :disabled="formEstDefaut"
        >
        <span class="label-text">
          Proposée aux visiteurs
          <span v-if="formEstDefaut" class="text-xs text-base-content/60">(langue par défaut, toujours active)</span>
        </span>
      </label>
      <p v-if="formMode === 'creation'" class="text-xs text-base-content/60">
        Conseil : créez la langue inactive, traduisez ou importez ses clés, puis activez-la.
      </p>
    </AdminFormModal>

    <!-- Suppression -->
    <AdminDeleteConfirm
      v-model:visible="suppressionVisible"
      :loading="suppressionChargement"
      :message="suppressionCible
        ? `Supprimer la langue « ${suppressionCible.libelle} » (${suppressionCible.code}) ? Elle ne sera plus proposée aux visiteurs.`
        : ''"
      @confirmer="confirmerSuppression"
    />

    <!-- Import JSON -->
    <dialog class="modal" :class="{ 'modal-open': importVisible }">
      <div class="modal-box max-w-lg">
        <button
          class="btn btn-sm btn-circle btn-ghost absolute right-2 top-2"
          :disabled="importChargement"
          @click="fermerImport"
        >
          <font-awesome-icon icon="xmark" />
        </button>
        <h3 class="font-bold text-lg mb-4">
          <font-awesome-icon icon="upload" class="mr-2" />
          Importer des traductions — {{ importCible?.libelle }} ({{ importCible?.code }})
        </h3>

        <div class="space-y-4">
          <p class="text-sm text-base-content/70">
            Fichier JSON <code>{ "cle": "valeur" }</code>, plat ou imbriqué (les niveaux sont joints par des points).
            <template v-if="importCible?.est_defaut">
              Pour le français, une clé inconnue <strong>crée</strong> l'entrée du catalogue.
            </template>
            <template v-else>
              Les clés inconnues du catalogue sont ignorées et listées.
            </template>
          </p>

          <input
            ref="champFichier"
            type="file"
            accept="application/json,.json"
            class="file-input file-input-bordered file-input-sm w-full"
            :disabled="importChargement"
            @change="choisirFichier"
          >

          <label class="label cursor-pointer justify-start gap-3">
            <input v-model="importEcraser" type="checkbox" class="checkbox checkbox-sm" :disabled="importChargement">
            <span class="label-text">Écraser les valeurs existantes</span>
          </label>
          <p class="text-xs text-base-content/60 -mt-3">
            Décoché : seules les traductions manquantes sont ajoutées, les valeurs déjà saisies sont conservées.
          </p>

          <div v-if="importErreur" class="alert alert-error py-2 text-sm">{{ importErreur }}</div>

          <div v-if="importResultat" class="space-y-2">
            <div class="stats stats-vertical sm:stats-horizontal shadow-sm w-full">
              <div class="stat py-2 px-4">
                <div class="stat-title text-xs">Créées</div>
                <div class="stat-value text-xl text-success">{{ importResultat.crees }}</div>
              </div>
              <div class="stat py-2 px-4">
                <div class="stat-title text-xs">Mises à jour</div>
                <div class="stat-value text-xl text-info">{{ importResultat.mis_a_jour }}</div>
              </div>
              <div class="stat py-2 px-4">
                <div class="stat-title text-xs">Ignorées</div>
                <div class="stat-value text-xl">{{ importResultat.ignores }}</div>
              </div>
              <div class="stat py-2 px-4">
                <div class="stat-title text-xs">Inconnues</div>
                <div class="stat-value text-xl" :class="{ 'text-warning': importResultat.inconnues.length }">
                  {{ importResultat.inconnues.length }}
                </div>
              </div>
            </div>
            <details v-if="importResultat.inconnues.length" class="collapse collapse-arrow bg-base-200">
              <summary class="collapse-title text-sm font-medium min-h-0 py-2">
                Clés inconnues ({{ importResultat.inconnues.length }})
              </summary>
              <div class="collapse-content">
                <ul class="max-h-48 overflow-y-auto text-xs font-mono space-y-0.5">
                  <li v-for="c in importResultat.inconnues" :key="c">{{ c }}</li>
                </ul>
              </div>
            </details>
          </div>
        </div>

        <div class="modal-action">
          <button class="btn btn-ghost" :disabled="importChargement" @click="fermerImport">
            {{ importResultat ? 'Fermer' : 'Annuler' }}
          </button>
          <button
            v-if="!importResultat"
            class="btn btn-primary"
            :disabled="importChargement || !importFichier"
            @click="lancerImport"
          >
            <span v-if="importChargement" class="loading loading-spinner loading-sm" />
            <font-awesome-icon v-else icon="upload" class="mr-1" />
            Importer
          </button>
        </div>
      </div>
      <form method="dialog" class="modal-backdrop">
        <button @click.prevent="fermerImport">fermer</button>
      </form>
    </dialog>
  </div>
</template>
