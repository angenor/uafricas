<template>
  <!--
    Le défi du jour ou de la semaine, en « ticket » (maquette
    `specs/maquettes-activites/defis-et-pages-de-jeu.html`) : une carte de
    couleur pleine — chocolat pour le jour, indigo pour la semaine, pour les
    distinguer sans lire —, un chrono, une pastille par épreuve et ce qu'on y
    gagne. Le bouton s'enfonce au clic, comme un bouton de jeu.
  -->
  <article
    class="relative isolate flex flex-col gap-4 overflow-hidden rounded-[20px] p-5 text-white"
    :class="jour ? 'bg-linear-135 from-[#7a2e0a] via-af-chocolat to-[#e0662a]' : 'bg-linear-135 from-[#1b1c4a] via-af-indigo to-[#4a3f9e]'"
  >
    <div class="absolute inset-0 -z-10 bg-[repeating-linear-gradient(45deg,rgb(255_255_255/0.06)_0_10px,transparent_10px_22px)]" aria-hidden="true" />
    <!-- Encoche de ticket -->
    <span class="absolute top-1/2 -right-3.5 size-7 -translate-y-1/2 rounded-full bg-af-fond" aria-hidden="true" />

    <header class="flex items-start justify-between gap-3">
      <div class="min-w-0">
        <p class="flex items-center gap-1.5 text-[12px] font-extrabold tracking-[0.12em] uppercase opacity-90">
          <font-awesome-icon :icon="jour ? 'fa-solid fa-bolt' : 'fa-solid fa-calendar-days'" />
          {{ jour ? 'Défi du jour' : 'Défi de la semaine' }}
        </p>
        <h3 class="mt-1 text-[22px]/[1.1] font-extrabold text-balance">
          {{ defi.titre || (jour ? 'La série du jour' : 'Le grand défi de la semaine') }}
        </h3>
      </div>
      <div class="flex min-w-[88px] shrink-0 flex-col items-center rounded-[14px] bg-black/25 px-3 py-2">
        <span class="text-[22px]/[1] font-extrabold tabular-nums">{{ reste }}</span>
        <span class="mt-0.5 text-[10px] tracking-[0.08em] uppercase opacity-80">restant</span>
      </div>
    </header>

    <!-- Une pastille par épreuve : les bonnes en vert. Le détail question par
         question n'est pas servi ici ; seul le compte des bonnes l'est. -->
    <ol class="flex flex-wrap gap-1.5" :aria-label="libellePastilles">
      <li
        v-for="k in defi.nombre_epreuves"
        :key="k"
        class="grid place-items-center rounded-full text-[11px] font-extrabold"
        :class="[
          defi.nombre_epreuves > 8 ? 'size-5' : 'size-7',
          k <= bonnes ? 'bg-[#2fbf4a]' : etat === 'termine' ? 'bg-af-live/80' : 'border-2 border-dashed border-white/50',
        ]"
        aria-hidden="true"
      >
        <font-awesome-icon v-if="k <= bonnes" icon="fa-solid fa-check" class="text-[10px]" />
        <template v-else-if="defi.nombre_epreuves <= 8 && etat !== 'termine'">{{ k }}</template>
      </li>
    </ol>

    <ul class="flex flex-wrap gap-2 text-[12.5px] font-bold" role="list">
      <template v-if="etat === 'termine'">
        <li class="rounded-full bg-white/15 px-2.5 py-1">
          <font-awesome-icon icon="fa-solid fa-star" class="text-af-or" /> {{ bonnes }} / {{ defi.nombre_epreuves }} bonnes
        </li>
        <li class="rounded-full bg-white/15 px-2.5 py-1">+{{ defi.ma_partie?.score_gagne ?? 0 }} de score</li>
      </template>
      <template v-else>
        <li class="rounded-full bg-white/15 px-2.5 py-1">
          <font-awesome-icon icon="fa-solid fa-trophy" class="text-af-or" /> Score de jeu à gagner
        </li>
        <li v-if="jour && serie > 0" class="rounded-full bg-white/15 px-2.5 py-1">
          <font-awesome-icon icon="fa-solid fa-fire" class="text-af-orange" /> Gardez votre série de {{ serie }} jour{{ serie > 1 ? 's' : '' }}
        </li>
        <li v-else class="rounded-full bg-white/15 px-2.5 py-1">La même série pour tous · un seul essai</li>
      </template>
    </ul>

    <div class="mt-auto flex flex-wrap items-center justify-between gap-3">
      <div v-if="etat !== 'a_jouer'" class="h-2.5 min-w-[120px] flex-1 overflow-hidden rounded-full bg-white/20" aria-hidden="true">
        <div class="h-full rounded-full bg-af-or" :style="{ width: `${Math.round((bonnes / Math.max(defi.nombre_epreuves, 1)) * 100)}%` }" />
      </div>
      <span v-else class="text-[13px] opacity-85">{{ defi.nombre_epreuves }} épreuves</span>

      <NuxtLink
        v-if="etat === 'termine'"
        :to="`/activites/defis/${defi.id}`"
        class="inline-flex items-center gap-2 rounded-full bg-white px-5 py-2.5 text-[14px] font-extrabold text-af-encre shadow-[0_4px_0_rgb(0_0_0/0.25)] transition active:translate-y-0.5 active:shadow-[0_1px_0_rgb(0_0_0/0.25)]"
      >
        <font-awesome-icon icon="fa-solid fa-ranking-star" /> Classement
      </NuxtLink>
      <button
        v-else
        type="button"
        :disabled="occupe"
        class="inline-flex items-center gap-2 rounded-full px-5 py-2.5 text-[14px] font-extrabold transition active:translate-y-0.5 disabled:opacity-60"
        :class="etat === 'en_cours'
          ? 'bg-white text-af-encre shadow-[0_4px_0_rgb(0_0_0/0.25)] active:shadow-[0_1px_0_rgb(0_0_0/0.25)]'
          : 'bg-af-orange text-af-encre shadow-[0_4px_0_#b4561f] active:shadow-[0_1px_0_#b4561f]'"
        @click="$emit('jouer', defi)"
      >
        <font-awesome-icon icon="fa-solid fa-play" />
        {{ etat === 'en_cours' ? 'Reprendre' : 'Relever le défi' }}
      </button>
    </div>
  </article>
