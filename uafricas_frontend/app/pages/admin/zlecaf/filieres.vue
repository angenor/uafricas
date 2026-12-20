<script setup lang="ts">
/**
 * AfroZmarket : les filières de chaque pays (10 au plus, ordonnées). Le seed
 * 022 en pose un premier jeu d'après les principales exportations ; on le
 * corrige ici pays par pays. Enregistrer remplace la liste du pays.
 */
import { FAMILLES_FILIERE, messageErreurZlecaf, type FiliereAPI } from '~/composables/useZlecaf'
import type { PaysFilieresAdmin } from '~/composables/useAdminZlecaf'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Filières AfroZmarket, Admin' })

const { listerPays, listerFilieres, filieresDuPays, remplacerFilieres, creerFiliere } = useAdminZlecaf()

const pays = ref<PaysFilieresAdmin[]>([])
const filieres = ref<FiliereAPI[]>([])
const iso = ref('')
const lignes = ref<Array<{ filiere_id: string, precision: string }>>([])
const ajout = ref('')
const chargement = ref(false)
const enregistrement = ref(false)
const erreur = ref<string | null>(null)
const succes = ref<string | null>(null)

const nouvelle = reactive({ nom: '', famille: 'agriculture' })

const nomFiliere = (id: string) => filieres.value.find(f => f.id === id)?.nom ?? '?'
const disponibles = computed(() => filieres.value.filter(f => !lignes.value.some(l => l.filiere_id === f.id)))

onMounted(async () => {
  const [p, f] = await Promise.all([listerPays(), listerFilieres()])
  pays.value = p ?? []
  filieres.value = f ?? []
  if (pays.value.length) iso.value = pays.value[0]!.code_iso2
})

watch(iso, async (valeur) => {
  if (!valeur) return
  chargement.value = true
  succes.value = null
  try {
    lignes.value = (await filieresDuPays(valeur)).map(f => ({ filiere_id: f.id, precision: f.precision ?? '' }))
  }
  finally {
    chargement.value = false
  }
})

const ajouter = () => {
  if (!ajout.value || lignes.value.length >= 10) return
  lignes.value.push({ filiere_id: ajout.value, precision: '' })
  ajout.value = ''
}
const deplacer = (i: number, d: -1 | 1) => {
  const j = i + d
  if (j < 0 || j >= lignes.value.length) return
  const [l] = lignes.value.splice(i, 1)
  lignes.value.splice(j, 0, l!)
}

const enregistrer = async () => {
  enregistrement.value = true
  erreur.value = null
  try {
    await remplacerFilieres(iso.value, lignes.value.map(l => ({ filiere_id: l.filiere_id, precision: l.precision.trim() || null })))
    const p = pays.value.find(x => x.code_iso2 === iso.value)
    if (p) p.nb_filieres = lignes.value.length
    succes.value = 'Filières enregistrées.'
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enregistrement.value = false
  }
}

const ajouterAuReferentiel = async () => {
  erreur.value = null
  try {
    const f = await creerFiliere(nouvelle.nom.trim(), nouvelle.famille)
    if (f) {
      filieres.value = (await listerFilieres()) ?? filieres.value
      nouvelle.nom = ''
      succes.value = `Filière « ${f.nom} » ajoutée au référentiel.`
    }
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
}
</script>

<template>
  <div>
    <AdminPageHeader titre="Filières AfroZmarket" sous-titre="Les 5 à 10 filières de chaque pays, par ordre d'importance" />

    <div v-if="succes" class="alert alert-success mb-4">
      <font-awesome-icon icon="circle-check" /><span>{{ succes }}</span>
    </div>
    <div v-if="erreur" class="alert alert-error mb-4">
      <font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span>
    </div>

    <div class="grid gap-6 lg:grid-cols-[18rem_1fr]">
      <div class="card bg-base-100 shadow-sm">
        <div class="card-body max-h-[70vh] overflow-y-auto p-2">
          <ul class="menu menu-sm">
            <li v-for="p in pays" :key="p.id">
              <button :class="{ active: iso === p.code_iso2 }" @click="iso = p.code_iso2">
                <span class="flex-1">{{ p.nom }}</span>
                <span class="badge badge-sm" :class="p.nb_filieres ? 'badge-ghost' : 'badge-warning'">{{ p.nb_filieres }}</span>
              </button>
            </li>
          </ul>
        </div>
      </div>

      <div class="flex flex-col gap-6">
        <div class="card bg-base-100 shadow-sm">
          <div class="card-body gap-4">
            <h2 class="card-title">{{ pays.find(p => p.code_iso2 === iso)?.nom }}</h2>

            <div v-if="chargement" class="flex justify-center py-8"><span class="loading loading-spinner" /></div>

            <template v-else>
              <p v-if="!lignes.length" class="text-sm text-base-content/60">Aucune filière.</p>
              <ol class="flex flex-col gap-2">
                <li v-for="(l, i) in lignes" :key="l.filiere_id" class="flex flex-wrap items-center gap-2 rounded border border-base-300 p-2">
                  <span class="badge badge-neutral">{{ i + 1 }}</span>
                  <span class="w-48 font-semibold">{{ nomFiliere(l.filiere_id) }}</span>
                  <input
                    v-model="l.precision"
                    type="text"
                    maxlength="300"
                    placeholder="Précision (facultatif) : 1er producteur mondial…"
                    class="input input-bordered input-sm min-w-48 flex-1"
                  />
                  <div class="join">
                    <button class="btn join-item btn-sm" :disabled="i === 0" aria-label="Monter" @click="deplacer(i, -1)">↑</button>
                    <button class="btn join-item btn-sm" :disabled="i === lignes.length - 1" aria-label="Descendre" @click="deplacer(i, 1)">↓</button>
                  </div>
                  <button class="btn btn-ghost btn-sm text-error" aria-label="Retirer" @click="lignes.splice(i, 1)">
                    <font-awesome-icon icon="trash" />
                  </button>
                </li>
              </ol>

              <div class="flex flex-wrap items-center gap-2">
                <select v-model="ajout" class="select select-bordered select-sm" :disabled="lignes.length >= 10">
                  <option value="">Ajouter une filière…</option>
                  <optgroup v-for="(libelle, cle) in FAMILLES_FILIERE" :key="cle" :label="libelle">
                    <option v-for="f in disponibles.filter(x => x.famille === cle)" :key="f.id" :value="f.id">{{ f.nom }}</option>
                  </optgroup>
                </select>
                <button class="btn btn-sm" :disabled="!ajout || lignes.length >= 10" @click="ajouter">Ajouter</button>
                <span class="text-sm text-base-content/60">{{ lignes.length }} / 10</span>
              </div>

              <div class="card-actions justify-end">
                <button class="btn btn-primary btn-sm" :disabled="enregistrement" @click="enregistrer">Enregistrer</button>
              </div>
            </template>
          </div>
        </div>

        <div class="card bg-base-100 shadow-sm">
          <div class="card-body gap-3">
            <h2 class="card-title text-base">Nouvelle filière au référentiel</h2>
            <div class="flex flex-wrap items-end gap-2">
              <input v-model="nouvelle.nom" type="text" maxlength="100" placeholder="Nom (ex. Mangue)" class="input input-bordered input-sm flex-1" />
              <select v-model="nouvelle.famille" class="select select-bordered select-sm">
                <option v-for="(libelle, cle) in FAMILLES_FILIERE" :key="cle" :value="cle">{{ libelle }}</option>
              </select>
              <button class="btn btn-sm" :disabled="!nouvelle.nom.trim()" @click="ajouterAuReferentiel">Ajouter</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
