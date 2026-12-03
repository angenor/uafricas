<template>
  <!--
    Les missions d'un arrêt : un indice par détail à retrouver. Le libellé et
    l'explication n'existent qu'une fois le détail trouvé (ou passé) : avant,
    le serveur ne les a pas envoyés.
  -->
  <section class="flex flex-col gap-3" aria-labelledby="titre-missions">
    <div class="flex items-center justify-between gap-3">
      <h3 id="titre-missions" class="text-[14px] font-extrabold tracking-[0.06em] text-af-atone uppercase">
        À retrouver · {{ trouves }}/{{ arret.points.length }}
      </h3>
      <span v-if="arret.essais_manques > 0 && restants > 0" class="text-[13px] text-af-atone tabular-nums">
        {{ arret.essais_manques }} essai{{ arret.essais_manques > 1 ? 's' : '' }} manqué{{ arret.essais_manques > 1 ? 's' : '' }}
      </span>
    </div>

    <ul class="flex flex-col gap-2" role="list">
      <li
        v-for="p in arret.points"
        :key="p.id"
        class="flex gap-3 rounded-2xl border-2 px-4 py-3"
        :class="p.statut === 'trouve' ? 'border-af-vert/40 bg-af-vert/[0.06]' : p.statut === 'passe' ? 'border-af-bordure bg-af-surface' : 'border-af-bordure bg-af-surface'"
      >
        <span
          class="mt-0.5 grid size-7 shrink-0 place-items-center rounded-full text-[13px]"
          :class="p.statut === 'trouve' ? 'bg-af-vert text-white' : p.statut === 'passe' ? 'bg-af-atone-2 text-white' : 'border-2 border-dashed border-af-atone-2 text-af-atone'"
          aria-hidden="true"
        >
          <font-awesome-icon v-if="p.statut === 'trouve'" icon="fa-solid fa-check" />
          <font-awesome-icon v-else-if="p.statut === 'passe'" icon="fa-solid fa-eye" />
          <font-awesome-icon v-else icon="fa-solid fa-magnifying-glass" />
        </span>
        <div class="min-w-0 flex-1">
          <p class="text-[15px]/[1.4] font-semibold text-af-encre">
            {{ p.statut === 'a_trouver' ? p.indice : p.libelle }}
            <span v-if="!p.obligatoire" class="ml-1 text-[12px] font-normal text-af-atone">(bonus)</span>
          </p>
          <p v-if="p.explication" class="mt-1 text-[14px]/[1.5] text-af-corps">{{ p.explication }}</p>
          <p v-else-if="renforce(p.id)" class="mt-1 text-[14px]/[1.5] text-af-chocolat">
            <font-awesome-icon icon="fa-solid fa-lightbulb" class="mr-1" />{{ renforce(p.id) }}
          </p>
          <button
            v-if="arret.passer_dispo && p.statut === 'a_trouver'"
            type="button"
            class="mt-2 text-[13px] font-bold text-af-chocolat underline-offset-2 hover:underline"
            @click="$emit('passer', p.id)"
          >
            Passer ce détail (il comptera comme non trouvé)
          </button>
        </div>
      </li>
    </ul>

    <p class="sr-only" aria-live="polite">{{ annonce }}</p>
  </section>
</template>

<script setup lang="ts">
import type { ArretCourantAPI } from '~/composables/useVisites'

const props = defineProps<{ arret: ArretCourantAPI, annonce?: string }>()
defineEmits<{ passer: [pointId: string] }>()

const trouves = computed(() => props.arret.points.filter(p => p.statut !== 'a_trouver').length)
const restants = computed(() => props.arret.points.length - trouves.value)
const renforce = (id: string) => props.arret.indices_renforces.find(i => i.point_id === id)?.texte
</script>
