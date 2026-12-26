<script setup lang="ts">
/**
 * Un formulaire du fil, à la manière de la maquette v2 (« Questions ») : une
 * question à la fois, un fil de perles pour savoir où l'on en est, « Passer »
 * quand la question est facultative, le bouton de l'application à la fin.
 * L'envoi passe par la route de l'application (celle de son formulaire
 * complet) ; l'auteur, l'état et la relecture sont décidés par le serveur.
 */
import { FORMULAIRES_FIL, verifierChampFil, useFormulaireFil, type ChampFil } from '~/utils/formulairesFil'
import { SORTES_FIL } from '~/utils/teteFil'
import { MODULES_AFRICANS } from '~/utils/navigation-modules'
import type { PaysPublic } from '~/composables/useGouvernance'
import { messageErreurLexique } from '~/composables/useLexique'
import { estPaysAfricain } from '~/constants/afripulsePaysAutorises'

const { t } = useI18n()
const { formulaire } = useFormulaireFil()
const { creerPost } = useCodiMoi()
const { creerFactcheck, creerIdeaForce, getPays } = useGouvernance()
const { raconter } = useGoodways()
const { proposer } = useLexique()
const { listerLangues } = useAfrolang()

const fenetre = ref<HTMLDialogElement | null>(null)
const champ = ref<HTMLInputElement | HTMLTextAreaElement | HTMLSelectElement | null>(null)
const idTitre = useId()

const f = computed(() => formulaire.value ? FORMULAIRES_FIL[formulaire.value] : null)
const cle = (suite: string) => `accueil.formulaires.${formulaire.value}.${suite}`
const nomApplication = computed(() => {
  const id = f.value?.application
  const app = MODULES_AFRICANS.flatMap(m => m.items).find(a => a.id === id)
  return app ? t(`${app.cle}.label`) : ''
})

const i = ref(0)
const valeurs = reactive<Record<string, string>>({})
const erreur = ref('')
const envoi = ref(false)
const envoye = ref(false)

const c = computed<ChampFil | null>(() => f.value?.champs[i.value] ?? null)
const fin = computed(() => !!f.value && i.value === f.value.champs.length - 1)
const vide = computed(() => !c.value || !(valeurs[c.value.id] ?? '').trim())

// Listes chargées à la première question qui en a besoin.
const pays = ref<PaysPublic[]>([])
const langues = ref<string[]>([])
watch(c, async (x) => {
  // Les 55 territoires d'Afrique seulement, par ordre alphabétique de la langue.
  if (x?.type === 'pays' && !pays.value.length) {
    const tous = await getPays().catch(() => [] as PaysPublic[])
    pays.value = tous.filter(p => p.code_iso2 && estPaysAfricain(p.code_iso2.toLowerCase())).sort((a, b) => a.nom.localeCompare(b.nom))
  }
  if (x?.type === 'langue' && !langues.value.length) langues.value = await listerLangues().catch(() => [])
}, { immediate: true })

const viser = () => nextTick(() => champ.value?.focus())

function reinitialiser() {
  i.value = 0
  erreur.value = ''
  envoye.value = false
  for (const k of Object.keys(valeurs)) delete valeurs[k]
}

watch(formulaire, (s) => {
  const d = fenetre.value
  if (!d) return
  if (!s) { if (d.open) d.close(); return }
  reinitialiser()
  if (!d.open) d.showModal()
  viser()
})

const fermer = () => fenetre.value?.close()

function suivant() {
  if (!c.value || envoi.value) return
  const e = verifierChampFil(c.value, valeurs[c.value.id])
  if (e) { erreur.value = t(e.cle, { n: e.n ?? 0 }); return viser() }
  erreur.value = ''
  if (!fin.value) { i.value += 1; return viser() }
  envoyer()
}
function avant() {
  erreur.value = ''
  if (i.value) { i.value -= 1; viser() } else fermer()
}
function choisir(v: string) {
  if (!c.value) return
  valeurs[c.value.id] = v
  erreur.value = ''
  if (!fin.value) suivant()
}
/** Entrée passe à la question suivante ; dans un texte long, Ctrl+Entrée. */
function entree(e: KeyboardEvent) {
  const el = e.target as HTMLElement
  if (el.tagName === 'BUTTON') return
  if (el.tagName !== 'TEXTAREA' || e.ctrlKey || e.metaKey) { e.preventDefault(); suivant() }
}

const v = (k: string) => (valeurs[k] ?? '').trim() || undefined

