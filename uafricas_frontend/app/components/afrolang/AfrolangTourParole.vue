<template>
  <!-- Tour de parole (AfroLang, étape 2) : qui parle, qui attend, et le geste de chacun.
       Bandeau fin au-dessus des commandes, sur le fond nuit de la salle. -->
  <section
    class="flex flex-wrap items-center gap-x-4 gap-y-2 border-t border-white/10 bg-af-encre px-4 py-2 text-sm"
    :aria-label="$t('afrolang.seance.parole.titre')"
  >
    <p class="flex min-w-0 items-center gap-2" role="status" aria-live="polite">
      <font-awesome-icon :icon="['fas', 'microphone']" class="h-3.5 w-3.5 shrink-0 text-af-or" aria-hidden="true" />
      <span v-if="jeParle" class="font-semibold text-af-or">{{ $t('afrolang.seance.parole.toi') }}</span>
      <span v-else-if="etat.parole_a" class="truncate">
        {{ $t('afrolang.seance.parole.a_la_parole', { nom: etat.parole_a.nom }) }}
      </span>
      <span v-else class="text-white/70">{{ $t('afrolang.seance.parole.libre') }}</span>
    </p>

    <!-- La modération voit les demandes et y répond. -->
    <ul v-if="estModerateur && etat.demandes.length" class="flex flex-wrap items-center gap-2">
      <li
        v-for="d in etat.demandes"
        :key="d.utilisateur_id"
        class="flex items-center gap-1 rounded-full border border-white/20 py-0.5 ps-3 pe-1"
      >
        <font-awesome-icon :icon="['fas', 'hand']" class="h-3 w-3 text-af-or" aria-hidden="true" />
        <span class="max-w-40 truncate">{{ d.nom }}</span>
        <button
          type="button"
          class="rounded-full p-1.5 text-af-vert hover:bg-white/10 disabled:opacity-50"
          :disabled="occupe"
          :aria-label="$t('afrolang.seance.parole.donner_a', { nom: d.nom })"
          @click="donner(d.utilisateur_id)"
        >
          <font-awesome-icon :icon="['fas', 'check']" class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="rounded-full p-1.5 text-white/70 hover:bg-white/10 disabled:opacity-50"
          :disabled="occupe"
          :aria-label="$t('afrolang.seance.parole.refuser_a', { nom: d.nom })"
          @click="refuser(d.utilisateur_id)"
        >
          <font-awesome-icon :icon="['fas', 'xmark']" class="h-3.5 w-3.5" />
        </button>
      </li>
    </ul>
    <p v-else-if="etat.demandes.length" class="text-white/70">
      {{ $t('afrolang.seance.parole.en_attente', etat.demandes.length) }}
    </p>

    <div class="ms-auto flex items-center gap-2">
      <p v-if="erreur" class="text-af-or" role="alert">
        {{ erreur === ERREUR_GENERIQUE ? $t('commun.etats.erreur_generique') : erreur }}
      </p>
      <button
        v-if="jeParle || (estModerateur && etat.parole_a)"
        type="button"
        class="rounded border border-white/40 px-3 py-1.5 hover:bg-white/10 disabled:opacity-50"
        :disabled="occupe"
        @click="rendre"
      >
        {{ jeParle ? $t('afrolang.seance.parole.rendre') : $t('afrolang.seance.parole.reprendre') }}
      </button>
      <button
        v-if="!jeParle && !estModerateur"
        type="button"
        class="flex items-center gap-2 rounded px-3 py-1.5 disabled:opacity-50"
        :class="jaiDemande ? 'border border-white/40 hover:bg-white/10' : 'bg-af-or text-af-encre font-semibold'"
        :aria-pressed="jaiDemande"
        :disabled="occupe"
        @click="jaiDemande ? retirer() : demander()"
      >
        <font-awesome-icon :icon="['fas', 'hand']" class="h-3.5 w-3.5" aria-hidden="true" />
        {{ jaiDemande ? $t('afrolang.seance.parole.retirer') : $t('afrolang.seance.parole.demander') }}
      </button>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { Room } from 'livekit-client'
import { ERREUR_GENERIQUE } from '~/composables/useTourParole'

const props = defineProps<{
  sessionId: string
  room: Room | null
  estModerateur: boolean
}>()

const { etat, erreur, occupe, jeParle, jaiDemande, demander, retirer, donner, refuser, rendre } =
  useTourParole(() => props.sessionId, () => props.room)
</script>
