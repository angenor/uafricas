<script setup lang="ts">
/**
 * Signalements de contes (feature 027, FR-032). Aucun seuil de retrait
 * automatique : un conte relu par un référent ne disparaît pas sur des votes.
 * L'administration lit, puis renvoie le conte en relecture ou le retire depuis
 * son éditeur.
 */
import type { SignalementConteAPI } from '~/composables/useAdminContes'
import { MOTIFS_SIGNALEMENT_CONTE, messageErreurConte } from '~/composables/useAdminContes'

const api = useAdminContes()
const liste = ref<SignalementConteAPI[]>([])
const erreur = ref('')
const charger = async () => {
  try {
    liste.value = await api.listerSignalements()
  }
  catch (e) {
    erreur.value = messageErreurConte(e, 'Impossible de charger les signalements de contes.')
  }
}
onMounted(charger)
const traiter = async (id: string) => {
  await api.traiterSignalement(id).catch(() => {})
  await charger()
}
const ouverts = computed(() => liste.value.filter(s => !s.traite_at))
const date = (iso: string) => new Date(iso).toLocaleDateString('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' })
</script>

<template>
  <section class="flex flex-col gap-3">
    <h2 class="text-lg font-bold">Contes du terroir <span class="badge badge-sm" :class="ouverts.length ? 'badge-error' : 'badge-ghost'">{{ ouverts.length }}</span></h2>
    <div v-if="erreur" class="alert alert-error text-sm" role="alert">{{ erreur }}</div>
    <p v-else-if="!liste.length" class="text-sm opacity-60">Aucun signalement de conte.</p>
    <ul v-else class="space-y-2">
      <li v-for="s in liste" :key="s.id" class="card bg-base-100 shadow-sm" :class="s.traite_at ? 'opacity-60' : ''">
        <div class="card-body flex-row flex-wrap items-start gap-3 p-4 text-sm">
          <div class="min-w-0 flex-1">
            <p>
              <NuxtLink :to="`/admin/activites/contes/${s.conte_id}`" class="link font-semibold">{{ s.conte_titre }}</NuxtLink>
              · <span class="font-bold">{{ MOTIFS_SIGNALEMENT_CONTE[s.motif] ?? s.motif }}</span>
              <span class="opacity-60"> · {{ s.membre }} · {{ date(s.created_at) }}</span>
            </p>
            <p v-if="s.texte" class="mt-1 opacity-80">« {{ s.texte }} »</p>
          </div>
          <span v-if="s.traite_at" class="badge badge-ghost badge-sm">Traité</span>
          <button v-else type="button" class="btn btn-ghost btn-xs" @click="traiter(s.id)">Marquer traité</button>
        </div>
      </li>
    </ul>
  </section>
</template>
