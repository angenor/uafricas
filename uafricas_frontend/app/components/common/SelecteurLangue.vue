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

    <div
      v-show="ouvert"
      class="absolute end-0 z-50 mt-2 w-72 overflow-hidden rounded-lg border border-af-bordure bg-af-surface shadow-md"
    >
      <p class="border-b border-af-bordure px-4 pb-2.5 pt-3 font-af-titre text-[16px] text-af-encre">{{ t('commun.langue.langues') }}</p>
      <ul
        :id="idListe"
        ref="liste"
        role="listbox"
        tabindex="-1"
        :aria-label="t('commun.langue.liste')"
        :aria-activedescendant="ouvert ? idOption(indexActif) : undefined"
        class="max-h-[min(60vh,420px)] overflow-y-auto p-1.5 [scrollbar-width:thin] focus:outline-none"
        @keydown="surToucheListe"
      >
        <template v-for="(langue, i) in langues" :key="langue.code">
          <!-- Un intertitre avant la première langue d'Afrique. -->
          <li v-if="i === premiereAfricaine" role="presentation" class="px-2.5 pb-1 pt-2.5 text-[11px] font-bold uppercase tracking-[.08em] text-af-atone">
            {{ t('commun.langue.africaines') }}
          </li>
          <li
            :id="idOption(i)"
            role="option"
            :aria-selected="langue.code === languePreferee"
            class="flex cursor-pointer items-center gap-3 rounded px-2.5 py-2 transition-colors duration-150 ease-out"
            :class="langue.code === languePreferee ? 'bg-af-sable' : i === indexActif ? 'bg-af-fond' : ''"
            @click="choisir(langue.code)"
            @mousemove="indexActif = i"
          >
            <span
              class="grid h-7 w-9 shrink-0 place-items-center rounded text-[11px] font-bold uppercase tracking-wide"
              :class="langue.code === languePreferee ? 'bg-af-chocolat text-af-surface' : 'bg-af-fond text-af-corps'"
              aria-hidden="true"
            >{{ langue.code.split('-')[0] }}</span>
            <span class="grid min-w-0 flex-1 text-start">
              <span :lang="langue.code" :dir="langue.direction" class="max-w-full justify-self-start truncate text-[15px]/[1.3] font-semibold" :class="langue.code === languePreferee ? 'text-af-chocolat' : 'text-af-encre'">{{ langue.libelle_natif }}</span>
              <small v-if="nomTraduit(langue)" class="truncate text-[12px]/[1.3] text-af-atone">{{ nomTraduit(langue) }}</small>
            </span>
            <AfricansIconeMenu v-if="langue.code === languePreferee" nom="check" class="size-[18px] shrink-0 text-af-chocolat" />
          </li>
        </template>
      </ul>
    </div>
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

/** Langues internationales en tête ; la première autre ouvre « Langues d'Afrique ». */
const INTERNATIONALES = new Set(['en', 'fr', 'es', 'pt', 'ar'])
const premiereAfricaine = computed(() => {
  const i = langues.value.findIndex(l => !INTERNATIONALES.has(l.code.split('-')[0]!))
  return i > 0 ? i : -1
})
/** Nom de la langue dans la langue de la page, quand il diffère du nom natif.
 *  Vide jusqu'à la première ouverture : Node et le navigateur ne connaissent pas
 *  les mêmes langues (« peul » n'existe pas dans Chrome), et un nom écrit par le
 *  serveur seul faisait échouer l'hydratation de toutes les pages. */
const { localeIntl } = useFormatLocale()
const dejaOuvert = ref(false)
const nomTraduit = (l: { code: string, libelle_natif: string }) => {
  if (!dejaOuvert.value) return ''
  try {
    const nom = new Intl.DisplayNames([localeIntl.value], { type: 'language' }).of(l.code)
    return nom && nom.toLowerCase() !== l.libelle_natif.toLowerCase() && nom.toLowerCase() !== l.code.toLowerCase() ? nom : ''
  }
  catch { return '' }
}

async function ouvrir() {
  indexActif.value = Math.max(0, langues.value.findIndex(l => l.code === languePreferee.value))
  dejaOuvert.value = true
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
