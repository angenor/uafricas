<script setup lang="ts">
/**
 * Le plateau du Tour d'Afrique (feature 020, US2), posé sur la carte commune.
 *
 * Tout l'état vient du serveur (`GET /api/jeu/tour`) : ce composant ne déduit
 * rien, il colore. La couleur dit l'état, le calque ajoute les étoiles, les
 * cadenas et le départ ; la liste sous la carte rend les pays jouables
 * atteignables au clavier et par lecteur d'écran — et rend cliquables les
 * micro-États, trop petits pour le doigt sur la carte.
 */
import type { PaysPlateauAPI, PlateauAPI } from '~/composables/useTourAfrique'

const props = withDefaults(defineProps<{
  /** Plateau du membre ; null pour un visiteur (carte neutre). */
  plateau: PlateauAPI | null
  /** ISO2 sélectionné. */
  selection?: string | null
  /** Pays qui viennent de s'ouvrir : ils pulsent (si l'appareil l'accepte). */
  nouveauxPays?: string[]
}>(), {
  selection: null,
  nouveauxPays: () => [],
})

const emit = defineEmits<{ choisir: [pays: PaysPlateauAPI] }>()

const parIso = computed(() => {
  const table: Record<string, PaysPlateauAPI> = {}
  for (const p of props.plateau?.pays ?? []) table[p.iso.toLowerCase()] = p
  return table
})

const nouveaux = computed(() => new Set(props.nouveauxPays.map(i => i.toLowerCase())))

const COULEURS = {
  reussi: '#228B22',
  reussiTroisEtoiles: '#14601a',
  ouvert: '#f3b48a',
  bientot: '#d1d5db',
  voile: '#9ca3af',
  neutre: '#e5e7eb',
} as const

const couleur = (_v: number, iso: string): string => {
  const p = parIso.value[iso]
  if (!p) return COULEURS.neutre
  if (p.etat === 'reussi') return p.etoiles >= 3 ? COULEURS.reussiTroisEtoiles : COULEURS.reussi
  return COULEURS[p.etat]
}

const LIBELLES_ETAT: Record<PaysPlateauAPI['etat'], string> = {
  reussi: 'Étape réussie',
  ouvert: 'À jouer',
  bientot: 'Bientôt disponible',
  voile: 'Voilé : réussissez un pays voisin',
}

const libelleBulle = (_v: number, iso: string): string => {
  const p = parIso.value[iso]
  if (!p) return ''
  if (p.etat === 'reussi') return `${LIBELLES_ETAT.reussi} · ${p.etoiles} étoile${p.etoiles > 1 ? 's' : ''}`
  return LIBELLES_ETAT[p.etat]
}

// Tout pays du plateau ouvre sa fiche : seuls « ouvert » et « réussi » s'y
// jouent, « bientôt » et « voilé » y disent pourquoi (sur mobile, la bulle de
// survol n'existe pas).
const estCliquable = (iso: string) => !!parIso.value[iso]

const classePays = (iso: string): string | undefined => {
  if (nouveaux.value.has(iso)) return 'pays-nouveau'
  if (parIso.value[iso]?.etat === 'voile') return 'tour-voile'
  return undefined
}

const choisirIso = (iso: string) => {
  const p = parIso.value[iso]
  if (p) emit('choisir', p)
}

const centres = ref<Record<string, { x: number, y: number }>>({})

const reussis = computed(() => (props.plateau?.pays ?? []).filter(p => p.etat === 'reussi'))
const voiles = computed(() => (props.plateau?.pays ?? []).filter(p => p.etat === 'voile'))
const depart = computed(() => props.plateau?.depart?.toLowerCase() ?? null)

/** Pays jouables, ouverts d'abord, triés par nom. */
const jouables = computed(() =>
  (props.plateau?.pays ?? [])
    .filter(p => p.etat === 'ouvert' || p.etat === 'reussi')
    .sort((a, b) => (a.etat === b.etat ? a.nom.localeCompare(b.nom, 'fr') : a.etat === 'ouvert' ? -1 : 1)),
)

/** Petite étoile à 5 branches, centrée sur (0,0), de rayon r. */
const cheminEtoile = (r: number) => {
  const pts: string[] = []
  for (let k = 0; k < 10; k++) {
    const rayon = k % 2 === 0 ? r : r * 0.45
    const angle = -Math.PI / 2 + (k * Math.PI) / 5
    pts.push(`${(rayon * Math.cos(angle)).toFixed(2)},${(rayon * Math.sin(angle)).toFixed(2)}`)
  }
  return `M${pts.join('L')}Z`
}
const ETOILE = cheminEtoile(1.9)
</script>

