<script setup lang="ts">
/** Dès l'accueil : un titre, un auteur, un pays, une ville. Les titres d'abord, puis les lieux. */
import type { CarteLibrafrica, ResultatsLibrafrica } from '~/composables/useLibrafrica'

const props = defineProps<{ titres: CarteLibrafrica[] }>()
const emit = defineEmits<{ partager: [] }>()
const { t } = useI18n()
const { classement, nomPays, nomType, lien, lienPays, chargerTitres } = useLibrafrica()

const racine = ref<HTMLElement>()
const champ = ref<HTMLInputElement>()
const saisie = ref('')
const ouvert = ref(false)
const trouve = ref<ResultatsLibrafrica | null>(null)
const biblio = (q: string) => ({ path: '/bibliotheque/numerique', query: { ...(q ? { q } : {}), vue: 'etageres' } })

let attente: ReturnType<typeof setTimeout> | undefined
watch(saisie, (v) => {
  clearTimeout(attente)
  const q = v.trim()
  if (platLibrafrica(q).length < 2) { ouvert.value = false; trouve.value = null; return }
  attente = setTimeout(async () => {
    const r = await chargerTitres({ q }).catch(() => null)
    if (q !== saisie.value.trim() || !r) return
    // Des mots trop courts ne cherchent rien : le serveur rend alors tout.
    trouve.value = r.titres[0]?.trouvaille || !r.total ? r : { ...r, titres: [], total: 0 }
    ouvert.value = true
  }, 220)
})
onBeforeUnmount(() => clearTimeout(attente))

const lieux = computed(() => {
  const z = platLibrafrica(saisie.value)
  if (z.length < 2) return []
  const debute = (nom: string) => platLibrafrica(nom).split(/[ -]/).some((_, i, m) => m.slice(i).join(' ').startsWith(z.replace(/-/g, ' ')))
  const pays = (classement.value?.territoires ?? []).map(x => ({ nom: nomPays(x.code), n: x.titres, vers: lienPays(x.code) })).filter(x => debute(x.nom))
  const noms = new Set(pays.map(p => p.nom))
  const villes = new Map<string, number>()
  for (const c of props.titres) if (c.lieu && !noms.has(c.lieu) && debute(c.lieu)) villes.set(c.lieu, (villes.get(c.lieu) ?? 0) + 1)
  return [...pays.sort((a, b) => b.n - a.n), ...[...villes].map(([nom, n]) => ({ nom, n, vers: biblio(nom) }))].slice(0, 3)
})
const racines = computed(() => trouve.value?.racines ?? [])

function valider() {
  const z = platLibrafrica(saisie.value)
  const pays = classement.value?.territoires.find(x => platLibrafrica(nomPays(x.code)) === z)
  navigateTo(pays ? lienPays(pays.code) : biblio(saisie.value.trim()))
}
function touche(e: KeyboardEvent) {
  if (!ouvert.value) return
  if (e.key === 'Escape') { ouvert.value = false; champ.value?.focus(); return }
  const pas = ({ ArrowDown: 1, ArrowUp: -1 } as Record<string, number>)[e.key]
  if (!pas) return
  e.preventDefault()
  const choix = [...(racine.value?.querySelectorAll<HTMLElement>('[data-choix]') ?? [])]
  const i = choix.indexOf(document.activeElement as HTMLElement)
  ;(choix[i + pas] ?? (pas < 0 ? champ.value : choix[0]))?.focus()
}
const dehors = (e: Event) => { if (!racine.value?.contains(e.target as Node)) ouvert.value = false }
onMounted(() => { document.addEventListener('pointerdown', dehors); document.addEventListener('focusin', dehors) })
onBeforeUnmount(() => { document.removeEventListener('pointerdown', dehors); document.removeEventListener('focusin', dehors) })
const LIGNE = 'flex min-h-[46px] w-full items-center rounded px-3 py-2 text-start hover:bg-af-sable focus-visible:bg-af-sable'
</script>

<template>
  <div ref="racine" class="relative max-w-[560px]" @keydown="touche">
    <form role="search" class="flex items-center rounded-lg bg-af-surface p-[7px] focus-within:outline-3 focus-within:outline-offset-2 focus-within:outline-af-or" @submit.prevent="valider">
      <LibrafricaIcone nom="loupe" class="ms-3 shrink-0 text-af-chocolat" />
      <input ref="champ" v-model="saisie" type="search" enterkeyhint="search" autocomplete="off" class="min-h-[54px] min-w-0 flex-1 bg-transparent px-2.5 text-[18px] text-ellipsis text-af-encre placeholder:text-af-atone focus:outline-none md:text-[20px]" :placeholder="t('librafrica.accueil.champ')" :aria-label="t('librafrica.accueil.champ_nom')" @focus="ouvert = !!trouve">
      <button class="min-h-[54px] rounded bg-af-chocolat-fonce px-[18px] text-[18px] font-semibold text-af-surface hover:bg-af-chocolat md:px-[26px]">{{ t('librafrica.accueil.chercher') }}</button>
    </form>
    <p class="sr-only" role="status">{{ ouvert ? t('librafrica.titres', { n: trouve?.total ?? 0 }, trouve?.total ?? 0) : '' }}</p>
    <div v-if="ouvert && trouve" class="absolute inset-x-0 top-[calc(100%+8px)] z-30 max-h-[440px] overflow-y-auto rounded-lg border border-af-bordure bg-af-surface p-2 text-af-encre">
      <template v-if="trouve.total">
        <p class="mx-3 mt-2 mb-1 text-[15px] font-semibold text-af-atone">{{ t('librafrica.accueil.titres') }}</p>
        <NuxtLink v-for="c in trouve.titres.slice(0, 4)" :key="c.ref" :to="lien(c)" data-choix class="grid grid-cols-[42px_1fr] items-center gap-3.5 rounded px-3 py-2 hover:bg-af-sable focus-visible:bg-af-sable">
          <LibrafricaCouverture :titre="c" />
          <span><b class="block leading-snug"><LibrafricaSurligne :texte="c.titre_court ?? c.titre" :racines="racines" /></b><small class="block text-[15px] text-af-atone">{{ [c.auteurs, c.annee].filter(Boolean).join(', ') }} · {{ nomType(c) }}</small></span>
        </NuxtLink>
      </template>
      <template v-if="lieux.length">
        <p class="mx-3 mt-2 mb-1 text-[15px] font-semibold text-af-atone">{{ t('librafrica.accueil.lieux') }}</p>
        <NuxtLink v-for="l in lieux" :key="l.nom" :to="l.vers" data-choix :class="LIGNE" class="justify-between gap-3">{{ l.nom }}<small class="text-[15px] text-af-atone">{{ l.n ? t('librafrica.titres', { n: l.n }, l.n) : t('librafrica.frise.rien') }}</small></NuxtLink>
      </template>
      <NuxtLink v-if="trouve.total > 4" :to="biblio(saisie.trim())" data-choix :class="LIGNE" class="font-semibold text-af-chocolat">{{ t('librafrica.accueil.voir_tous', { n: trouve.total }) }}</NuxtLink>
      <button v-if="!trouve.total" type="button" data-choix :class="LIGNE" class="font-semibold text-af-chocolat" @click="emit('partager')">{{ t('librafrica.accueil.introuvable') }}</button>
    </div>
  </div>
</template>