</template>

<script setup lang="ts">
import { dureeRestante, type DefiAPI } from '~/composables/useJeu'

const props = defineProps<{
  defi: DefiAPI
  /** Heure du serveur à la lecture, pour dire le temps restant sans dépendre de l'horloge locale. */
  maintenant: string
  occupe?: boolean
  /** Jours consécutifs de défi du jour terminé. */
  serie?: number
}>()

defineEmits<{ jouer: [defi: DefiAPI] }>()

const jour = computed(() => props.defi.periodicite === 'jour')
const serie = computed(() => props.serie ?? 0)

/** `a_jouer`, `en_cours` (commencé, pas fini) ou `termine`. */
const etat = computed(() => {
  const partie = props.defi.ma_partie
  if (!partie) return 'a_jouer'
  return partie.etat === 'en_cours' ? 'en_cours' : 'termine'
})

const bonnes = computed(() => props.defi.ma_partie?.bonnes ?? 0)
const reste = computed(() => dureeRestante(props.defi.fin_at, props.maintenant))

const libellePastilles = computed(() =>
  etat.value === 'a_jouer'
    ? `${props.defi.nombre_epreuves} épreuves, aucune jouée`
    : `${bonnes.value} bonne${bonnes.value > 1 ? 's' : ''} réponse${bonnes.value > 1 ? 's' : ''} sur ${props.defi.nombre_epreuves}`,
)
</script>
