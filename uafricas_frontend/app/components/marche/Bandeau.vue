<script setup lang="ts">
/**
 * Bandeau d'AfroZmarket, commun à tous ses écrans.
 *
 * Remplace l'illustration `marche-afrique.png` : image de banque d'images filigranée
 * « pngtree », qui montrait des étals européens et occupait 315 px avant le
 * premier contenu. Ici : un titre, UNE phrase (la même sur chaque volet) et
 * la recherche « pays ou produit », qui mène au bon endroit :
 *   - un pays     → sa page (`/marche-africain/zlecaf/{iso}`) ;
 *   - une filière → la carte colorée (`/marche-africain?filiere=`) ;
 *   - sinon       → les annonces (`/marche-africain/annonces?recherche=`).
 *
 * Pays et filières ne sont chargés qu'au premier focus du champ : la plupart
 * des visites ne s'en servent pas.
 */
import { useZlecaf, type FiliereAPI, type PaysCarteAPI } from '~/composables/useZlecaf'

const props = withDefaults(defineProps<{
  titre?: string
  sousTitre?: string
  /** Le lien « C'est quoi AfroZmarket ? ». */
  avecAide?: boolean
  avecRecherche?: boolean
}>(), { avecAide: true, avecRecherche: true })

defineEmits<{ aide: [] }>()

const { t } = useI18n()
const { carte, listerFilieres } = useZlecaf()

const saisie = ref('')
const ouvert = ref(false)
const actif = ref(0)
const pays = ref<PaysCarteAPI[]>([])
const filieres = ref<FiliereAPI[]>([])
let charge = false

const charger = async () => {
  if (charge) return
  charge = true
  const [p, f] = await Promise.all([carte(), listerFilieres()])
  pays.value = p ?? []
  filieres.value = f ?? []
}

/** Comparaison sans accents ni casse : « cote d'ivoire » trouve « Côte d'Ivoire ». */
const plier = (s: string) => s.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase().trim()

interface Suggestion { cle: string, libelle: string, detail: string, icone: string, vers: string | { path: string, query: Record<string, string> } }

const suggestions = computed<Suggestion[]>(() => {
  const q = plier(saisie.value)
  if (!q) return []
  const parPays = pays.value
    .filter(p => plier(p.nom).includes(q))
    .slice(0, 4)
    .map(p => ({
      cle: `p-${p.code_iso2}`,
      libelle: p.nom,
      detail: t('marche.bandeau.suggestion_pays'),
      icone: 'fa-solid fa-flag',
      vers: `/marche-africain/zlecaf/${p.code_iso2.toLowerCase()}`,
    }))
  const parFiliere = filieres.value
    .filter(f => plier(f.nom).includes(q))
    .slice(0, 4)
    .map(f => ({
      cle: `f-${f.slug}`,
      libelle: f.nom,
      detail: t('marche.bandeau.suggestion_filiere', { n: f.nb_pays }, f.nb_pays),
      icone: 'fa-solid fa-map-location-dot',
      vers: { path: '/marche-africain', query: { filiere: f.slug } },
    }))
  return [
    ...parPays,
    ...parFiliere,
    {
      cle: 'annonces',
      libelle: t('marche.bandeau.suggestion_annonces', { q: saisie.value.trim() }),
      detail: '',
      icone: 'fa-solid fa-store',
      vers: { path: '/marche-africain/annonces', query: { recherche: saisie.value.trim() } },
    },
  ]
})

watch(saisie, () => { actif.value = 0 })

const choisir = (s?: Suggestion) => {
  if (!s) return
  ouvert.value = false
  saisie.value = ''
  navigateTo(s.vers)
}

const clavier = (e: KeyboardEvent) => {
  const n = suggestions.value.length
  if (e.key === 'ArrowDown' && n) { e.preventDefault(); ouvert.value = true; actif.value = (actif.value + 1) % n }
  else if (e.key === 'ArrowUp' && n) { e.preventDefault(); actif.value = (actif.value - 1 + n) % n }
  else if (e.key === 'Enter') { e.preventDefault(); choisir(suggestions.value[actif.value]) }
  else if (e.key === 'Escape') { ouvert.value = false }
}

