<script setup lang="ts">
/**
 * Problèmes de droits de Librafrica (migration 107). Tout se règle d'abord entre
 * les deux personnes : l'équipe ne tranche qu'un désaccord qui dure. « Faux »
 * rouvre le texte selon les choix de son auteur ; trois faux suspendent le compte.
 */
definePageMeta({ layout: 'admin', middleware: ['admin'] })
useHead({ title: 'Librafrica : problèmes de droits, Admin' })

interface SignalementDroits {
  id: string, titre: string, ref: string, qui: string, courriel: string, qualite: string, motif: string
  reponse: string | null, confirme_le: string, auteur: string, faux: number
  etat: 'attente' | 'repondu' | 'retire' | 'abandonne' | 'faux' | 'fonde'
}
const { adminFetch } = useAdmin()
const { peut } = useAccesAdmin()
const modifiable = computed(() => peut('livre.modifier'))
const liste = ref<SignalementDroits[] | null>(null)
const erreur = ref('')
const info = ref('')
const aTrancher = ref<{ s: SignalementDroits, issue: 'faux' | 'fonde' } | null>(null)
const ETATS: Record<SignalementDroits['etat'], string> = {
  attente: 'Attend la réponse de l’auteur du dépôt', repondu: 'Désaccord : le texte reste fermé', retire: 'Pas de réponse en 14 jours : texte retiré',
  abandonne: 'Réglé entre eux', faux: 'Jugé faux', fonde: 'Jugé fondé',
}
const QUALITES: Record<string, string> = { auteur: 'l’auteur', coauteur: 'un co-auteur', editeur: 'l’éditeur ou la revue', commanditaire: 'celui qui a commandé l’étude', cite: 'une personne citée' }
const jour = (d: string) => new Date(d).toLocaleDateString('fr-FR', { day: 'numeric', month: 'long', year: 'numeric' })

async function charger() {
  try { liste.value = (await adminFetch<{ data: SignalementDroits[] }>('/api/admin/librafrica/droits')).data }
  catch (e) { erreur.value = (e as Error).message }
}
async function trancher() {
  const x = aTrancher.value
  if (!x) return
  erreur.value = info.value = ''
  try {
    const r = await adminFetch<{ data: { suspendu: boolean } }>(`/api/admin/librafrica/droits/${x.s.id}/juger`, { method: 'POST', body: { issue: x.issue } })
    info.value = r.data.suspendu ? 'Décision enregistrée. Troisième signalement faux : le compte est suspendu.' : 'Décision enregistrée. Les deux personnes sont prévenues.'
    aTrancher.value = null
    await charger()
  }
  catch (e) { erreur.value = (e as { data?: { error?: string } }).data?.error ?? (e as Error).message }
}
onMounted(charger)
</script>

<template>
  <div>
    <h1 class="mb-2 text-2xl font-bold">Librafrica : problèmes de droits</h1>
    <p class="mb-5 max-w-3xl">Un signalement confirmé ferme le texte tout de suite. Les deux personnes règlent la question entre elles. Tranchez seulement si on vous le demande, preuves en main.</p>
    <p v-if="info" role="status" class="alert alert-success mb-4">{{ info }}</p>
    <p v-if="erreur" role="alert" class="alert alert-error mb-4">{{ erreur }}</p>
    <p v-if="liste && !liste.length" class="card border border-base-300 bg-base-100 p-6">Aucun signalement.</p>
    <ul class="grid gap-3">
      <li v-for="s in liste" :key="s.id" class="card border border-base-300 bg-base-100 p-5">
        <div class="flex flex-wrap items-baseline justify-between gap-2"><NuxtLink :to="{ path: '/bibliotheque/numerique', query: { titre: s.ref } }" class="text-lg font-bold underline">{{ s.titre }}</NuxtLink><span class="font-semibold">{{ ETATS[s.etat] }}</span></div>
        <p class="mt-1 opacity-80">{{ s.qui }} ({{ QUALITES[s.qualite] }}), {{ s.courriel }}, le {{ jour(s.confirme_le) }}<template v-if="s.faux">. Signalements déjà jugés faux : {{ s.faux }}</template></p>
        <p class="mt-3 whitespace-pre-line">« {{ s.motif }} »</p>
        <p v-if="s.reponse" class="mt-3 whitespace-pre-line border-l-4 border-base-300 pl-3"><b>{{ s.auteur }} répond :</b> {{ s.reponse }}</p>
        <div v-if="modifiable && ['attente', 'repondu', 'retire'].includes(s.etat)" class="mt-4 flex flex-wrap gap-2">
          <template v-if="aTrancher?.s.id === s.id">
            <span class="self-center font-semibold">{{ aTrancher.issue === 'faux' ? 'Rouvrir le texte et compter un signalement faux ?' : 'Garder le texte fermé ?' }}</span>
            <button type="button" class="btn btn-primary btn-sm" @click="trancher">Confirmer</button><button type="button" class="btn btn-sm" @click="aTrancher = null">Annuler</button>
          </template>
          <template v-else><button type="button" class="btn btn-sm" @click="aTrancher = { s, issue: 'fonde' }">Signalement fondé</button><button type="button" class="btn btn-sm" @click="aTrancher = { s, issue: 'faux' }">Signalement faux</button></template>
        </div>
      </li>
    </ul>
  </div>
</template>
