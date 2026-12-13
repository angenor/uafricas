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
const { t } = useI18n()
const { formaterDate } = useFormatLocale()

const modalRefusOuvert = ref(false)
const motifRefus = ref('')

const dateFormatee = (iso: string) =>
  formaterDate(iso, { day: '2-digit', month: 'short', year: 'numeric' })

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
  if (!confirm(t('afrolang.accompagnateur.confirmer_retrait'))) return
  const res = await retirerConsentement(props.recommandation.id)
  if (res) emit('actualisee')
}

const couleursStatut: Record<string, string> = {
  en_attente: 'bg-af-or/15 border-af-or/40 text-af-chocolat',
  acceptee: 'bg-af-vert/10 border-af-vert/30 text-af-vert',
  refusee: 'bg-af-fond border-af-bordure text-af-corps',
  retiree: 'bg-af-fond border-af-bordure text-af-corps',
}

/** Clés de traduction des statuts, traduites à l'affichage. */
const libelleStatut: Record<string, string> = {
  en_attente: 'afrolang.accompagnateur.statuts.en_attente',
  acceptee: 'afrolang.accompagnateur.statuts.acceptee',
  refusee: 'afrolang.accompagnateur.statuts.refusee',
  retiree: 'afrolang.accompagnateur.statuts.retiree',
}
</script>

<template>
  <article class="border rounded-lg p-4 mb-3" :class="couleursStatut[recommandation.statut_accompagnateur]">
    <header class="flex items-start justify-between gap-3 mb-3">
      <div class="flex-1 min-w-0">
        <div class="text-xs font-semibold uppercase tracking-wide mb-1">
          {{ libelleStatut[recommandation.statut_accompagnateur] ? $t(libelleStatut[recommandation.statut_accompagnateur]!) : recommandation.statut_accompagnateur }}
        </div>
        <h4 class="text-base font-semibold text-af-encre">
          {{ $t('afrolang.accompagnateur.salle', { titre: recommandation.salle.titre }) }}
        </h4>
        <p v-if="recommandation.salle.groupe_ethnique_nom" class="text-xs text-af-corps mt-0.5">
          {{ $t('afrolang.accompagnateur.groupe_ethnique', { nom: recommandation.salle.groupe_ethnique_nom }) }}
        </p>
      </div>
      <time class="text-xs text-af-atone shrink-0">{{ dateFormatee(recommandation.created_at) }}</time>
    </header>

    <div class="mb-3">
      <p class="text-xs text-af-corps mb-1">
        <i18n-t scope="global" keypath="afrolang.accompagnateur.recommande_par" tag="span">
          <template #auteur>
            <span class="font-medium">{{ recommandation.auteur.prenom }} {{ recommandation.auteur.nom }}</span>
          </template>
        </i18n-t>
      </p>
      <blockquote class="text-sm text-af-encre italic border-s-2 border-af-bordure ps-3 py-1">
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
        {{ $t('afrolang.accompagnateur.accepter') }}
      </button>
      <button type="button"
              :disabled="chargement"
              class="flex-1 inline-flex items-center justify-center gap-2 px-4 py-2 bg-af-surface text-af-corps border border-af-bordure text-sm rounded-md hover:bg-af-fond transition-colors disabled:opacity-50"
              @click="modalRefusOuvert = true">
        <font-awesome-icon icon="fa-solid fa-circle-xmark" />
        {{ $t('afrolang.accompagnateur.refuser') }}
      </button>
    </div>
    <div v-else-if="recommandation.statut_accompagnateur === 'acceptee'" class="flex gap-2">
      <button type="button"
              :disabled="chargement"
              class="inline-flex items-center gap-2 px-3 py-1.5 text-xs text-af-corps border border-af-bordure rounded-md hover:bg-af-surface transition-colors disabled:opacity-50"
              @click="onRetirer">
        <font-awesome-icon icon="fa-solid fa-arrow-rotate-left" class="text-xs" />
        {{ $t('afrolang.accompagnateur.retirer_consentement') }}
      </button>
    </div>

    <!-- Modal refus -->
    <Teleport to="body">
      <div v-if="modalRefusOuvert"
           class="fixed inset-0 z-50 bg-black/50 flex items-center justify-center p-4"
           @click.self="modalRefusOuvert = false">
        <div class="w-full max-w-md bg-af-surface rounded-lg shadow-md p-5">
          <h3 class="text-base font-semibold text-af-encre mb-3">{{ $t('afrolang.accompagnateur.refus_titre') }}</h3>
          <i18n-t scope="global" keypath="afrolang.accompagnateur.refus_explication" tag="p" class="text-xs text-af-corps mb-3">
            <template #pas_transmis>
              <strong>{{ $t('afrolang.accompagnateur.refus_pas_transmis') }}</strong>
            </template>
          </i18n-t>
          <textarea v-model="motifRefus"
                    rows="3"
                    maxlength="500"
                    :placeholder="$t('afrolang.accompagnateur.refus_placeholder')"
                    class="w-full px-3 py-2 border border-af-bordure rounded-md text-sm focus:outline-none focus:ring-2 focus:ring-custom-chocolat focus:border-transparent" />
          <div class="flex justify-end gap-2 mt-3">
            <button type="button" class="px-4 py-2 text-sm text-af-corps hover:bg-af-fond rounded-md" @click="modalRefusOuvert = false">
              {{ $t('commun.actions.annuler') }}
            </button>
            <button type="button"
                    :disabled="chargement"
                    class="px-4 py-2 text-sm font-medium text-white bg-af-faux hover:bg-af-faux rounded-md disabled:opacity-50"
                    @click="onRefuserConfirmer">
              {{ $t('afrolang.accompagnateur.confirmer_refus') }}
            </button>
          </div>
        </div>
      </div>
    </Teleport>
  </article>
</template>