// Le clic sur une suggestion arrive après le `blur` : on referme un peu plus tard.
const fermerPlusTard = () => setTimeout(() => { ouvert.value = false }, 150)

const idListe = useId()
</script>

<template>
  <section class="border-b border-af-bordure bg-af-surface">
    <div class="mx-auto grid max-w-af-conteneur gap-5 px-6 py-6 md:py-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,28rem)] lg:items-center">
      <div class="min-w-0">
        <h1 class="text-[28px]/[1.15] text-af-encre md:text-[36px]/[1.15]">{{ props.titre ?? 'AfroZmarket' }}</h1>
        <p class="mt-2 max-w-prose text-[16px]/[1.5] text-af-corps">
          {{ props.sousTitre ?? t('marche.bandeau.sous_titre') }}
        </p>
        <button
          v-if="avecAide"
          type="button"
          class="mt-2 inline-flex items-center gap-2 text-[14px]/[1.4] font-semibold text-af-chocolat hover:underline"
          @click="$emit('aide')"
        >
          <font-awesome-icon icon="fa-solid fa-circle-question" class="size-4" />
          {{ t('marche.index.aide') }}
        </button>
      </div>

      <div v-if="avecRecherche" class="relative min-w-0">
        <label :for="`${idListe}-champ`" class="mb-1.5 block text-[14px]/[1.4] font-semibold text-af-encre">
          {{ t('marche.bandeau.recherche_libelle') }}
        </label>
        <div class="relative">
          <font-awesome-icon
            icon="fa-solid fa-magnifying-glass"
            class="pointer-events-none absolute top-1/2 left-4 -translate-y-1/2 text-af-atone-2"
          />
          <input
            :id="`${idListe}-champ`"
            v-model="saisie"
            type="search"
            role="combobox"
            autocomplete="off"
            :aria-expanded="ouvert && suggestions.length > 0"
            :aria-controls="idListe"
            :aria-activedescendant="ouvert && suggestions[actif] ? `${idListe}-${suggestions[actif]!.cle}` : undefined"
            :placeholder="t('marche.bandeau.recherche_placeholder')"
            class="h-12 w-full rounded border border-af-bordure bg-af-fond ps-11 pe-4 text-[16px]/[1.4] text-af-encre placeholder:text-af-atone-2 focus:outline-2 focus:outline-af-chocolat"
            @focus="charger(); ouvert = true"
            @input="ouvert = true"
            @keydown="clavier"
            @blur="fermerPlusTard"
          />
        </div>
        <ul
          v-show="ouvert && suggestions.length > 0"
          :id="idListe"
          role="listbox"
          class="absolute inset-x-0 top-full z-30 mt-1 overflow-hidden rounded-lg border border-af-bordure bg-af-surface py-1 shadow-md"
        >
          <li
            v-for="(s, i) in suggestions"
            :id="`${idListe}-${s.cle}`"
            :key="s.cle"
            role="option"
            :aria-selected="i === actif"
            class="flex cursor-pointer items-center gap-3 px-4 py-2.5 text-[14px]/[1.4]"
            :class="i === actif ? 'bg-af-fond text-af-encre' : 'text-af-corps'"
            @mousedown.prevent="choisir(s)"
            @mouseenter="actif = i"
          >
            <font-awesome-icon :icon="s.icone" class="size-3.5 shrink-0 text-af-chocolat" />
            <span class="min-w-0 flex-1 truncate font-semibold text-af-encre">{{ s.libelle }}</span>
            <span v-if="s.detail" class="shrink-0 text-[12px]/[1.4] text-af-atone">{{ s.detail }}</span>
          </li>
        </ul>
      </div>
    </div>
  </section>
</template>
