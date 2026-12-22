<template>
  <!-- Le champ du message : « @ » propose ses amis et les applications, « # »
       des mots-clés. Une seule liste, tenue au clavier (↑ ↓ Entrée Tab Échap). -->
  <div class="relative">
    <textarea
      :id="id"
      ref="champ"
      :value="modelValue"
      :rows="rows"
      :maxlength="maxlength"
      :placeholder="placeholder"
      :aria-label="label"
      role="combobox"
      aria-autocomplete="list"
      :aria-expanded="ouvert"
      :aria-controls="idListe"
      :aria-activedescendant="ouvert && options.length ? `${idListe}-${actif}` : undefined"
      class="w-full resize-none border-0 bg-transparent text-[16px]/[1.5] text-af-encre placeholder:text-af-atone focus:outline-none"
      @input="saisie"
      @keydown="touche"
      @click="relire"
      @blur="fermer"
    />

    <div
      v-if="ouvert && options.length"
      :id="idListe"
      role="listbox"
      :aria-label="aide"
      class="absolute start-0 top-full z-20 mt-1 max-h-80 w-full max-w-[320px] overflow-y-auto rounded border border-af-bordure bg-af-surface p-1.5 shadow-md"
    >
      <p class="px-2 pt-1 pb-1.5 text-[12px]/[1.4] text-af-atone">{{ aide }}</p>
      <template v-for="bloc in blocs" :key="bloc.titre">
        <p v-if="bloc.titre" class="px-2 pt-2 pb-0.5 text-[11px]/[1.4] font-bold tracking-wide text-af-atone uppercase">
          {{ bloc.titre }}
        </p>
        <div
          v-for="o in bloc.options"
          :id="`${idListe}-${o.n}`"
          :key="o.n"
          role="option"
          :aria-selected="o.n === actif"
          class="flex cursor-pointer items-center gap-2.5 rounded-sm px-2 py-1.5"
          :class="o.n === actif ? 'bg-af-fond' : ''"
          @mousedown.prevent="choisir(o)"
          @mousemove="actif = o.n"
        >
          <AfricansAvatar v-if="o.genre === 'ami'" :nom="o.nom" :src="o.photo" :taille="28" />
          <span v-else class="grid size-7 shrink-0 place-items-center rounded-full border border-af-bordure text-[13px] text-af-chocolat">
            <font-awesome-icon v-if="o.genre === 'application'" :icon="o.icone || 'fa-solid fa-shapes'" />
            <template v-else>#</template>
          </span>
          <span class="min-w-0">
            <span class="block truncate text-[14px]/[1.3] font-semibold text-af-encre">
              {{ o.neuf ? t('accueil.mentions.creer', { mot: o.nom }) : o.genre === 'mot' ? `#${o.nom}` : o.nom }}
            </span>
            <span v-if="o.aide" class="block truncate text-[12px]/[1.3] text-af-atone">{{ o.aide }}</span>
          </span>
        </div>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import { MOTS_CLES_DEPART, jetonDe, sansAccents } from '~/utils/motsClesFil'
import type { Ami } from '~/composables/usePublications'

/** Applications qu'on peut identifier : celles que le fil présente (`fil.rs`). */
const APPLICATIONS = [
  'afrolang', 'rootstree', 'afrozmarket', 'humantech', 'ideaforces', 'sabbafrica', 'codimoi', 'afripulse',
  'diapertise', 'factcheck', 'goodways', 'africalive', 'librafrica', 'muniversa', 'africans_international',
  'vidafrica', 'tele', 'radio', 'afroculture', 'africonnect', 'dix_projets',
]

export interface MentionChoisie { jeton: string, membre?: string, application?: string }

interface Option {
  n: number
  genre: 'ami' | 'application' | 'mot'
  nom: string
  aide?: string
  photo?: string | null
  icone?: string
  id?: string
  neuf?: boolean
}

const props = withDefaults(defineProps<{
  modelValue: string
  mentions: MentionChoisie[]
  label: string
  placeholder?: string
  rows?: number
  maxlength?: number
  id?: string
}>(), { rows: 4, maxlength: 600 })

const emit = defineEmits<{
  'update:modelValue': [texte: string]
  'update:mentions': [mentions: MentionChoisie[]]
}>()

const { t, te } = useI18n()
const { amis, motsCles } = usePublications()
const idListe = useId()
const champ = ref<HTMLTextAreaElement | null>(null)

const ouvert = ref(false)
const actif = ref(0)
const signe = ref<'@' | '#'>('@')
const recherche = ref('')
let debut = 0

const amisTrouves = ref<Ami[]>([])
const motsServeur = ref<{ tag: string, libelle: string }[]>([])

const applications = computed(() =>
  MODULES_AFRICANS.flatMap((m) => m.items)
    .filter((a) => APPLICATIONS.includes(a.id))
    .map((a) => ({ id: a.id, nom: te(`${a.cle}.label`) ? t(`${a.cle}.label`) : a.label, icone: a.icon })))

