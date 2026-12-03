<script setup lang="ts">
/**
 * Ma ligue de la semaine (feature 017, US1) : 30 joueurs de même division,
 * classés par le score de jeu gagné depuis lundi. Les 7 premiers montent, les
 * 5 derniers descendent (moins dans une petite ligue).
 */
import type { LigueDetailAPI, TableauJoueurAPI, ZoneLigue } from '~/composables/useLigue'
import { LIBELLES_ZONE } from '~/composables/useLigue'

definePageMeta({ layout: false })
useHead({ title: 'Ma ligue | Activités | AfricanS' })

const userStore = useUserStore()
const { monTableau, obtenirLigue } = useLigue()

const tableau = ref<TableauJoueurAPI | null>(null)
const ligue = ref<LigueDetailAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')

const CLASSES_LIGNE: Record<ZoneLigue, string> = {
  montee: 'bg-af-vert/[0.06]',
  maintien: '',
  descente: 'bg-af-live/[0.05]',
}

onMounted(async () => {
  try {
    tableau.value = await monTableau()
    if (tableau.value?.ligue) ligue.value = await obtenirLigue(tableau.value.ligue.id)
  }
  catch {
    erreur.value = 'Impossible de charger votre ligue pour le moment.'
  }
  finally {
    chargement.value = false
  }
})

const finSemaine = computed(() => ligue.value
  ? new Date(ligue.value.fin_semaine).toLocaleString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', hour: '2-digit', minute: '2-digit', timeZone: 'Africa/Dakar' })
  : '')

/** Libellé d'une frontière de zone, posé au-dessus de la première ligne de la zone. */
const frontiere = (i: number): string | null => {
  const m = ligue.value?.membres
  if (!m) return null
  if (i === 0 && m[0]?.zone === 'montee') return LIBELLES_ZONE.montee
  if (i > 0 && m[i]?.zone !== m[i - 1]?.zone) return LIBELLES_ZONE[m[i]!.zone]
  return null
}
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Ma ligue' }]" />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <header>
        <h1 class="text-[24px]/[1.3] font-bold text-af-encre">
          {{ ligue ? `Ligue ${ligue.division.libelle}` : 'Ma ligue' }}
        </h1>
        <p class="mt-1 max-w-2xl text-[15px]/[1.6] text-af-corps">
          Chaque semaine, vous affrontez des joueurs de votre niveau. Les mieux classés montent d'une division
          dimanche soir, les derniers descendent.
          <template v-if="ligue">Fin de la semaine : {{ finSemaine }} (heure de Dakar).</template>
        </p>
      </header>

      <div v-if="chargement" class="h-96 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="erreur" class="text-[14px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
      <p v-else-if="!userStore.accessToken" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        <NuxtLink :to="{ path: '/login', query: { redirect: '/activites/ligue' } }" class="font-semibold text-af-chocolat hover:underline">Connectez-vous</NuxtLink>
        pour rejoindre une ligue.
      </p>
      <p v-else-if="!ligue" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        Vous n'êtes pas encore dans une ligue cette semaine. Jouez une partie, relevez un défi ou répondez à un
        « Vrai ou fake ? » pour la rejoindre.
        <NuxtLink to="/activites" class="mt-2 block font-semibold text-af-chocolat hover:underline">Aller aux activités</NuxtLink>
      </p>

      <div v-else class="grid gap-6 lg:grid-cols-[minmax(0,1fr)_260px]">
        <ol class="overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
          <template v-for="(m, i) in ligue.membres" :key="m.utilisateur_id">
            <li v-if="frontiere(i)" class="border-t border-af-bordure bg-af-fond px-4 py-1.5 text-[11px] font-semibold uppercase tracking-wide text-af-atone first:border-t-0">
              {{ frontiere(i) }}
            </li>
            <li class="flex items-center gap-3 border-t border-af-bordure px-4 py-2.5 first:border-t-0" :class="[CLASSES_LIGNE[m.zone], m.moi ? 'font-bold' : '']">
              <span class="w-6 text-right text-[14px] tabular-nums text-af-atone">{{ m.rang }}</span>
              <AfricansAvatar :nom="m.nom" :taille="32" />
              <span class="min-w-0 flex-1">
                <span class="block truncate text-[14px]/[1.4] text-af-encre">{{ m.moi ? 'Vous' : m.nom }}</span>
                <span v-if="m.pays" class="text-[12px]/[1.4] font-normal text-af-atone">{{ m.pays }}</span>
              </span>
              <span class="text-[15px] tabular-nums text-af-chocolat">{{ m.score }}</span>
            </li>
          </template>
        </ol>
        <div class="flex flex-col gap-4">
          <JeuLigueResume :tableau="tableau" />
          <JeuSerieResume v-if="tableau" :serie="tableau.serie" />
        </div>
      </div>
    </div>
  </NuxtLayout>
</template>
