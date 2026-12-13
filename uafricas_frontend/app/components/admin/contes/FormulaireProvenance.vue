<script setup lang="ts">
/**
 * Champs d'un conte et sa provenance (feature 027, FR-001 à FR-007).
 *
 * Les champs demandés changent avec le type de source : une collecte orale
 * nomme son conteur, son collecteur, la date et l'accord écrit ; une
 * réécriture nomme son auteur et cite ses sources ; une archive cite ses
 * références. Le serveur refuse de toute façon une soumission incomplète.
 */
import type { ConteChampsAPI } from '~/composables/useAdminContes'
import { LICENCES_CONTE } from '~/composables/useAdminContes'
import { urlConte } from '~/composables/useContes'

const champs = defineModel<ConteChampsAPI>({ required: true })
const props = defineProps<{
  pays: Array<{ pays_id: string, iso: string, nom: string, principal: boolean }>
  paysDispo: Array<{ id: string, nom: string }>
  proverbeLibelle?: string | null
}>()
const emit = defineEmits<{
  'pays': [liste: Array<{ pays_id: string, principal: boolean }>]
  'couverture': [fichier: File]
}>()

const api = useAdminContes()
const paysAjoute = ref('')
const ajouterPays = () => {
  if (!paysAjoute.value || props.pays.some(p => p.pays_id === paysAjoute.value)) return
  emit('pays', [...props.pays.map(p => ({ pays_id: p.pays_id, principal: p.principal })), { pays_id: paysAjoute.value, principal: props.pays.length === 0 }])
  paysAjoute.value = ''
}
const retirerPays = (id: string) =>
  emit('pays', props.pays.filter(p => p.pays_id !== id).map(p => ({ pays_id: p.pays_id, principal: p.principal })))
const rendrePrincipal = (id: string) =>
  emit('pays', props.pays.map(p => ({ pays_id: p.pays_id, principal: p.pays_id === id })))

// Proverbe : recherche dans les proverbes Codimoi publiés.
const recherche = ref('')
const proverbes = ref<Array<{ id: string, contenu: string, groupe_ethnique: string | null }>>([])
const libelleProverbe = ref(props.proverbeLibelle ?? null)
let minuterie: ReturnType<typeof setTimeout> | null = null
watch(recherche, (q) => {
  if (minuterie) clearTimeout(minuterie)
  if (q.trim().length < 3) {
    proverbes.value = []
    return
  }
  minuterie = setTimeout(async () => {
    proverbes.value = await api.chercherProverbes(q.trim()).catch(() => [])
  }, 300)
})
const choisirProverbe = (p: { id: string, contenu: string }) => {
  champs.value.proverbe_id = p.id
  libelleProverbe.value = p.contenu
  recherche.value = ''
  proverbes.value = []
}

const surCouverture = (e: Event) => {
  const f = (e.target as HTMLInputElement).files?.[0]
  if (f) emit('couverture', f)
}
</script>

