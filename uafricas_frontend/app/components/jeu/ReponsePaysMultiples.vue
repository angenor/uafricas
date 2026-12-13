<template>
  <div class="flex flex-col gap-4">
    <div class="rounded-lg border border-af-bordure bg-af-fond/40 p-2 [&_svg.africa-map]:max-h-[max(320px,calc(100svh-23rem))]!">
      <CommonCarteAfriqueValeurs
        :comptes="{}"
        :selected-iso="null"
        :couleur="couleur"
        :libelle-bulle="bulle"
        :cliquable-a-zero="!verrouillee"
        @select="basculer"
      />
    </div>

    <!-- Avant la correction : ce qui est coché, retirable, et la liste pour qui
         ne vise pas les micro-États au doigt (clavier, lecteur d'écran). -->
    <template v-if="!solution">
      <p class="text-[14px]/[1.4] text-af-corps">
        <strong class="text-af-encre tabular-nums">{{ coches.length }}</strong>
        pays coché{{ coches.length > 1 ? 's' : '' }}
        <template v-if="nbAttendus"> · au moins {{ nbAttendus }} à trouver</template>
      </p>
      <ul v-if="coches.length" class="flex flex-wrap gap-2">
        <li v-for="iso in cochesTries" :key="iso">
          <button
            type="button"
            class="flex items-center gap-1.5 rounded border border-af-chocolat bg-af-chocolat/[0.07] px-2.5 py-1 text-[14px] text-af-encre hover:bg-af-chocolat/15"
            :disabled="verrouillee"
            :aria-label="`Décocher ${nomPays(iso)}`"
            @click="basculer(iso)"
          >
            {{ nomPays(iso) }}
            <font-awesome-icon icon="fa-solid fa-xmark" class="size-3 text-af-atone" />
          </button>
        </li>
      </ul>
      <label class="flex flex-col gap-1.5 text-[14px]/[1.4] font-bold text-af-encre">
        Ou ajoutez depuis la liste
        <select
          :value="''"
          :disabled="verrouillee"
          class="w-full rounded-lg border border-af-bordure bg-af-surface px-3 py-2.5 text-[15px] font-normal text-af-encre focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
          @change="ajouterDepuisListe"
        >
          <option value="" disabled>Choisir un pays</option>
          <option v-for="p in paysTries" :key="p.iso" :value="p.iso" :disabled="coches.includes(p.iso)">{{ p.nom }}</option>
        </select>
      </label>
      <div v-if="!sansBouton" class="flex justify-end">
        <AfricansBouton icone="fa-solid fa-check" :desactive="verrouillee || !coches.length" @click="valider">Valider</AfricansBouton>
      </div>
    </template>

    <!-- Correction : les pays attendus, trouvés ou oubliés, les intrus, et
         ceux qu'on pouvait cocher sans faute. -->
    <div v-else class="flex flex-col gap-2 text-[15px]/[1.5] text-af-encre">
      <p>
        <span class="font-semibold">À trouver :</span>{{ ' ' }}
        <template v-for="(p, i) in solution.bons_pays ?? []" :key="p.iso">
          <span :class="joues.has(p.iso) ? 'text-af-vert' : 'text-af-live'">
            <font-awesome-icon :icon="joues.has(p.iso) ? 'fa-solid fa-check' : 'fa-solid fa-xmark'" class="mr-0.5 size-3" />{{ p.nom }}</span>{{ i < (solution.bons_pays?.length ?? 0) - 1 ? ', ' : '' }}
        </template>
      </p>
      <p v-if="intrus.length">
        <span class="font-semibold">Cochés à tort :</span>{{ ' ' }}
        <span class="text-af-live">{{ intrus.map(nomPays).join(', ') }}</span>
      </p>
      <p v-if="solution.pays_toleres?.length" class="text-[14px] text-af-corps">
        Acceptés sans être exigés : {{ solution.pays_toleres.map(p => p.nom).join(', ') }}
      </p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'
import type { ReponseJoueur, SolutionAPI } from '~/composables/useJeu'

/**
 * Épreuve « plusieurs pays » (migration 60) : cocher sur la carte tous les
 * pays d'une liste (« Où parle-t-on le swahili ? »). Toucher un pays le coche
 * ou le décoche ; rien ne part avant la validation.
 */
const props = defineProps<{
  verrouillee?: boolean
  sansBouton?: boolean
  /** Nombre de pays requis, servi avec l'épreuve. */
  nbAttendus?: number
  solution?: SolutionAPI | null
  jouee?: ReponseJoueur | null
}>()

const emit = defineEmits<{ repondre: [reponse: ReponseJoueur] }>()

const coches = ref<string[]>([])

const nomPays = (iso: string) => NOMS_PAYS_FR[iso] ?? iso.toUpperCase()
const paysTries = computed(() =>
  PAYS_AFRICAINS_ISO2.map(iso => ({ iso, nom: nomPays(iso) })).sort((a, b) => a.nom.localeCompare(b.nom, 'fr')),
)
const cochesTries = computed(() => [...coches.value].sort((a, b) => nomPays(a).localeCompare(nomPays(b), 'fr')))

const basculer = (iso: string) => {
  if (props.verrouillee || props.solution) return
  coches.value = coches.value.includes(iso) ? coches.value.filter(c => c !== iso) : [...coches.value, iso]
}
const ajouterDepuisListe = (e: Event) => {
  const select = e.target as HTMLSelectElement
  if (select.value && !coches.value.includes(select.value)) basculer(select.value)
  select.value = ''
}

const valider = () => {
  if (coches.value.length && !props.verrouillee) emit('repondre', { pays_multiples: [...coches.value] })
}
defineExpose({ valider, pret: computed(() => coches.value.length > 0) })

// ── Correction ─────────────────────────────────────────────────────────────
const requis = computed(() => new Set((props.solution?.bons_pays ?? []).map(p => p.iso)))
const toleres = computed(() => new Set((props.solution?.pays_toleres ?? []).map(p => p.iso)))
const joues = computed(() => new Set(props.jouee?.pays_multiples ?? []))
const intrus = computed(() => [...joues.value].filter(iso => !requis.value.has(iso) && !toleres.value.has(iso)))

// Mêmes teintes que l'épreuve « carte » : vert attendu, rouge faux ; un pays
// attendu mais oublié garde le vert, plus pâle ; un pays toléré, un vert gris.
const couleur = (_valeur: number, iso: string) => {
  if (props.solution) {
    if (requis.value.has(iso)) return joues.value.has(iso) ? '#228B22' : '#9ccc9c'
    if (joues.value.has(iso)) return toleres.value.has(iso) ? '#7fa37f' : '#dc2626'
    if (toleres.value.has(iso)) return '#d4e4d4'
    return '#e5e7eb'
  }
  return coches.value.includes(iso) ? '#8B4513' : '#e5e7eb'
}

const bulle = (_valeur: number, iso: string) => {
  if (props.solution) {
    if (requis.value.has(iso)) return joues.value.has(iso) ? 'Trouvé' : 'Oublié'
    if (toleres.value.has(iso)) return 'Accepté sans être exigé'
    return joues.value.has(iso) ? 'Coché à tort' : ''
  }
  if (props.verrouillee) return 'Épreuve close'
  return coches.value.includes(iso) ? 'Toucher pour décocher' : 'Toucher pour cocher'
}
</script>