/** Le mot en cours de frappe juste avant le curseur, s'il commence par @ ou #. */
function jetonEnCours(c: HTMLTextAreaElement) {
  const avant = c.value.slice(0, c.selectionStart)
  const m = avant.match(/(^|\s)([@#])([\p{L}\p{N}_]*)$/u)
  return m ? { signe: m[2] as '@' | '#', q: m[3]!, debut: avant.length - m[3]!.length - 1 } : null
}

let minuteur: ReturnType<typeof setTimeout> | undefined
let tour = 0
function relire() {
  const c = champ.value
  if (!c) return
  const j = jetonEnCours(c)
  if (!j) return fermer()
  if (!ouvert.value || signe.value !== j.signe) actif.value = 0
  signe.value = j.signe
  recherche.value = j.q
  debut = j.debut
  ouvert.value = true
  // Le serveur ne sert que des amis non bloqués et les mots déjà employés.
  clearTimeout(minuteur)
  const n = ++tour
  minuteur = setTimeout(async () => {
    try {
      const q = j.q.replace(/_/g, ' ')
      if (j.signe === '@') { const r = await amis(q); if (n === tour) amisTrouves.value = r }
      else { const r = await motsCles(sansAccents(j.q)); if (n === tour) motsServeur.value = r }
    }
    catch { /* les suggestions locales suffisent */ }
  }, 150)
}

function saisie(e: Event) {
  emit('update:modelValue', (e.target as HTMLTextAreaElement).value)
  relire()
}

const commence = (nom: string, q: string) => {
  const s = sansAccents(nom)
  return !q || s.startsWith(q) || s.split(/[\s_’'-]+/).some((m) => m.startsWith(q))
}

const blocs = computed(() => {
  const q = sansAccents(recherche.value.replace(/_/g, ' '))
  let n = 0
  const numeroter = (o: Omit<Option, 'n'>[]) => o.map((x) => ({ ...x, n: n++ }))
  if (signe.value === '@') {
    const lesAmis = numeroter(amisTrouves.value.slice(0, 8).map((a) => {
      const nom = [a.prenom, a.nom].filter(Boolean).join(' ')
      return { genre: 'ami' as const, nom, photo: a.photo_url, id: a.id }
    }))
    const applis = numeroter(applications.value.filter((a) => commence(a.nom, q)).slice(0, 5)
      .map((a) => ({ genre: 'application' as const, nom: a.nom, id: a.id, icone: a.icone })))
    return [
      { titre: t('accueil.mentions.amis'), options: lesAmis },
      { titre: t('accueil.mentions.applications'), options: applis },
    ].filter((b) => b.options.length)
  }
  const vus = new Set<string>()
  const mots: Omit<Option, 'n'>[] = []
  for (const m of MOTS_CLES_DEPART) {
    if (commence(m.mot, q) && !vus.has(sansAccents(m.mot))) {
      vus.add(sansAccents(m.mot))
      mots.push({ genre: 'mot', nom: m.mot, aide: t(`accueil.mentions.mots.${m.cle}`) })
    }
  }
  for (const m of motsServeur.value) {
    if (!vus.has(m.tag)) { vus.add(m.tag); mots.push({ genre: 'mot', nom: m.libelle }) }
  }
  const liste = mots.slice(0, 8)
  if (recherche.value && !vus.has(sansAccents(recherche.value))) {
    liste.push({ genre: 'mot', nom: recherche.value, aide: t('accueil.mentions.nouveau'), neuf: true })
  }
  return [{ titre: t('accueil.mentions.mots'), options: numeroter(liste) }]
})

const options = computed(() => blocs.value.flatMap((b) => b.options))
const aide = computed(() => t(signe.value === '@' ? 'accueil.mentions.aide_at' : 'accueil.mentions.aide_diese'))

function choisir(o: Option) {
  const c = champ.value
  if (!c) return
  const jeton = o.genre === 'mot' ? o.nom : jetonDe(o.nom)
  const insere = `${o.genre === 'mot' ? '#' : '@'}${jeton} `
  const fin = c.selectionStart
  const texte = c.value.slice(0, debut) + insere + c.value.slice(fin)
  emit('update:modelValue', texte.slice(0, props.maxlength))
  if (o.genre === 'ami' && o.id && !props.mentions.some((m) => m.membre === o.id)) {
    emit('update:mentions', [...props.mentions, { jeton, membre: o.id }])
  }
  if (o.genre === 'application' && o.id && !props.mentions.some((m) => m.application === o.id)) {
    emit('update:mentions', [...props.mentions, { jeton, application: o.id }])
  }
  fermer()
  const position = debut + insere.length
  nextTick(() => { c.focus(); c.setSelectionRange(position, position) })
}

function touche(e: KeyboardEvent) {
  if (!ouvert.value || !options.value.length) return
  const n = options.value.length
  if (e.key === 'ArrowDown') { e.preventDefault(); actif.value = (actif.value + 1) % n }
  else if (e.key === 'ArrowUp') { e.preventDefault(); actif.value = (actif.value - 1 + n) % n }
  else if (e.key === 'Enter' || e.key === 'Tab') {
    const o = options.value[actif.value]
    if (o) { e.preventDefault(); choisir(o) }
  }
  else if (e.key === 'Escape') {
    // La liste se ferme ; la fenêtre, elle, reste ouverte.
    e.preventDefault()
    e.stopPropagation()
    fermer()
  }
}

function fermer() {
  ouvert.value = false
  clearTimeout(minuteur)
}

watch(() => options.value.length, (n) => { if (actif.value >= n) actif.value = 0 })

defineExpose({ focus: () => champ.value?.focus() })
</script>
