<template>
  <!-- Cartes de résultat du fil (feature 016, US5) : fin de manche, fin de
       bataille, podium de concours et duel entre amis. -->
  <article :id="`carte-jeu-${carte.id}`" class="overflow-hidden rounded-[10px] border border-af-bordure bg-af-surface">
    <header class="flex items-center gap-3 p-4 pb-3">
      <span class="grid size-11 shrink-0 place-items-center rounded-full bg-af-chocolat/10 text-af-chocolat">
        <font-awesome-icon :icon="`fa-solid fa-${icone}`" />
      </span>
      <div class="min-w-0">
        <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">{{ surtitre }}</p>
        <p class="truncate text-[14px]/[1.4] font-bold text-af-encre">{{ titre }}</p>
      </div>
    </header>

    <!-- Fin de manche -->
    <template v-if="carte.type === 'resultat_manche'">
      <div class="grid grid-cols-2 gap-1.5 px-4">
        <figure v-for="(p, i) in [carte.gagnant, carte.perdant]" :key="i" class="relative aspect-[4/3] overflow-hidden rounded-lg bg-af-bordure" :class="i === 1 && carte.issue !== 'egalite' && carte.issue !== 'sans_voix' ? 'opacity-55' : ''">
          <img v-if="p" :src="urlMedia(p.vignette_url) ?? ''" :alt="p.libelle" loading="lazy" class="size-full object-cover">
          <figcaption v-if="p" class="absolute inset-x-0 bottom-0 bg-gradient-to-t from-black/75 to-transparent p-2 pt-6 text-[12px]/[1.3] font-bold text-white">
            {{ p.libelle }}
          </figcaption>
        </figure>
      </div>
      <p class="px-4 py-3 text-[14px]/[1.5] text-af-corps">
        <template v-if="carte.issue === 'egalite'">Égalité parfaite : le tenant garde sa place.</template>
        <template v-else-if="carte.issue === 'sans_voix'">Aucun vote : le tenant garde sa place.</template>
        <template v-else>
          <strong class="text-af-encre">{{ carte.gagnant?.libelle }}</strong>
          l'emporte avec {{ carte.pourcentage_gagnant }} % des {{ carte.voix_total.toLocaleString('fr-FR') }} votes<template v-if="(carte.gagnant?.serie ?? 0) > 1"> : {{ carte.gagnant?.serie }} victoires d'affilée</template>.
        </template>
        <NuxtLink :to="`/activites/batailles/${carte.bataille.id}`" class="ml-1 font-semibold text-af-chocolat hover:underline">Voir la bataille</NuxtLink>
      </p>
    </template>

    <!-- Fin de bataille -->
    <template v-else-if="carte.type === 'fin_bataille'">
      <figure v-if="carte.champion" class="relative mx-4 aspect-[16/9] overflow-hidden rounded-lg bg-af-bordure">
        <img :src="urlMedia(carte.champion.vignette_url) ?? ''" :alt="carte.champion.libelle" loading="lazy" class="size-full object-cover">
        <figcaption class="absolute inset-x-0 bottom-0 flex items-center gap-2 bg-gradient-to-t from-black/80 to-transparent p-3 pt-10 text-white">
          <font-awesome-icon icon="fa-solid fa-crown" class="text-af-orange" />
          <span class="text-[15px]/[1.3] font-bold">{{ carte.champion.libelle }}</span>
        </figcaption>
      </figure>
      <p class="px-4 py-3 text-[14px]/[1.5] text-af-corps">
        Champion de la bataille avec {{ carte.manches_gagnees }} manche{{ carte.manches_gagnees > 1 ? 's' : '' }} gagnée{{ carte.manches_gagnees > 1 ? 's' : '' }}.
        <NuxtLink :to="`/activites/batailles/${carte.bataille.id}`" class="ml-1 font-semibold text-af-chocolat hover:underline">Voir le classement</NuxtLink>
      </p>
    </template>

    <!-- Podium de concours -->
    <template v-else-if="carte.type === 'podium_concours'">
      <ol class="grid grid-cols-3 gap-1.5 px-4">
        <li v-for="place in carte.podium" :key="place.rang" class="flex flex-col gap-1">
          <span class="relative aspect-square overflow-hidden rounded-lg bg-af-bordure">
            <img :src="urlMedia(place.vignette_url) ?? ''" :alt="`Photo de ${place.auteur}`" loading="lazy" class="size-full object-cover">
            <span class="absolute left-1.5 top-1.5 grid size-6 place-items-center rounded-full bg-af-surface text-[12px] font-bold text-af-chocolat">{{ place.rang }}</span>
          </span>
          <span class="truncate text-[12px]/[1.3] font-semibold text-af-encre">{{ place.auteur }}</span>
        </li>
      </ol>
      <p class="px-4 py-3 text-[14px]/[1.5]">
        <NuxtLink :to="`/activites/concours/${carte.concours_id}`" class="font-semibold text-af-chocolat hover:underline">Voir les résultats</NuxtLink>
      </p>
    </template>

    <!-- Bataille des alliances terminée -->
    <template v-else-if="carte.type === 'resultat_joute'">
      <p class="px-4 text-center text-[28px]/[1] font-bold tabular-nums text-af-encre">{{ carte.score.a }} – {{ carte.score.b }}</p>
      <p class="px-4 pt-2 text-center text-[14px]/[1.5] text-af-corps">
        <template v-if="carte.vainqueur">Victoire des <strong class="text-af-encre">{{ carte.joute.peuples[carte.vainqueur === 'a' ? 0 : 1] }}</strong>.</template>
        <template v-else>Match nul : l'alliance tient bon.</template>
      </p>
      <blockquote v-if="carte.griot" class="mx-4 mt-3 rounded-lg bg-af-fond px-3 py-2 text-[14px]/[1.5] text-af-encre">
        « {{ carte.griot.texte }} »
        <footer class="mt-1 text-[12px] text-af-atone">{{ carte.griot.auteur }}, réplique la plus votée</footer>
      </blockquote>
      <p class="px-4 py-3 text-[14px]/[1.5]">
        <NuxtLink :to="`/activites/joutes/${carte.joute.id}`" class="font-semibold text-af-chocolat hover:underline">Relire la joute</NuxtLink>
      </p>
    </template>

    <!-- Duel entre amis -->
    <template v-else-if="carte.type === 'duel'">
      <div class="flex items-center justify-center gap-4 px-4 pb-1">
        <div v-for="(j, i) in carte.joueurs" :key="j.id" class="flex flex-1 flex-col items-center gap-1" :class="i === 1 ? 'order-3' : ''">
          <AfricansAvatar :nom="j.nom" :taille="44" />
          <span class="max-w-full truncate text-[13px]/[1.3] font-bold text-af-encre">{{ j.nom }}</span>
          <span class="text-[20px]/[1] font-bold tabular-nums" :class="carte.vainqueur_id === j.id ? 'text-af-vert' : 'text-af-atone'">{{ j.score }}</span>
        </div>
        <span class="order-2 text-[13px] font-bold text-af-atone">contre</span>
      </div>
      <p class="px-4 py-3 text-center text-[14px]/[1.5] text-af-corps">
        <template v-if="carte.issue === 'nul'">Match nul.</template>
        <template v-else>
          Victoire de <strong class="text-af-encre">{{ carte.joueurs.find(j => j.id === carte.vainqueur_id)?.nom }}</strong>.
        </template>
        <NuxtLink to="/activites/duels" class="ml-1 font-semibold text-af-chocolat hover:underline">Défier un ami</NuxtLink>
      </p>
    </template>
  </article>
