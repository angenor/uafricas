<script setup lang="ts">
/**
 * Relecture culturelle des contes (feature 027, FR-036, FR-037).
 *
 * Réservée aux personnes à qui l'administration a donné la permission
 * `conte.relire`. Le relecteur lit le conte entier (provenance, scènes, paris
 * avec leur vraie suite, variantes) puis l'approuve en attestant qu'il n'est
 * ni sacré ni initiatique, ou le renvoie avec un motif lisible par l'auteur.
 * Sa décision porte sur CE texte : toute modification ultérieure la périme.
 */
import type { ConteAdminAPI, ConteAdminListeAPI } from '~/composables/useAdminContes'
import { LICENCES_CONTE, messageErreurConte } from '~/composables/useAdminContes'
import { LIBELLES_SOURCE } from '~/composables/useContes'

definePageMeta({ layout: 'admin', middleware: ['admin'] })

const api = useAdminContes()
const file = ref<ConteAdminListeAPI[]>([])
const conte = ref<ConteAdminAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const message = ref('')
const envoi = ref(false)

const qualite = ref(import.meta.client ? localStorage.getItem('relecture-qualite') ?? '' : '')
const atteste = ref(false)
const motif = ref('')

const chargerFile = async () => {
  chargement.value = true
  erreur.value = ''
  try {
    file.value = await api.fileRelecture()
  }
  catch (e) {
    erreur.value = messageErreurConte(e, 'Impossible de charger la file de relecture.')
  }
  finally {
    chargement.value = false
  }
}
onMounted(chargerFile)

const ouvrir = async (id: string) => {
  erreur.value = ''
  atteste.value = false
  motif.value = ''
  try {
    conte.value = await api.obtenir(id)
  }
  catch (e) {
    erreur.value = messageErreurConte(e)
  }
}

const decider = async (approuver: boolean) => {
  if (!conte.value) return
  envoi.value = true
  erreur.value = ''
  try {
    if (approuver) await api.approuver(conte.value.id, qualite.value)
    else await api.renvoyer(conte.value.id, qualite.value, motif.value)
    localStorage.setItem('relecture-qualite', qualite.value)
    message.value = approuver ? `« ${conte.value.titre} » est approuvé : il peut être publié.` : `« ${conte.value.titre} » est renvoyé à son auteur.`
    conte.value = null
    await chargerFile()
  }
  catch (e) {
    erreur.value = messageErreurConte(e)
  }
  finally {
    envoi.value = false
  }
}
const licence = (v: string | null) => LICENCES_CONTE.find(l => l.valeur === v)?.libelle ?? v ?? '—'
</script>

