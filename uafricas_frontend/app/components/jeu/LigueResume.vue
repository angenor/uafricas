<template>
  <!-- Résumé de la ligue de la semaine (feature 017, US1) : pour le rail de la
       page Activités. Sans ligue cette semaine, il invite à jouer. -->
  <section class="flex flex-col gap-3 rounded-[10px] border border-af-bordure bg-af-surface p-4">
    <header class="flex items-center justify-between gap-2">
      <h2 class="flex items-center gap-2 text-[15px]/[1.4] font-bold text-af-encre">
        <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-chocolat" />
        <template v-if="tableau?.ligue">Ligue {{ tableau.ligue.division.libelle }}</template>
        <template v-else>Ligue de la semaine</template>
      </h2>
      <NuxtLink v-if="tableau?.ligue" to="/activites/ligue" class="text-[12px]/[1.4] font-semibold text-af-chocolat hover:underline">
        Voir
      </NuxtLink>
    </header>

    <template v-if="tableau?.ligue">
      <div class="flex items-end gap-3">
        <p class="text-[32px]/[1] font-bold tabular-nums text-af-encre">{{ tableau.ligue.rang }}<sup class="text-[14px]">e</sup></p>
        <p class="pb-1 text-[13px]/[1.4] text-af-atone">sur {{ tableau.ligue.effectif }} · {{ tableau.ligue.score_semaine }} point{{ tableau.ligue.score_semaine > 1 ? 's' : '' }} cette semaine</p>
      </div>
      <p class="w-fit rounded-full px-2.5 py-0.5 text-[12px]/[1.4] font-semibold" :class="CLASSES_ZONE[tableau.ligue.zone]">
        {{ LIBELLES_ZONE[tableau.ligue.zone] }}
      </p>
      <p class="text-[12px]/[1.4] text-af-atone">Fin de la semaine {{ finSemaine }}</p>
    </template>
    <p v-else class="text-[13px]/[1.5] text-af-corps">
      Gagnez vos premiers points cette semaine pour rejoindre une ligue de 30 joueurs de votre niveau.
    </p>

    <p v-if="tableau?.semaine_precedente" class="border-t border-af-bordure pt-2 text-[12px]/[1.4] text-af-atone">
      Semaine dernière : {{ tableau.semaine_precedente.rang }}<sup>e</sup> en {{ tableau.semaine_precedente.division }},
      <strong class="text-af-corps">{{ LIBELLES_RESULTAT[tableau.semaine_precedente.resultat].toLowerCase() }}</strong>
    </p>
  </section>
</template>

<script setup lang="ts">
import type { TableauJoueurAPI, ZoneLigue } from '~/composables/useLigue'
import { LIBELLES_RESULTAT, LIBELLES_ZONE } from '~/composables/useLigue'

const props = defineProps<{ tableau: TableauJoueurAPI | null }>()

const CLASSES_ZONE: Record<ZoneLigue, string> = {
  montee: 'bg-af-vert/10 text-af-vert',
  maintien: 'bg-af-bordure text-af-corps',
  descente: 'bg-af-live/10 text-af-live',
}

const finSemaine = computed(() => {
  const fin = props.tableau?.ligue?.fin_semaine
  return fin
    ? new Date(fin).toLocaleString('fr-FR', { weekday: 'long', hour: '2-digit', minute: '2-digit', timeZone: 'Africa/Dakar' })
    : ''
})
</script>
