<script setup lang="ts">
// Bannière pour une recommandation d'accompagnateur reçue
// (feature 001-ressources-fermeture-session, US1). Tailwind v4 pur.
import { ref } from 'vue'
import type { RecommandationRecueAPI } from '~/composables/useAfrolangAccompagnateur'
import { useAfrolangAccompagnateur } from '~/composables/useAfrolangAccompagnateur'

const props = defineProps<{
  recommandation: RecommandationRecueAPI
}>()

const emit = defineEmits<{
  (e: 'actualisee'): void
}>()

const { accepter, refuser, retirerConsentement, chargement } = useAfrolangAccompagnateur()

const modalRefusOuvert = ref(false)
const motifRefus = ref('')

const dateFormatee = (iso: string) =>
  new Date(iso).toLocaleDateString('fr-FR', { day: '2-digit', month: 'short', year: 'numeric' })

const onAccepter = async () => {
  const res = await accepter(props.recommandation.id)
  if (res) emit('actualisee')
}

const onRefuserConfirmer = async () => {
  const res = await refuser(props.recommandation.id, motifRefus.value.trim() || null)
  if (res) {
    modalRefusOuvert.value = false
    motifRefus.value = ''
    emit('actualisee')
  }
}

const onRetirer = async () => {
  if (!confirm('Retirer votre consentement comme accompagnateur ? Vous ne serez plus affiché publiquement.')) return
  const res = await retirerConsentement(props.recommandation.id)
  if (res) emit('actualisee')
}

const couleursStatut: Record<string, string> = {
  en_attente: 'bg-af-or/15 border-af-or/40 text-af-chocolat',
  acceptee: 'bg-af-vert/10 border-af-vert/30 text-af-vert',
  refusee: 'bg-af-fond border-af-bordure text-af-corps',
  retiree: 'bg-af-fond border-af-bordure text-af-corps',
}

const libelleStatut: Record<string, string> = {
  en_attente: 'En attente de votre réponse',
  acceptee: 'Accepté : visible publiquement',
  refusee: 'Refusé',
  retiree: 'Consentement retiré',
}
</script>

<template>
  <article class="border rounded-lg p-4 mb-3" :class="couleursStatut[recommandation.statut_accompagnateur]">
    <header class="flex items-start justify-between gap-3 mb-3">
      <div class="flex-1 min-w-0">
        <div class="text-xs font-semibold uppercase tracking-wide mb-1">
          {{ libelleStatut[recommandation.statut_accompagnateur] }}
        </div>
        <h4 class="text-base font-semibold text-af-encre">
          Salle « {{ recommandation.salle.titre }} »
        </h4>
        <p v-if="recommandation.salle.groupe_ethnique_nom" class="text-xs text-af-corps mt-0.5">
          Groupe ethnique : {{ recommandation.salle.groupe_ethnique_nom }}
        </p>
      </div>
      <time class="text-xs text-af-atone shrink-0">{{ dateFormatee(recommandation.created_at) }}</time>
    </header>

    <div class="mb-3">
      <p class="text-xs text-af-corps mb-1">
        Recommandé(e) par
        <span class="font-medium">{{ recommandation.auteur.prenom }} {{ recommandation.auteur.nom }}</span> :
      </p>
      <blockquote class="text-sm text-af-encre italic border-l-2 border-af-bordure pl-3 py-1">
        « {{ recommandation.motif_recommandation }} »
      </blockquote>
    </div>

    <!-- Actions selon statut -->
    <div v-if="recommandation.statut_accompagnateur === 'en_attente'" class="flex gap-2">
      <button type="button"
              :disabled="chargement"
              class="flex-1 inline-flex items-center justify-center gap-2 px-4 py-2 bg-custom-chocolat text-white text-sm rounded-md hover:bg-custom-chocolat/90 transition-colors disabled:opacity-50"
              @click="onAccepter">
        <font-awesome-icon icon="fa-solid fa-circle-check" />
        Accepter
      </button>
      <button type="button"
              :disabled="chargement"
              class="flex-1 inline-flex items-center justify-center gap-2 px-4 py-2 bg-af-surface text-af-corps border border-af-bordure text-sm rounded-md hover:bg-af-fond transition-colors disabled:opacity-50"
              @click="modalRefusOuvert = true">
        <font-awesome-icon icon="fa-solid fa-circle-xmark" />
        Refuser
      </button>
    </div>
    <div v-else-if="recommandation.statut_accompagnateur === 'acceptee'" class="flex gap-2">
      <button type="button"
              :disabled="chargement"
              class="inline-flex items-center gap-2 px-3 py-1.5 text-xs text-af-corps border border-af-bordure rounded-md hover:bg-af-surface transition-colors disabled:opacity-50"
              @click="onRetirer">
        <font-awesome-icon icon="fa-solid fa-arrow-rotate-left" class="text-xs" />
        Retirer mon consentement
      </button>
    </div>

    <!-- Modal refus -->
    <Teleport to="body">
      <div v-if="modalRefusOuvert"
           class="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4"
           @click.self="modalRefusOuvert = false">
        <div class="w-full max-w-md bg-af-surface rounded-lg shadow-md p-5">
          <h3 class="text-base font-semibold text-af-encre mb-3">Refuser cette recommandation</h3>
          <p class="text-xs text-af-corps mb-3">
            Le motif est facultatif et ne sera <strong>pas transmis</strong> à la personne qui vous a recommandé(e).
          </p>
          <textarea v-model="motifRefus"
                    rows="3"
                    maxlength="500"
                    placeholder="Motif interne (optionnel, ≤ 500 caractères)…"
                    class="w-full px-3 py-2 border border-af-bordure rounded-md text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat focus:border-transparent" />
          <div class="flex justify-end gap-2 mt-3">
            <button type="button" class="px-4 py-2 text-sm text-af-corps hover:bg-af-fond rounded-md" @click="modalRefusOuvert = false">
              Annuler
            </button>
            <button type="button"
                    :disabled="chargement"
                    class="px-4 py-2 text-sm font-medium text-white bg-af-faux hover:bg-af-faux rounded-md disabled:opacity-50"
                    @click="onRefuserConfirmer">
              Confirmer le refus
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </article>
</template>