<template>
  <div class="flex flex-col gap-4">
    <div class="rounded-lg border border-af-bordure bg-af-surface p-2 sm:p-4">
      <CommonCarteAfriqueValeurs
        :comptes="{}"
        :selected-iso="selection"
        :couleur="couleur"
        :libelle-bulle="libelleBulle"
        :est-cliquable="estCliquable"
        :classe-pays="classePays"
        bulle-vide=""
        @select="choisirIso"
        @centres="c => { centres = c }"
      >
        <template #calque>
          <g v-if="plateau" aria-hidden="true" class="pointer-events-none">
            <!-- Étoiles des pays réussis : 1 à 3, côte à côte. -->
            <template v-for="p in reussis" :key="`e-${p.iso}`">
              <g
                v-if="centres[p.iso.toLowerCase()] && p.etoiles > 0"
                :transform="`translate(${centres[p.iso.toLowerCase()]!.x} ${centres[p.iso.toLowerCase()]!.y})`"
              >
                <path
                  v-for="k in p.etoiles"
                  :key="k"
                  :d="ETOILE"
                  :transform="`translate(${(k - (p.etoiles + 1) / 2) * 3.6} 0)`"
                  fill="#fbbf24"
                  stroke="#7c2d12"
                  stroke-width="0.3"
                />
              </g>
            </template>
            <!-- Cadenas des pays voilés. -->
            <template v-for="p in voiles" :key="`c-${p.iso}`">
              <g
                v-if="centres[p.iso.toLowerCase()]"
                :transform="`translate(${centres[p.iso.toLowerCase()]!.x} ${centres[p.iso.toLowerCase()]!.y})`"
                opacity="0.75"
              >
                <path d="M-1.1 -0.4 V-1.3 A1.1 1.1 0 0 1 1.1 -1.3 V-0.4" fill="none" stroke="#374151" stroke-width="0.45" />
                <rect x="-1.6" y="-0.5" width="3.2" height="2.4" rx="0.4" fill="#374151" />
              </g>
            </template>
            <!-- Pastille du départ. -->
            <g
              v-if="depart && centres[depart]"
              :transform="`translate(${centres[depart]!.x} ${centres[depart]!.y + (parIso[depart]?.etoiles ? 3.6 : 0)})`"
            >
              <circle r="2.4" fill="#A54A1C" stroke="#fff" stroke-width="0.6" />
              <circle r="0.9" fill="#fff" />
            </g>
          </g>
        </template>
      </CommonCarteAfriqueValeurs>

      <!-- Légende : la couleur porte l'information, elle doit se lire. -->
      <ul v-if="plateau" class="mt-3 flex flex-wrap gap-x-4 gap-y-1.5 px-2 text-[12px]/[1.4] text-af-corps">
        <li class="flex items-center gap-1.5"><span class="size-3 rounded-sm" :style="{ background: COULEURS.reussi }" />Réussi</li>
        <li class="flex items-center gap-1.5"><span class="size-3 rounded-sm" :style="{ background: COULEURS.ouvert }" />À jouer</li>
        <li class="flex items-center gap-1.5"><span class="size-3 rounded-sm" :style="{ background: COULEURS.bientot }" />Bientôt</li>
        <li class="flex items-center gap-1.5"><span class="size-3 rounded-sm opacity-70" :style="{ background: COULEURS.voile }" />Voilé</li>
        <li class="flex items-center gap-1.5"><span class="size-3 rounded-full border-2 border-white bg-af-chocolat ring-1 ring-af-chocolat" />Départ</li>
      </ul>
    </div>

    <!-- Les pays jouables, en liste : clavier, lecteur d'écran, micro-États. -->
    <section v-if="jouables.length" aria-labelledby="titre-pays-jouables">
      <h3 id="titre-pays-jouables" class="text-[15px]/[1.4] font-bold text-af-encre">Pays jouables</h3>
      <ul class="mt-2 flex flex-wrap gap-2">
        <li v-for="p in jouables" :key="p.iso">
          <button
            type="button"
            class="inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-[13px]/[1.3] font-semibold transition focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
            :class="[
              selection === p.iso.toLowerCase()
                ? 'border-af-chocolat bg-af-chocolat text-white'
                : p.etat === 'reussi'
                  ? 'border-af-vert/40 bg-af-vert/10 text-af-vert hover:border-af-vert'
                  : 'border-af-chocolat/40 bg-af-chocolat/10 text-af-chocolat hover:border-af-chocolat',
              nouveaux.has(p.iso.toLowerCase()) ? 'ring-1 ring-af-chocolat ring-offset-1' : '',
            ]"
            :aria-pressed="selection === p.iso.toLowerCase()"
            @click="emit('choisir', p)"
          >
            <font-awesome-icon v-if="p.iso.toLowerCase() === depart" icon="fa-solid fa-flag" class="text-[11px]" />
            {{ p.nom }}
            <span v-if="p.etat === 'reussi'" class="inline-flex items-center gap-0.5 text-af-or">
              <font-awesome-icon icon="fa-solid fa-star" class="text-[10px]" />{{ p.etoiles }}
            </span>
            <span class="sr-only">: {{ p.etat === 'reussi' ? `réussi, ${p.etoiles} étoile${p.etoiles > 1 ? 's' : ''} sur 3` : 'à jouer' }}</span>
          </button>
        </li>
      </ul>
    </section>
  </div>
</template>

<style>
/* Voilé : gris foncé atténué, assez sombre pour se distinguer du « bientôt »
   (gris clair) même sans le cadenas. Non scopé : la classe est posée sur les
   tracés de `CarteAfriqueValeurs`. */
.tour-voile {
  opacity: 0.7;
}
</style>