<template>
  <div class="flex flex-col gap-6">
    <fieldset class="grid gap-4 md:grid-cols-2">
      <legend class="mb-2 text-sm font-semibold uppercase opacity-70">Le conte</legend>
      <label class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Titre</span>
        <input v-model="champs.titre" class="input input-bordered w-full input-sm" required>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Adresse (slug)</span>
        <input v-model="champs.slug" class="input input-bordered w-full input-sm font-mono">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Durée estimée (minutes)</span>
        <input v-model.number="champs.duree_minutes" type="number" min="1" max="60" class="input input-bordered w-full input-sm">
      </label>
      <label class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Accroche</span>
        <input v-model="champs.accroche" maxlength="300" class="input input-bordered w-full input-sm">
      </label>
      <div class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Couverture</span>
        <div class="flex items-center gap-3">
          <img v-if="champs.couverture_url" :src="urlConte(champs.couverture_url) ?? ''" alt="" class="h-16 w-24 rounded object-cover">
          <input type="file" accept="image/jpeg,image/png,image/webp" class="file-input file-input-bordered w-full file-input-sm" @change="surCouverture">
        </div>
      </div>
      <label class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Morale</span>
        <textarea v-model="champs.morale" rows="2" class="textarea textarea-bordered w-full textarea-sm" />
      </label>
      <div class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Fausses morales (2 ou 3 ; 3 pour que la question « morale » soit dérivée)</span>
        <div class="flex flex-col gap-2">
          <input v-for="(_, i) in champs.morales_leurres" :key="i" v-model="champs.morales_leurres[i]" class="input input-bordered w-full input-sm" :placeholder="`Fausse morale ${i + 1}`">
        </div>
      </div>
      <div class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Proverbe Codimoi qui porte la même leçon (facultatif)</span>
        <div v-if="champs.proverbe_id" class="flex items-center gap-2 text-sm">
          <span class="badge badge-outline">{{ libelleProverbe ?? 'Proverbe lié' }}</span>
          <button type="button" class="btn btn-ghost btn-xs" @click="champs.proverbe_id = null; libelleProverbe = null">Délier</button>
        </div>
        <input v-else v-model="recherche" class="input input-bordered w-full input-sm" placeholder="Chercher un proverbe (3 lettres au moins)">
        <ul v-if="proverbes.length" class="menu mt-1 rounded-box bg-base-200 text-sm">
          <li v-for="p in proverbes" :key="p.id">
            <button type="button" @click="choisirProverbe(p)">{{ p.contenu }}<span v-if="p.groupe_ethnique" class="opacity-60"> — {{ p.groupe_ethnique }}</span></button>
          </li>
        </ul>
      </div>
    </fieldset>

    <fieldset class="grid gap-4 md:grid-cols-2">
      <legend class="mb-2 text-sm font-semibold uppercase opacity-70">Provenance</legend>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Peuple ou communauté</span>
        <input v-model="champs.peuple" class="input input-bordered w-full input-sm">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Langue d'origine</span>
        <input v-model="champs.langue" class="input input-bordered w-full input-sm">
      </label>
      <div class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Pays (le principal porte la question « carte »)</span>
        <div class="flex flex-wrap gap-2">
          <span v-for="p in pays" :key="p.pays_id" class="badge gap-1" :class="p.principal ? 'badge-primary' : 'badge-outline'">
            {{ p.nom }}
            <button v-if="!p.principal" type="button" class="opacity-70 hover:opacity-100" title="Rendre principal" @click="rendrePrincipal(p.pays_id)">★</button>
            <button type="button" class="opacity-70 hover:opacity-100" :title="`Retirer ${p.nom}`" @click="retirerPays(p.pays_id)">✕</button>
          </span>
        </div>
        <div class="mt-2 flex gap-2">
          <select v-model="paysAjoute" class="select select-bordered select-sm">
            <option value="">Ajouter un pays…</option>
            <option v-for="p in paysDispo" :key="p.id" :value="p.id">{{ p.nom }}</option>
          </select>
          <button type="button" class="btn btn-sm" :disabled="!paysAjoute" @click="ajouterPays">Ajouter</button>
        </div>
      </div>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Région (si aucun pays)</span>
        <select v-model="champs.region" class="select select-bordered select-sm">
          <option :value="null">—</option>
          <option value="ouest">Afrique de l'Ouest</option>
          <option value="centre">Afrique centrale</option>
          <option value="est">Afrique de l'Est</option>
          <option value="nord">Afrique du Nord</option>
          <option value="australe">Afrique australe</option>
        </select>
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Type de source</span>
        <select v-model="champs.type_source" class="select select-bordered select-sm">
          <option :value="null">—</option>
          <option value="collecte_orale">Collecte orale</option>
          <option value="reecriture">Réécriture pour AfricanS</option>
          <option value="archive">Archive du domaine public</option>
        </select>
      </label>

      <template v-if="champs.type_source === 'collecte_orale'">
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Conteur ou conteuse</span>
          <input v-model="champs.conteur" class="input input-bordered w-full input-sm">
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Recueilli par</span>
          <input v-model="champs.collecteur" class="input input-bordered w-full input-sm">
        </label>
        <label class="flex flex-col">
          <span class="label-text mb-1 font-medium">Date de la collecte</span>
          <input v-model="champs.date_collecte" type="date" class="input input-bordered w-full input-sm">
        </label>
        <label class="label cursor-pointer justify-start gap-3">
          <input v-model="champs.consentement_atteste" type="checkbox" class="checkbox checkbox-sm">
          <span class="label-text mb-1 font-medium">Le conteur a donné son accord écrit pour la publication</span>
        </label>
      </template>
      <label v-if="champs.type_source === 'reecriture'" class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Auteur de la réécriture</span>
        <input v-model="champs.auteur_reecriture" class="input input-bordered w-full input-sm">
      </label>
      <label v-if="champs.type_source && champs.type_source !== 'collecte_orale'" class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Sources consultées (une par ligne, avec leur lien ou leur référence)</span>
        <textarea v-model="champs.references_sources" rows="3" class="textarea textarea-bordered w-full textarea-sm" />
      </label>
      <p v-if="champs.type_source === 'reecriture'" class="text-xs opacity-70 md:col-span-2">
        Aucune version écrite protégée ne se recopie : le texte est réécrit à partir de la trame traditionnelle.
      </p>

      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Licence du texte</span>
        <select v-model="champs.licence_texte" class="select select-bordered select-sm">
          <option :value="null">—</option>
          <option v-for="l in LICENCES_CONTE" :key="l.valeur" :value="l.valeur">{{ l.libelle }}</option>
        </select>
      </label>
      <label class="flex flex-col md:col-span-2">
        <span class="label-text mb-1 font-medium">Quand et pourquoi le raconte-t-on ?</span>
        <textarea v-model="champs.contexte_recit" rows="3" class="textarea textarea-bordered w-full textarea-sm" />
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Formule d'ouverture</span>
        <input v-model="champs.formule_ouverture" class="input input-bordered w-full input-sm">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">… en langue d'origine</span>
        <input v-model="champs.formule_ouverture_langue" class="input input-bordered w-full input-sm">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">Formule de clôture</span>
        <input v-model="champs.formule_cloture" class="input input-bordered w-full input-sm">
      </label>
      <label class="flex flex-col">
        <span class="label-text mb-1 font-medium">… en langue d'origine</span>
        <input v-model="champs.formule_cloture_langue" class="input input-bordered w-full input-sm">
      </label>
    </fieldset>
  </div>
</template>
