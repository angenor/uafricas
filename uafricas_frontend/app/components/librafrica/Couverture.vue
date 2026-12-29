<script setup lang="ts">
/**
 * La couverture se dessine seule : couleur = type, icône = domaine, forme =
 * pays, ligne du bas = du lieu où le travail est gardé au lieu dont il parle.
 * Une image déposée par l'auteur la remplace.
 */
import type { CarteLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ titre: CarteLibrafrica }>()
const { couleurs, nomType, lieuCourt, fichier } = useLibrafrica()

const c = computed(() => couleurs(props.titre))
const pays = computed(() => props.titre.territoires[0]?.toLowerCase() ?? '')
const boite = computed(() => {
  const b = CADRES_LIBRAFRICA[pays.value]
  if (!b) return null
  const marge = b[2] * 0.06
  return { vue: [b[0] - marge, b[1] - marge, b[2] + 2 * marge, b[3] + 2 * marge].join(' '), k: (b[2] + 2 * marge) / 150 }
})
const type = computed(() => enDeuxLignes(nomType(props.titre), 21, 24))
const auteur = computed(() => enDeuxLignes(props.titre.auteurs ?? '', 22, 27))
const garde = computed(() => { const g = props.titre.garde_a ?? ''; return g.length > 16 ? `${g.slice(0, 15)}…` : g })
const lieu = computed(() => { const l = lieuCourt(props.titre); return l.length > 18 ? `${l.slice(0, 17)}…` : l })
const taille = computed(() => ((garde.value + lieu.value).length > 23 ? 11.5 : 14))
/** Carte claire : dessin sombre dans la pastille, et l'inverse. */
const claire = computed(() => c.value?.carte.toUpperCase() === '#FFF1D6')
</script>

<template>
  <img v-if="titre.image" :src="fichier(titre.image)" alt="" loading="lazy" class="block aspect-[220/290] w-full rounded object-cover">
  <svg v-else-if="c" direction="ltr" viewBox="0 0 220 290" aria-hidden="true" class="block h-auto w-full rounded" font-family="Source Sans 3, sans-serif">
    <rect width="220" height="290" :fill="c.fond" />
    <rect width="9" height="290" :fill="c.encre" opacity=".16" />
    <text v-for="(l, i) in type" :key="i" x="26" :y="32 + i * 16" :fill="c.encre" font-weight="700" font-size="14">{{ l }}</text>
    <text x="26" :y="32 + type.length * 16" :fill="c.encre" font-size="14">{{ titre.annee }}</text>
    <template v-if="titre.domaine">
      <circle cx="187" cy="33" r="16" :fill="c.carte" />
      <path :d="TRAITS_LIBRAFRICA[titre.domaine]" transform="translate(177 23) scale(.835)" fill="none" :stroke="claire ? 'var(--color-af-chocolat-fonce)' : 'var(--color-af-surface)'" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
    </template>
    <svg v-if="boite" x="42" y="66" width="136" height="136" :viewBox="boite.vue">
      <use :href="`/librafrica/pays/${pays}.svg#p`" :fill="c.carte" />
      <circle v-if="titre.carte_x != null && titre.carte_y != null" :cx="titre.carte_x" :cy="titre.carte_y" :r="boite.k * 6" :fill="claire ? 'var(--color-af-orange)' : 'var(--color-af-or)'" :stroke="c.fond" :stroke-width="boite.k * 2" />
    </svg>
    <text v-for="(l, i) in auteur" :key="`a${i}`" x="26" :y="(auteur.length > 1 ? 216 : 226) + i * 17" :fill="c.encre" font-family="Young Serif, Georgia, serif" font-size="14">{{ l }}</text>
    <path d="M26 250H194" :stroke="c.encre" stroke-width="1.5" stroke-dasharray="2 5" stroke-linecap="round" />
    <circle cx="26" cy="250" r="4" :fill="c.encre" /><circle cx="194" cy="250" r="6" :fill="c.accent" />
    <text x="24" y="273" :fill="c.encre" :font-size="taille">{{ garde }}</text>
    <text x="196" y="273" text-anchor="end" :fill="c.accent" font-weight="700" :font-size="taille">{{ lieu }}</text>
  </svg>
</template>
