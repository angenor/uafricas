<template>
  <!--
    La semaine de la série des défis du jour : une case par jour, du lundi au
    dimanche (UTC, comme les défis). Les jours de la série en cours portent
    une flamme, la case du jour bat tant que le défi n'est pas fait. Seul le
    nombre de jours consécutifs est connu : on en déduit les cases, sans
    historique jour par jour.
  -->
  <div class="flex flex-col gap-3">
    <p class="flex flex-wrap items-baseline justify-between gap-2 text-[14px] text-af-corps">
      <span class="font-extrabold text-af-encre">
        <font-awesome-icon icon="fa-solid fa-fire" class="text-af-orange" />
        {{ serie > 0 ? `${serie} défi${serie > 1 ? 's' : ''} du jour d'affilée` : 'Allumez votre première flamme' }}
      </span>
      <span class="text-[12.5px] text-af-atone">{{ faitAujourdhui ? 'Flamme du jour allumée, à demain !' : 'Un défi par jour pour garder la flamme' }}</span>
    </p>
    <ol class="grid grid-cols-7 gap-1.5 sm:gap-2" aria-label="Votre semaine de défis">
      <li v-for="j in jours" :key="j.date" class="flex flex-col items-center gap-1">
        <span
          class="grid aspect-square w-full max-w-14 place-items-center rounded-xl text-[18px] sm:text-[20px]"
          :class="{
            'bg-linear-160 from-[#ffb36b] to-af-orange text-white shadow-[0_3px_0_#c45a1c]': j.etat === 'fait',
            'border-[3px] border-af-orange bg-af-surface text-af-chocolat motion-safe:animate-pulse': j.etat === 'aujourdhui',
            'bg-af-bordure/40': j.etat === 'manque',
            'bg-af-bordure/30 text-af-atone-2': j.etat === 'futur',
          }"
          :aria-label="`${j.libelleLong} : ${ETATS[j.etat]}`"
        >
          <font-awesome-icon v-if="j.etat === 'fait'" icon="fa-solid fa-fire" />
          <font-awesome-icon v-else-if="j.etat === 'aujourdhui'" icon="fa-solid fa-bolt" />
        </span>
        <span class="text-[11px] font-semibold" :class="j.etat === 'aujourdhui' ? 'text-af-chocolat' : 'text-af-atone'">{{ j.libelle }}</span>
      </li>
    </ol>
  </div>
</template>

<script setup lang="ts">
const props = defineProps<{
  /** Jours consécutifs de défi du jour terminé (aujourd'hui compris s'il l'est). */
  serie: number
  faitAujourdhui: boolean
  /** Heure du serveur. */
  maintenant: string
}>()

const ETATS = { fait: 'défi réussi', aujourdhui: 'à jouer aujourd\'hui', manque: 'manqué', futur: 'à venir' } as const
const NOMS = ['lun', 'mar', 'mer', 'jeu', 'ven', 'sam', 'dim']
const NOMS_LONGS = ['Lundi', 'Mardi', 'Mercredi', 'Jeudi', 'Vendredi', 'Samedi', 'Dimanche']

const jours = computed(() => {
  const ref = new Date(props.maintenant)
  const auj = Date.UTC(ref.getUTCFullYear(), ref.getUTCMonth(), ref.getUTCDate())
  const rangAuj = (ref.getUTCDay() + 6) % 7 // lundi = 0
  const JOUR = 86_400_000
  return NOMS.map((libelle, i) => {
    const ecart = rangAuj - i // jours avant aujourd'hui
    let etat: keyof typeof ETATS
    if (ecart < 0) etat = 'futur'
    else if (ecart === 0) etat = props.faitAujourdhui ? 'fait' : 'aujourdhui'
    else {
      // La série compte aujourd'hui seulement s'il est fait.
      const veille = props.faitAujourdhui ? props.serie - 1 : props.serie
      etat = ecart <= veille ? 'fait' : 'manque'
    }
    return { date: auj - ecart * JOUR, libelle: ecart === 0 ? 'auj.' : libelle, libelleLong: ecart === 0 ? 'Aujourd\'hui' : NOMS_LONGS[i]!, etat }
  })
})
</script>