async function envoyer() {
  envoi.value = true
  erreur.value = ''
  try {
    switch (formulaire.value) {
      case 'proverbe': {
        const nomPays = pays.value.find(p => p.id === valeurs.pays)?.nom
        const r = await creerPost({ type: 'proverbe_adage', contenu: v('texte')!, explication: v('sens'), pays: nomPays, groupe_ethnique: v('peuple') })
        if (!r) throw new Error('')
        break
      }
      case 'mot':
        await proposer(v('sens')!, [{ langue: valeurs.langue!, mot: v('mot')!, prononciation: v('prononciation') }])
        break
      case 'verite':
        await creerFactcheck({ contenu: v('realite')!, prejuge_titre: v('texte'), realite_titre: v('realite'), verdict: 'faux', type_publication: 'on_dit', source_originale: v('source') })
        break
      case 'idee':
        await creerIdeaForce({ titre: v('titre')!, description_generale: v('probleme')!, details_proposition: v('comment')!, categorie_proposition: valeurs.theme as never, pays_id: valeurs.pays })
        break
      case 'pratique': {
        const recit = new FormData()
        for (const k of ['recit', 'effet', 'portee', 'ville', 'lien']) recit.append(k, v(k) ?? '')
        recit.append('pays', pays.value.find(p => p.id === valeurs.pays)?.code_iso2?.toLowerCase() ?? '')
        await raconter(recit)
        break
      }
    }
    envoye.value = true
  }
  catch (e) {
    erreur.value = messageErreurLexique(e) || (e instanceof Error && e.message) || t('accueil.formulaires.erreurs.envoi')
  }
  finally {
    envoi.value = false
  }
}

onMounted(() => { if (formulaire.value) { fenetre.value?.showModal(); viser() } })

const CHAMP = 'w-full rounded border border-af-bordure bg-af-surface px-3.5 py-3 text-[17px]/[1.45] text-af-encre placeholder:text-af-atone focus:border-af-chocolat focus:outline-none'
</script>