<template>
  <div class="flex flex-col gap-5">
    <AdminPageHeader titre="Relecture des contes" sous-titre="Un conte n'est raconté qu'après la relecture d'une personne de sa tradition" />
    <div v-if="erreur" class="alert alert-error text-sm" role="alert">{{ erreur }}</div>
    <div v-if="message" class="alert alert-success text-sm" role="status">{{ message }}</div>

    <div class="grid gap-5 lg:grid-cols-[280px_1fr]">
      <aside class="flex flex-col gap-2">
        <h3 class="font-semibold">En attente ({{ file.length }})</h3>
        <div v-if="chargement" class="skeleton h-24 w-full" />
        <p v-else-if="!file.length" class="text-sm opacity-70">Aucun conte n'attend de relecture.</p>
        <ul v-else class="menu rounded-box bg-base-100 p-1">
          <li v-for="c in file" :key="c.id">
            <button type="button" :class="conte?.id === c.id ? 'active' : ''" @click="ouvrir(c.id)">
              <span class="flex flex-col items-start">
                <span>{{ c.titre }}</span>
                <span class="text-xs opacity-70">{{ c.peuple ?? '—' }} · {{ c.nombre_scenes }} scènes</span>
              </span>
            </button>
          </li>
        </ul>
      </aside>

      <section v-if="conte" class="flex flex-col gap-5">
        <div class="card bg-base-100 shadow-sm">
          <div class="card-body gap-3">
            <h2 class="card-title">{{ conte.titre }}</h2>
            <p v-if="conte.accroche" class="opacity-80">{{ conte.accroche }}</p>
            <dl class="grid gap-x-6 gap-y-2 text-sm md:grid-cols-2">
              <div><dt class="opacity-60">Peuple</dt><dd>{{ conte.peuple }}</dd></div>
              <div><dt class="opacity-60">Langue</dt><dd>{{ conte.langue }}</dd></div>
              <div><dt class="opacity-60">Pays</dt><dd>{{ conte.pays.map(p => p.nom).join(', ') || conte.region }}</dd></div>
              <div><dt class="opacity-60">Source</dt><dd>{{ conte.type_source ? LIBELLES_SOURCE[conte.type_source] : '—' }}</dd></div>
              <div v-if="conte.conteur"><dt class="opacity-60">Conteur</dt><dd>{{ conte.conteur }}</dd></div>
              <div v-if="conte.collecteur"><dt class="opacity-60">Recueilli par</dt><dd>{{ conte.collecteur }} ({{ conte.date_collecte }})<span v-if="conte.consentement_atteste"> · accord écrit attesté</span></dd></div>
              <div v-if="conte.auteur_reecriture"><dt class="opacity-60">Réécrit par</dt><dd>{{ conte.auteur_reecriture }}</dd></div>
              <div><dt class="opacity-60">Licence du texte</dt><dd>{{ licence(conte.licence_texte) }}</dd></div>
              <div class="md:col-span-2"><dt class="opacity-60">Contexte du récit</dt><dd>{{ conte.contexte_recit }}</dd></div>
              <div v-if="conte.references_sources" class="md:col-span-2"><dt class="opacity-60">Sources</dt><dd class="whitespace-pre-line">{{ conte.references_sources }}</dd></div>
              <div v-if="conte.formule_ouverture" class="md:col-span-2"><dt class="opacity-60">Formules</dt><dd>« {{ conte.formule_ouverture }} » … « {{ conte.formule_cloture }} »</dd></div>
              <div class="md:col-span-2"><dt class="opacity-60">Morale</dt><dd class="font-medium">{{ conte.morale }}</dd></div>
            </dl>
          </div>
        </div>

        <div v-for="(s, i) in conte.scenes" :key="s.id" class="card bg-base-100 shadow-sm">
          <div class="card-body gap-2">
            <h3 class="font-semibold">Scène {{ i + 1 }} — {{ s.titre }}</h3>
            <p class="text-xs opacity-60">Personnages : {{ s.personnages.map(p => p.nom).join(', ') || '—' }}</p>
            <template v-for="(f, j) in s.fragments" :key="j">
              <p v-if="f.moment === 'apres_pari' && (j === 0 || s.fragments[j - 1]!.moment !== 'apres_pari') && s.pari" class="mt-2 rounded bg-base-200 p-2 text-sm">
                <span class="font-semibold">Pari :</span> {{ s.pari.question }} —
                <span v-for="(suite, k) in s.pari.suites" :key="k" :class="k + 1 === s.pari.vraie ? 'font-semibold text-success' : 'opacity-70'">{{ suite }}<template v-if="k < s.pari.suites.length - 1"> · </template></span>
              </p>
              <p :class="f.moment === 'apres_pari' ? 'border-l-2 border-warning pl-2' : ''">{{ f.texte }}</p>
              <p v-if="f.texte_langue" class="text-sm italic opacity-70">{{ f.texte_langue }}</p>
            </template>
            <p v-if="s.savez_vous" class="mt-2 text-sm"><span class="font-semibold">Le saviez-vous :</span> {{ s.savez_vous }}</p>
          </div>
        </div>

        <div v-if="conte.variantes.length" class="card bg-base-100 shadow-sm">
          <div class="card-body gap-2">
            <h3 class="font-semibold">Variantes</h3>
            <p v-for="(v, i) in conte.variantes" :key="i" class="text-sm"><span class="font-semibold">{{ v.peuple }} :</span> {{ v.resume }} <span class="opacity-60">({{ v.source }})</span></p>
          </div>
        </div>

        <form class="card bg-base-100 shadow-sm" @submit.prevent>
          <div class="card-body gap-3">
            <h3 class="font-semibold">Votre décision</h3>
            <label class="flex flex-col">
              <span class="label-text mb-1 font-medium">Votre qualité (conteur, chercheur, membre de la communauté…)</span>
              <input v-model="qualite" class="input input-bordered w-full input-sm" required>
            </label>
            <label class="label cursor-pointer justify-start gap-3">
              <input v-model="atteste" type="checkbox" class="checkbox checkbox-sm">
              <span class="label-text mb-1 font-medium">J'atteste que ce conte n'est ni sacré ni initiatique, qu'il respecte sa tradition et peut être dit publiquement.</span>
            </label>
            <textarea v-model="motif" rows="2" class="textarea textarea-bordered w-full textarea-sm" placeholder="Motif du renvoi, lisible par l'auteur (obligatoire pour renvoyer)" />
            <div class="flex flex-wrap justify-end gap-2">
              <button type="button" class="btn btn-outline btn-sm" :disabled="envoi || !qualite.trim() || !motif.trim()" @click="decider(false)">Renvoyer à l'auteur</button>
              <button type="button" class="btn btn-success btn-sm" :disabled="envoi || !qualite.trim() || !atteste" @click="decider(true)">Approuver</button>
            </div>
          </div>
        </form>
      </section>
      <p v-else-if="file.length" class="text-sm opacity-70">Choisissez un conte à relire.</p>
    </div>
  </div>
</template>
