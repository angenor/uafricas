<template>
  <!-- Sélecteur de langue (feature 015-i18n). Masqué tant qu'une seule langue
       est active : un menu à une entrée n'offre aucun choix.

       Couleurs exclusivement en jetons `af-*` : posé dans la barre claire comme
       sous le thème nuit `.af-cinema` (qui redéclare ces jetons), il reste
       lisible sans une classe de plus.

       Clavier (motif « bouton + listbox » de l'ARIA APG) : Entrée/Espace/↓
       ouvrent sur la langue courante, ↑/↓/Début/Fin déplacent, Entrée/Espace
       choisissent, Échap referme et rend le focus au bouton, Tab referme. -->
  <div v-if="langues.length > 1" ref="racine" class="relative shrink-0">
    <button
      ref="bouton"
      type="button"
      class="flex h-9 items-center gap-1.5 rounded-lg px-2 text-sm font-bold text-af-corps transition hover:bg-af-fond hover:text-af-chocolat focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-af-chocolat"
      aria-haspopup="listbox"
      :aria-expanded="ouvert"
      :aria-controls="idListe"
      :aria-label="t('commun.langue.langue_actuelle', { langue: libelleCourant })"
      :title="t('commun.langue.choisir')"
      @click="basculer"
      @keydown="surToucheBouton"
    >
      <font-awesome-icon icon="fa-solid fa-globe" class="text-base text-af-chocolat" aria-hidden="true" />
      <span class="uppercase">{{ codeCourt }}</span>
      <font-awesome-icon
        icon="fa-solid fa-chevron-down"
        class="text-[10px] text-af-atone transition-transform"
        :class="ouvert && 'rotate-180'"
        aria-hidden="true"
      />
    </button>

    <ul
      v-show="ouvert"
      :id="idListe"
      ref="liste"
      role="listbox"
      tabindex="-1"
      :aria-label="t('commun.langue.liste')"
      :aria-activedescendant="ouvert ? idOption(indexActif) : undefined"
      class="absolute right-0 z-50 mt-2 max-h-80 min-w-44 overflow-y-auto rounded-[10px] border border-af-bordure bg-af-surface py-1.5 shadow-lg focus:outline-none"
      @keydown="surToucheListe"
    >
      <li
        v-for="(langue, i) in langues"
        :id="idOption(i)"
        :key="langue.code"
        role="option"
        :aria-selected="langue.code === languePreferee"
        :lang="langue.code"
        :dir="langue.direction"
        class="flex cursor-pointer items-center gap-3 px-4 py-2 text-[14px]/[1.4] transition"
        :class="[
          i === indexActif ? 'bg-af-fond' : '',
          langue.code === languePreferee ? 'font-bold text-af-chocolat' : 'text-af-corps',
        ]"
        @click="choisir(langue.code)"
        @mousemove="indexActif = i"
      >
        <span class="flex-1">{{ langue.libelle_natif }}</span>
        <font-awesome-icon
          v-if="langue.code === languePreferee"
          icon="fa-solid fa-check"
          class="text-xs"
          aria-hidden="true"
        />
      </li>
    </ul>
  </div>
</template>

<script setup lang="ts">
const { t } = useI18n()
const { langues, languePreferee, changerLangue } = useLangue()

const ouvert = ref(false)
const indexActif = ref(0)
const racine = ref<HTMLElement | null>(null)
const bouton = ref<HTMLButtonElement | null>(null)
const liste = ref<HTMLUListElement | null>(null)

// `useId` : le composant est monté deux fois dans `NavBar` (mobile et bureau).
const id = useId()
const idListe = `selecteur-langue-${id}`
const idOption = (i: number) => `${idListe}-${i}`

// La PRÉFÉRENCE et non la langue effective : sur une page servie en `fr`
// d'office, le bouton doit dire ce que le membre a choisi.
const courante = computed(() => langues.value.find(l => l.code === languePreferee.value))
const libelleCourant = computed(() => courante.value?.libelle_natif ?? languePreferee.value)
const codeCourt = computed(() => languePreferee.value.split('-')[0])

async function ouvrir() {
  indexActif.value = Math.max(0, langues.value.findIndex(l => l.code === languePreferee.value))
  ouvert.value = true
  await nextTick()
  liste.value?.focus()
}

function fermer(rendreFocus = true) {
  ouvert.value = false
  if (rendreFocus) bouton.value?.focus()
}

function basculer() {
  if (ouvert.value) fermer()
  else void ouvrir()
}

async function choisir(code: string) {
  fermer()
  if (code !== languePreferee.value) await changerLangue(code)
}

function surToucheBouton(e: KeyboardEvent) {
  if (['ArrowDown', 'ArrowUp'].includes(e.key)) {
    e.preventDefault()
    void ouvrir()
  }
}

function surToucheListe(e: KeyboardEvent) {
  const dernier = langues.value.length - 1
  switch (e.key) {
    case 'ArrowDown': e.preventDefault(); indexActif.value = Math.min(dernier, indexActif.value + 1); break
    case 'ArrowUp': e.preventDefault(); indexActif.value = Math.max(0, indexActif.value - 1); break
    case 'Home': e.preventDefault(); indexActif.value = 0; break
    case 'End': e.preventDefault(); indexActif.value = dernier; break
    case 'Enter':
    case ' ': {
      e.preventDefault()
      const langue = langues.value[indexActif.value]
      if (langue) void choisir(langue.code)
      break
    }
    case 'Escape': e.preventDefault(); fermer(); break
    case 'Tab': fermer(false); break
  }
}

// L'option active reste visible quand la liste défile.
watch(indexActif, async (i) => {
  if (!ouvert.value) return
  await nextTick()
  document.getElementById(idOption(i))?.scrollIntoView({ block: 'nearest' })
})

const surClicExterieur = (e: MouseEvent) => {
  if (ouvert.value && racine.value && !racine.value.contains(e.target as Node)) fermer(false)
}
onMounted(() => document.addEventListener('click', surClicExterieur))
onBeforeUnmount(() => document.removeEventListener('click', surClicExterieur))
</script>