<template>
  <Teleport to="body">
    <dialog
      ref="fenetre"
      class="m-auto max-h-[calc(100dvh-32px)] w-[min(560px,calc(100vw-24px))] max-w-none overflow-y-auto overscroll-contain rounded-lg bg-af-surface p-0 text-af-corps shadow-md backdrop:bg-af-encre/45 focus:outline-none max-md:mb-0 max-md:w-full max-md:rounded-b-none"
      :aria-labelledby="idTitre"
      @click.self="fermer"
      @close="formulaire = null"
    >
      <template v-if="f">
        <header class="flex items-center gap-3 border-b border-af-bordure px-[18px] py-4 md:px-6">
          <span class="grid size-11 shrink-0 place-items-center rounded-full" :style="{ background: SORTES_FIL[f.sorte].teinte }">
            <FilIcone :nom="SORTES_FIL[f.sorte].icone" class="size-8" />
          </span>
          <div class="min-w-0 flex-1">
            <h2 :id="idTitre" class="text-[22px]/[1.15] text-af-encre">{{ t(cle('nom')) }}</h2>
            <p class="text-[12px] text-af-atone">{{ t('accueil.formulaires.vers', { app: nomApplication }) }}</p>
          </div>
          <button type="button" class="grid size-10 shrink-0 place-items-center rounded-full border border-af-bordure text-af-encre transition-colors duration-150 ease-out hover:border-af-chocolat hover:text-af-chocolat" :aria-label="t('commun.actions.fermer')" @click="fermer">
            <svg viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
          </button>
        </header>

        <!-- Envoyé : ce qu'il advient ensuite, puis on retourne au fil. -->
        <div v-if="envoye" class="flex flex-col items-start gap-4 px-[18px] py-7 md:px-6" role="status">
          <span class="grid size-12 place-items-center rounded-full bg-af-vert text-af-surface" aria-hidden="true">
            <svg viewBox="0 0 24 24" class="size-6 fill-none stroke-current" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>
          </span>
          <p class="text-[20px]/[1.35] font-bold text-af-encre">{{ t('accueil.formulaires.merci') }}</p>
          <p class="text-[16px]/[1.5]">{{ t(cle('apres')) }}</p>
          <button type="button" class="min-h-11 rounded bg-af-chocolat px-5 font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-chocolat-fonce" @click="fermer">
            {{ t('accueil.formulaires.retour_fil') }}
          </button>
        </div>

        <form v-else-if="c" class="flex flex-col gap-4 px-[18px] pt-5 pb-4 md:px-6" novalidate @submit.prevent="suivant" @keydown.enter="entree">
          <!-- Le fil de perles : où l'on en est. -->
          <div class="flex gap-1.5" role="img" :aria-label="t('accueil.formulaires.etape', { n: i + 1, total: f.champs.length })">
            <i
              v-for="(x, k) in f.champs"
              :key="x.id"
              class="h-2 flex-1 rounded-full transition-colors duration-200 ease-out"
              :class="k < i ? 'bg-af-chocolat' : k === i ? 'bg-af-or' : 'bg-af-bordure'"
            />
          </div>

          <label :for="`q-${c.id}`" class="text-[22px]/[1.3] font-bold text-af-encre">
            {{ t(cle(`${c.id}.question`)) }}
            <span v-if="!c.obligatoire" class="ms-1 text-[14px] font-normal text-af-atone">{{ t('accueil.formulaires.facultatif') }}</span>
          </label>

          <input
            v-if="c.type === 'court'"
            :id="`q-${c.id}`"
            ref="champ"
            v-model="valeurs[c.id]"
            type="text"
            :maxlength="c.max"
            :placeholder="c.exemple ? t(cle(`${c.id}.exemple`)) : undefined"
            :class="CHAMP"
            :aria-invalid="!!erreur"
          >
          <div v-else-if="c.type === 'long'" class="flex flex-col gap-1">
            <textarea
              :id="`q-${c.id}`"
              ref="champ"
              v-model="valeurs[c.id]"
              rows="4"
              :maxlength="c.max"
              :placeholder="c.exemple ? t(cle(`${c.id}.exemple`)) : undefined"
              :class="[CHAMP, 'resize-y']"
              :aria-invalid="!!erreur"
            />
            <span v-if="c.max" class="self-end text-[12px] text-af-atone tabular-nums">{{ (valeurs[c.id] ?? '').length }} / {{ c.max }}</span>
          </div>
          <select v-else-if="c.type === 'pays'" :id="`q-${c.id}`" ref="champ" v-model="valeurs[c.id]" :class="CHAMP">
            <option value="">{{ t('accueil.formulaires.choisir_pays') }}</option>
            <option v-for="p in pays" :key="p.id" :value="p.id">{{ p.nom }}</option>
          </select>
          <select v-else-if="c.type === 'langue'" :id="`q-${c.id}`" ref="champ" v-model="valeurs[c.id]" :class="CHAMP">
            <option value="">{{ t('accueil.formulaires.choisir_langue') }}</option>
            <option v-for="l in langues" :key="l" :value="l">{{ l }}</option>
          </select>
          <div v-else-if="c.type === 'choix'" role="radiogroup" :aria-labelledby="`q-${c.id}`" class="grid gap-2 sm:grid-cols-2">
            <button
              v-for="o in c.options"
              :key="o.valeur"
              type="button"
              role="radio"
              :aria-checked="valeurs[c.id] === o.valeur"
              class="min-h-12 rounded border px-3.5 py-2 text-start text-[15px]/[1.3] font-semibold transition-colors duration-150 ease-out"
              :class="valeurs[c.id] === o.valeur ? 'border-af-chocolat bg-af-chocolat text-af-surface' : 'border-af-bordure text-af-encre hover:border-af-chocolat'"
              @click="choisir(o.valeur)"
            >
              {{ t(o.cle) }}
            </button>
          </div>

          <p v-if="erreur" class="text-[14px] font-semibold text-af-faux" role="alert">{{ erreur }}</p>

          <div class="flex items-center gap-3 border-t border-af-bordure pt-4">
            <button
              type="button"
              class="grid size-11 shrink-0 place-items-center rounded-full border border-af-bordure text-af-encre transition-colors duration-150 ease-out hover:border-af-chocolat hover:text-af-chocolat"
              :aria-label="i ? t('accueil.formulaires.precedente') : t('commun.actions.fermer')"
              @click="avant"
            >
              <svg v-if="i" viewBox="0 0 24 24" class="size-5 fill-none stroke-current rtl:-scale-x-100" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M19 12H5M11 6l-6 6 6 6" /></svg>
              <svg v-else viewBox="0 0 24 24" class="size-5 fill-none stroke-current" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18" /></svg>
            </button>
            <NuxtLink :to="f.complet" class="text-[13px] font-semibold text-af-chocolat hover:underline" @click="fermer">{{ t('accueil.formulaires.complet') }}</NuxtLink>
            <button
              type="submit"
              class="ms-auto min-h-11 rounded bg-af-chocolat px-5 font-semibold text-af-surface transition-colors duration-150 ease-out hover:bg-af-chocolat-fonce disabled:opacity-60"
              :disabled="envoi"
            >
              {{ envoi ? t('accueil.formulaires.envoi') : fin ? t(cle('bouton')) : !c.obligatoire && vide ? t('accueil.formulaires.passer') : t('accueil.formulaires.suivant') }}
            </button>
          </div>
        </form>
      </template>
    </dialog>
  </Teleport>
</template>