</template>

<script setup lang="ts">
import type { CarteJeuAPI } from '~/composables/useJeuFil'
import { urlMedia } from '~/utils/media'

type CarteResultat = Extract<CarteJeuAPI, { type: 'resultat_manche' | 'fin_bataille' | 'podium_concours' | 'duel' | 'resultat_joute' }>

const props = defineProps<{ carte: CarteResultat }>()

const icone = computed(() => ({
  resultat_manche: 'fire',
  fin_bataille: 'crown',
  podium_concours: 'trophy',
  duel: 'hand-fist',
  resultat_joute: 'feather',
})[props.carte.type])

const surtitre = computed(() => ({
  resultat_manche: 'Résultat de la manche',
  fin_bataille: 'Fin de la bataille',
  podium_concours: 'Podium du concours',
  duel: 'Duel entre amis',
  resultat_joute: 'Bataille des alliances',
})[props.carte.type])

const titre = computed(() => {
  const c = props.carte
  if (c.type === 'resultat_manche') return `${c.bataille.titre} · manche ${c.numero}`
  if (c.type === 'fin_bataille') return c.bataille.titre
  if (c.type === 'podium_concours') return c.titre
  if (c.type === 'resultat_joute') return `${c.joute.peuples[0]} contre ${c.joute.peuples[1]}`
  return c.joueurs.map(j => j.nom).join(' contre ')
})
</script>
