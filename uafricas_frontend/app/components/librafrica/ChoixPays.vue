<script setup lang="ts">
/**
 * Choisir un pays : une recherche, les silhouettes, le nombre de titres, les
 * pays qui en ont d'abord. Tout se fait au clavier ; sur téléphone, la fenêtre
 * monte du bas de l'écran.
 */
/** `obligatoire` : pas de « Tous les pays », c'est un dépôt. */
defineProps<{ obligatoire?: boolean }>()
const choix = defineModel<string>({ default: '' })
const { t } = useI18n()
const { classement, nomPays, nomRegion } = useLibrafrica()

const racine = ref<HTMLElement>()
const bouton = ref<HTMLButtonElement>()
const champ = ref<HTMLInputElement>()
const ouvert = ref(false)
const cherche = ref('')

const pays = computed(() => (classement.value?.territoires ?? []).map(x => ({ code: x.code, nom: nomPays(x.code), region: x.region, titres: x.titres })))
const groupes = computed(() => {
  const z = platLibrafrica(cherche.value)
  const vus = pays.value
    .filter(p => !z || platLibrafrica(p.nom).startsWith(z) || platLibrafrica(p.nom).split(/[ -]/).some(m => m.startsWith(z)))
    .sort((a, b) => a.nom.localeCompare(b.nom))
  const avec = vus.filter(p => p.titres).sort((a, b) => b.titres - a.titres)
  const regions = [...new Set(pays.value.map(p => p.region))]
  return [
    { nom: t('librafrica.pays.avec_titres'), liste: avec },
    ...regions.map(r => ({ nom: nomRegion(r), liste: vus.filter(p => !p.titres && p.region === r) })),
  ].filter(g => g.liste.length)
})

async function ouvrir() {
  cherche.value = ''
  ouvert.value = !ouvert.value
  if (!ouvert.value) return
  await nextTick()
  // Sur téléphone, le clavier cacherait la moitié de la fenêtre.
  if (window.matchMedia('(min-width: 768px)').matches) champ.value?.focus({ preventScroll: true })
}
function fermer(rendre = true) {
  if (!ouvert.value) return
  ouvert.value = false
  if (rendre) bouton.value?.focus({ preventScroll: true })
}
function choisir(code: string) { choix.value = code; fermer() }

function touche(e: KeyboardEvent) {
  if (e.key === 'Escape') { e.preventDefault(); return fermer() }
  const cases = [...(racine.value?.querySelectorAll<HTMLElement>('[data-pays]') ?? [])]
  const i = cases.indexOf(document.activeElement as HTMLElement)
  if (e.target === champ.value) {
    if (e.key === 'Enter') { e.preventDefault(); cases[0]?.click() }
    if (e.key === 'ArrowDown') { e.preventDefault(); cases[0]?.focus() }
    return
  }
  const pas = ({ ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 } as Record<string, number>)[e.key]
  if (i < 0 || !pas) return
  e.preventDefault()
  ;(cases[i + pas] ?? (pas < 0 ? champ.value : cases[0]))?.focus()
}
const dehors = (e: PointerEvent) => { if (ouvert.value && !racine.value?.contains(e.target as Node)) fermer(false) }
onMounted(() => document.addEventListener('pointerdown', dehors))
onBeforeUnmount(() => document.removeEventListener('pointerdown', dehors))
</script>

<template>
  <div ref="racine" class="relative" @keydown="touche">
    <button ref="bouton" type="button" class="flex min-h-[58px] w-full items-center gap-3 rounded-lg bg-af-fond px-3.5 text-start font-semibold text-af-chocolat-fonce hover:bg-af-sable" aria-haspopup="dialog" :aria-expanded="ouvert" @click="ouvrir">
      <LibrafricaSilhouette v-if="choix" :code="choix" class="size-8 text-af-chocolat" />
      <LibrafricaIcone v-else nom="globe" class="text-af-chocolat" />
      <span class="min-w-0 flex-1 truncate">{{ choix ? nomPays(choix) : t(obligatoire ? 'librafrica.pays.choisir' : 'librafrica.pays.tous') }}</span>
      <LibrafricaIcone nom="chevron" class="size-5" />
    </button>
    <div v-if="ouvert" class="fixed inset-0 z-50 bg-black/40 md:hidden" @click="fermer()" />
    <div
      v-if="ouvert" role="dialog" :aria-label="t('librafrica.pays.choisir')"
      class="fixed inset-x-0 bottom-0 z-60 overflow-hidden rounded-t-lg border border-af-bordure bg-af-surface md:absolute md:inset-x-auto md:end-0 md:top-[calc(100%+8px)] md:bottom-auto md:z-40 md:w-[640px] md:rounded-lg"
    >
      <div class="flex items-center gap-3 border-b border-af-bordure px-5 py-3">
        <LibrafricaIcone nom="loupe" class="text-af-chocolat" />
        <input ref="champ" v-model="cherche" autocomplete="off" class="min-h-[46px] min-w-0 flex-1 bg-transparent text-[18px] placeholder:text-af-atone focus:outline-none" :placeholder="t('librafrica.pays.ecrire')" :aria-label="t('librafrica.pays.filtrer')">
        <button v-if="!obligatoire" type="button" class="min-h-11 font-semibold text-af-chocolat underline underline-offset-4" @click="choisir('')">{{ t('librafrica.pays.tous') }}</button>
      </div>
      <div class="max-h-[62vh] overflow-y-auto overscroll-contain px-[18px] pb-5 md:max-h-[430px]">
        <template v-for="g in groupes" :key="g.nom">
          <h3 class="mt-4 mb-2 font-(family-name:--font-af-titre) text-[18px] text-af-chocolat">{{ g.nom }}</h3>
          <div class="grid grid-cols-3 gap-2 md:grid-cols-4">
            <button
              v-for="p in g.liste" :key="p.code" type="button" data-pays :aria-pressed="p.code === choix"
              class="group relative grid min-h-[92px] content-start justify-items-center gap-1.5 rounded-lg px-1.5 pt-3 pb-2.5 text-center text-[15px] leading-tight font-semibold hover:bg-af-sable-fonce aria-pressed:bg-af-chocolat aria-pressed:text-af-surface"
              :class="p.titres ? 'bg-af-sable text-af-chocolat-fonce' : 'bg-af-fond text-af-corps'" @click="choisir(p.code)"
            >
              <LibrafricaSilhouette :code="p.code" class="size-[42px] group-aria-pressed:text-af-surface" :class="p.titres ? 'text-af-chocolat' : 'text-af-atone-2'" />
              <span>{{ p.nom }}</span>
              <b v-if="p.titres" class="absolute end-1.5 top-1.5 min-w-6 rounded-full bg-af-or px-1.5 text-[14px] text-af-encre">{{ p.titres }}</b>
            </button>
          </div>
        </template>
        <p v-if="!groupes.length" class="py-6 text-af-atone">{{ t('librafrica.pays.aucun') }}</p>
      </div>
    </div>
  </div>
</template>
