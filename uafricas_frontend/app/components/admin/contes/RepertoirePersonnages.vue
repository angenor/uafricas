<script setup lang="ts">
/**
 * Le répertoire des personnages (feature 027, R7) : Leuk, Bouki, Anansi,
 * Kalulu… reviennent d'un conte à l'autre, leur fiche est écrite une fois.
 *
 * Modifier une fiche ne renvoie aucun conte en relecture (elle ne raconte pas
 * le conte), mais changer le NOM ou le TRAIT renvoie en revue les questions
 * « personnage ↔ trait » qui les portent.
 */
import type { PersonnageAdminAPI } from '~/composables/useAdminContes'
import { LICENCES_CONTE, messageErreurConte } from '~/composables/useAdminContes'
import { urlConte } from '~/composables/useContes'

const props = defineProps<{ personnages: PersonnageAdminAPI[] }>()
const emit = defineEmits<{ maj: [] }>()
const api = useAdminContes()

const vide = (): PersonnageAdminAPI => ({
  nom: '', nom_langue: null, langue: null, trait: '', symbolique: '', tradition: null,
  silhouette_url: null, largeur: null, hauteur: null, credit_auteur: null, licence: null, credit_source_url: null,
})
const edite = ref<PersonnageAdminAPI | null>(null)
const origine = ref<{ nom: string, trait: string } | null>(null)
const envoi = ref(false)
const erreur = ref('')

const ouvrir = (p?: PersonnageAdminAPI) => {
  erreur.value = ''
  edite.value = p ? { ...p } : vide()
  origine.value = p ? { nom: p.nom, trait: p.trait } : null
}
const changeQuestions = computed(() =>
  !!origine.value && !!edite.value && (origine.value.nom !== edite.value.nom || origine.value.trait !== edite.value.trait))

const televerser = async (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0]
  if (!f || !edite.value) return
  envoi.value = true
  try {
    const m = await api.deposerMedia('silhouette', f)
    Object.assign(edite.value, { silhouette_url: m.url, largeur: m.largeur, hauteur: m.hauteur })
  }
  catch (err) {
    erreur.value = messageErreurConte(err, 'La silhouette a été refusée.')
  }
  finally {
    envoi.value = false
  }
}

const enregistrer = async () => {
  if (!edite.value) return
  envoi.value = true
  erreur.value = ''
  try {
    if (edite.value.id) await api.modifierPersonnage(edite.value.id, edite.value)
    else await api.creerPersonnage(edite.value)
    edite.value = null
    emit('maj')
  }
  catch (e) {
    erreur.value = messageErreurConte(e)
  }
  finally {
    envoi.value = false
  }
}
defineExpose({ ouvrir })
</script>

<template>
  <div class="flex flex-col gap-3">
    <div class="flex items-center justify-between">
      <h3 class="font-semibold">Répertoire des personnages ({{ props.personnages.length }})</h3>
      <button type="button" class="btn btn-sm" @click="ouvrir()">Nouveau personnage</button>
    </div>
    <div class="overflow-x-auto">
      <table class="table table-sm">
        <thead><tr><th /><th>Nom</th><th>Trait</th><th>Tradition</th><th /></tr></thead>
        <tbody>
          <tr v-for="p in props.personnages" :key="p.id">
            <td><img v-if="p.silhouette_url" :src="urlConte(p.silhouette_url) ?? ''" alt="" class="h-8 w-8 object-contain"></td>
            <td>{{ p.nom }}<span v-if="p.nom_langue" class="opacity-60"> ({{ p.nom_langue }})</span></td>
            <td>{{ p.trait }}</td>
            <td class="text-sm opacity-80">{{ p.tradition }}</td>
            <td><button type="button" class="btn btn-ghost btn-xs" @click="ouvrir(p)">Modifier</button></td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="edite" class="modal modal-open" role="dialog" aria-modal="true">
      <form class="modal-box flex max-w-2xl flex-col gap-3" @submit.prevent="enregistrer">
        <h3 class="text-lg font-bold">{{ edite.id ? `Modifier ${edite.nom}` : 'Nouveau personnage' }}</h3>
        <div v-if="erreur" class="alert alert-error text-sm" role="alert">{{ erreur }}</div>
        <div v-if="changeQuestions" class="alert alert-warning text-sm">
          Changer le nom ou le trait renvoie en revue les questions « personnage ↔ trait » qui les portent.
        </div>
        <div class="grid gap-3 md:grid-cols-2">
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Nom</span><input v-model="edite.nom" class="input input-bordered w-full input-sm" required></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Trait (ex. la ruse)</span><input v-model="edite.trait" class="input input-bordered w-full input-sm" required></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Nom en langue</span><input v-model="edite.nom_langue" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Langue</span><input v-model="edite.langue" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col md:col-span-2"><span class="label-text mb-1 font-medium">Tradition (peuple ou aire culturelle)</span><input v-model="edite.tradition" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col md:col-span-2"><span class="label-text mb-1 font-medium">Ce qu'il représente</span><textarea v-model="edite.symbolique" rows="3" class="textarea textarea-bordered w-full textarea-sm" required /></label>
          <div class="flex flex-col md:col-span-2">
            <span class="label-text mb-1 font-medium">Silhouette (PNG ou WebP transparent)</span>
            <div class="flex items-center gap-3">
              <img v-if="edite.silhouette_url" :src="urlConte(edite.silhouette_url) ?? ''" alt="" class="h-16 w-16 rounded bg-base-200 object-contain">
              <input type="file" accept="image/png,image/webp" class="file-input file-input-bordered w-full file-input-sm" :disabled="envoi" @change="televerser">
            </div>
          </div>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Crédit de la silhouette</span><input v-model="edite.credit_auteur" class="input input-bordered w-full input-sm"></label>
          <label class="flex flex-col"><span class="label-text mb-1 font-medium">Licence</span>
            <select v-model="edite.licence" class="select select-bordered select-sm">
              <option :value="null">—</option>
              <option v-for="l in LICENCES_CONTE" :key="l.valeur" :value="l.valeur">{{ l.libelle }}</option>
            </select>
          </label>
        </div>
        <div class="modal-action">
          <button type="button" class="btn btn-ghost btn-sm" @click="edite = null">Annuler</button>
          <button type="submit" class="btn btn-primary btn-sm" :disabled="envoi">Enregistrer</button>
        </div>
      </form>
      <div class="modal-backdrop" @click="edite = null" />
    </div>
  </div>
</template>
