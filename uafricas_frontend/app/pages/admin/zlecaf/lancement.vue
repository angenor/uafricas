<script setup lang="ts">
/**
 * AfroZmarket : lancement pays par pays (migration 67). Ouvrir un pays,
 * nommer ses référents (membres actifs, par e-mail) ou les retirer. Un
 * référent publie, refuse et suspend les fiches nationales de son pays et
 * tranche les revendications ; ses décisions sont journalisées.
 */
import { messageErreurZlecaf, LIBELLES_LANCEMENT, type Lancement } from '~/composables/useZlecaf'
import type { LancementAdmin } from '~/composables/useAdminZlecaf'

definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Lancement AfroZmarket, Admin' })

const { listerLancement, changerLancement, nommerReferent, retirerReferent } = useAdminZlecaf()

const pays = ref<LancementAdmin[]>([])
const chargement = ref(false)
const erreur = ref<string | null>(null)
const succes = ref<string | null>(null)
const filtre = ref('')
const enCours = ref<string | null>(null)
const emails = reactive<Record<string, string>>({})

const charger = async () => {
  chargement.value = true
  try {
    pays.value = (await listerLancement()) ?? []
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    chargement.value = false
  }
}
onMounted(charger)

const visibles = computed(() => {
  const q = filtre.value.trim().toLowerCase()
  return q ? pays.value.filter(p => p.nom.toLowerCase().includes(q) || p.code_iso2.toLowerCase() === q) : pays.value
})
const nbOuverts = computed(() => pays.value.filter(p => p.lancement === 'ouvert').length)

const agir = async (cle: string, action: () => Promise<unknown>, message: string) => {
  enCours.value = cle
  erreur.value = null
  succes.value = null
  try {
    await action()
    succes.value = message
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurZlecaf(e)
  }
  finally {
    enCours.value = null
  }
}

const basculer = (p: LancementAdmin) => {
  const etat: Lancement = p.lancement === 'ouvert' ? 'bientot' : 'ouvert'
  agir(p.id, () => changerLancement(p.code_iso2, etat), `${p.nom} : ${LIBELLES_LANCEMENT[etat].toLowerCase()}.`)
}
const nommer = (p: LancementAdmin) => {
  const email = (emails[p.id] ?? '').trim()
  if (!email) return
  agir(p.id, async () => {
    await nommerReferent(p.code_iso2, email)
    emails[p.id] = ''
  }, `Référent nommé pour ${p.nom}.`)
}
const dateCourte = (iso?: string | null) => iso ? new Date(iso).toLocaleDateString('fr-FR') : ''
</script>

<template>
  <div>
    <AdminPageHeader titre="Lancement par pays" sous-titre="Ouvrir AfroZmarket pays par pays et nommer un référent pour chacun" />

    <div v-if="succes" class="alert alert-success mb-4">
      <font-awesome-icon icon="circle-check" /><span>{{ succes }}</span>
    </div>
    <div v-if="erreur" class="alert alert-error mb-4">
      <font-awesome-icon icon="circle-exclamation" /><span>{{ erreur }}</span>
    </div>

    <div class="alert mb-4 text-sm">
      <font-awesome-icon icon="circle-info" />
      <span>
        Un référent est un membre déjà inscrit. Il vérifie seul les fiches nationales de son pays et tranche les
        revendications « C’est mon organisation » ; les fiches continentales restent ici. « Ouvert » est affiché
        sur la carte et la page du pays, rien n’est bloqué dans un pays « Bientôt ».
      </span>
    </div>

    <div class="mb-4 flex flex-wrap items-center gap-3">
      <input v-model="filtre" type="search" class="input input-bordered input-sm w-64" placeholder="Filtrer un pays" />
      <span class="text-sm text-base-content/60">{{ nbOuverts }} pays ouvert{{ nbOuverts > 1 ? 's' : '' }} sur {{ pays.length }}</span>
    </div>

    <div v-if="chargement && !pays.length" class="flex justify-center py-12">
      <span class="loading loading-spinner loading-lg" />
    </div>

    <div v-else class="overflow-x-auto rounded-box bg-base-100 shadow-sm">
      <table class="table">
        <thead>
          <tr>
            <th>Pays</th>
            <th>État</th>
            <th class="text-right">Fiches</th>
            <th>Référents</th>
            <th>Nommer</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="p in visibles" :key="p.id">
            <td>
              <NuxtLink :to="`/marche-africain/zlecaf/${p.code_iso2.toLowerCase()}`" target="_blank" class="link link-hover font-semibold">{{ p.nom }}</NuxtLink>
              <div class="text-xs text-base-content/60">{{ p.code_iso2 }}</div>
            </td>
            <td>
              <button
                class="btn btn-xs"
                :class="p.lancement === 'ouvert' ? 'btn-success' : 'btn-outline'"
                :disabled="enCours === p.id"
                :title="p.lancement === 'ouvert' ? 'Repasser en « Bientôt »' : 'Ouvrir le pays'"
                @click="basculer(p)"
              >
                {{ LIBELLES_LANCEMENT[p.lancement] }}
              </button>
              <div v-if="p.ouvert_at" class="mt-1 text-xs text-base-content/60">depuis le {{ dateCourte(p.ouvert_at) }}</div>
            </td>
            <td class="text-right text-sm">
              {{ p.nb_publies }} publiées
              <div v-if="p.nb_en_attente || p.nb_revendications" class="text-xs text-warning">
                {{ p.nb_en_attente }} à vérifier · {{ p.nb_revendications }} revendic.
              </div>
            </td>
            <td>
              <ul v-if="p.referents.length" class="flex flex-col gap-1">
                <li v-for="r in p.referents" :key="r.id" class="flex items-center gap-2 text-sm">
                  <span>{{ r.nom }} <span class="text-base-content/60">· {{ r.email }}</span></span>
                  <button
                    class="btn btn-ghost btn-xs text-error"
                    :disabled="enCours === r.id"
                    title="Retirer ce référent"
                    @click="agir(r.id, () => retirerReferent(r.id), `${r.nom} n'est plus référent pour ${p.nom}.`)"
                  >
                    <font-awesome-icon icon="xmark" />
                  </button>
                </li>
              </ul>
              <span v-else class="text-sm text-base-content/50">Aucun</span>
            </td>
            <td>
              <form class="join" @submit.prevent="nommer(p)">
                <input v-model="emails[p.id]" type="email" class="input input-bordered input-sm join-item w-52" placeholder="E-mail du membre" />
                <button class="btn btn-sm join-item" :disabled="enCours === p.id || !emails[p.id]">Nommer</button>
              </form>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
