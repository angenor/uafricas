<template>
  <!-- « Une partie ? » (note v2, partie 11) : on joue dans la carte, sans changer
       de page. La question arrive sans sa réponse ; la correction vient du
       serveur après « Valider ». Trois jeux tournent ; « Moins de ce jeu » l'écarte. -->
  <article class="overflow-hidden rounded-lg border border-af-bordure bg-af-surface" :aria-labelledby="idTitre">
    <header class="flex items-center gap-3 px-5 pt-4 pb-3">
      <span class="grid size-12 shrink-0 place-items-center rounded-full bg-af-fond">
        <FilAnimal :nom="JEUX[jeu].animal" :taille="40" />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-[12px] font-semibold tracking-wide text-af-chocolat uppercase">{{ t('accueil.partie.surtitre') }}</p>
        <h2 :id="idTitre" class="text-[20px]/[1.2] text-af-encre">{{ t(`accueil.partie.jeux.${jeu}`) }}</h2>
      </div>
      <button type="button" class="grid size-10 place-items-center rounded-full border border-af-bordure text-af-encre hover:border-af-chocolat" :aria-label="t('accueil.partie.autre_question')" @click="charger(jeu)">
        <font-awesome-icon icon="fa-solid fa-rotate-right" class="size-4" aria-hidden="true" />
      </button>
    </header>

    <div class="mx-4 mb-3 rounded border border-af-bordure bg-af-fond/60 p-4">
      <div v-if="chargement" class="h-48 animate-pulse rounded bg-af-bordure" />
      <p v-else-if="vide" class="py-6 text-center text-[14px] text-af-atone">{{ t('accueil.partie.vide') }}</p>

      <!-- ── Langue d'Afrique ── -->
      <template v-else-if="jeu === 'langue' && langue">
        <h3 class="text-[18px]/[1.3] text-af-encre">{{ langue.enonce }}</h3>
        <div class="mt-3 grid gap-4 sm:grid-cols-[minmax(0,1fr)_minmax(0,1.3fr)]">
          <figure class="pointer-events-none">
            <CommonCarteAfriqueValeurs :comptes="comptesLangue" :selected-iso="null" :couleur="couleurLangue" :cliquable-a-zero="false" masquer-noms />
            <figcaption class="mt-1 text-center text-[11px] text-af-atone">{{ t('accueil.partie.credit_carte') }}</figcaption>
          </figure>
          <ul class="grid grid-cols-2 content-start gap-2">
            <li v-for="iso in langue.tuiles" :key="iso">
              <button
                type="button"
                class="flex min-h-14 w-full items-center gap-2 rounded border-2 bg-af-surface px-2 text-start text-[14px] font-semibold transition-colors duration-150"
                :class="classeTuileLangue(iso)"
                :aria-pressed="choisis.includes(iso)"
                :disabled="!!correctionLangue || envoi"
                @click="basculer(iso, 99)"
              >
                <FilSilhouettePays :iso="iso" :taille="32" classe="text-af-atone" />
                <span class="min-w-0 flex-1">{{ nomTerritoire(iso) }}</span>
                <font-awesome-icon v-if="etatLangue(iso) === 'juste'" icon="fa-solid fa-circle-check" class="size-5 text-af-vert" aria-hidden="true" />
                <font-awesome-icon v-else-if="etatLangue(iso) === 'faux'" icon="fa-solid fa-circle-xmark" class="size-5 text-af-faux" aria-hidden="true" />
                <font-awesome-icon v-else-if="etatLangue(iso) === 'oublie'" icon="fa-regular fa-circle-check" class="size-5 text-af-vert" aria-hidden="true" />
                <span v-else class="size-5 rounded-full border-2" :class="choisis.includes(iso) ? 'border-af-chocolat bg-af-chocolat' : 'border-af-bordure'" aria-hidden="true" />
              </button>
            </li>
          </ul>
        </div>
        <div v-if="correctionLangue" class="mt-4 border-t border-af-bordure pt-3" role="status">
          <p class="text-[18px]/[1.3]" :class="correctionLangue.juste ? 'text-af-vert' : 'text-af-faux'">
            {{ correctionLangue.juste ? t('accueil.partie.bravo') : t('accueil.partie.il_fallait', { liste: listeNoms(correctionLangue.requis) }) }}
          </p>
          <p v-if="correctionLangue.toleres.length" class="mt-1 text-[14px] text-af-corps">{{ t('accueil.partie.aussi', { liste: listeNoms(correctionLangue.toleres) }) }}</p>
          <p v-if="correctionLangue.explication" class="mt-1 text-[14px] text-af-corps">{{ correctionLangue.explication }}</p>
        </div>
      </template>

      <!-- ── En cuisine ── -->
      <template v-else-if="jeu === 'cuisine' && marche">
        <h3 class="text-[18px]/[1.3] text-af-encre">{{ t('accueil.partie.cuisine_question', { plat: marche.titre }) }}</h3>
        <div class="mt-3 grid gap-4 sm:grid-cols-[minmax(0,0.8fr)_minmax(0,1.3fr)]">
          <div class="flex flex-col items-center justify-center gap-2">
            <!-- La marmite : trois places qui se remplissent des photos choisies. -->
            <div class="flex gap-1.5">
              <span v-for="k in 3" :key="k" class="grid size-14 place-items-center overflow-hidden rounded-full border-2 bg-af-surface" :class="choisis[k - 1] ? 'border-af-chocolat' : 'border-dashed border-af-bordure'">
                <img v-if="photoDe(choisis[k - 1])" :src="photoDe(choisis[k - 1])!" alt="" class="size-full object-cover">
                <span v-else-if="choisis[k - 1]" class="px-1 text-center text-[11px]/[1.1] font-semibold text-af-encre">{{ nomDe(choisis[k - 1]) }}</span>
              </span>
            </div>
            <svg viewBox="0 0 120 64" class="w-36 text-af-encre" aria-hidden="true"><path d="M8 8h104l-8 40a14 14 0 0 1-14 12H30a14 14 0 0 1-14-12z" fill="currentColor" /><rect x="0" y="12" width="10" height="6" rx="3" fill="currentColor" /><rect x="110" y="12" width="10" height="6" rx="3" fill="currentColor" /></svg>
            <p class="text-center text-[13px] font-semibold text-af-corps">
              {{ correctionCuisine ? (correctionCuisine.pret ? t('accueil.partie.plat_pret', { plat: marche.titre }) : t('accueil.partie.il_manque')) : t('accueil.partie.choisis_sur', { n: choisis.length }) }}
            </p>
          </div>
          <div>
            <ul class="grid grid-cols-2 gap-2">
              <li v-for="i in marche.etal" :key="i.slug">
                <button
                  type="button"
                  class="flex min-h-14 w-full items-center gap-2 rounded border-2 bg-af-surface p-1.5 text-start text-[14px] font-semibold transition-colors duration-150 disabled:cursor-default"
                  :class="classeTuileCuisine(i.slug)"
                  :aria-pressed="choisis.includes(i.slug)"
                  :disabled="!!correctionCuisine || envoi || (!choisis.includes(i.slug) && choisis.length >= 3)"
                  @click="basculer(i.slug, 3)"
                >
                  <img v-if="i.photo_url" :src="resoudreMedia(i.photo_url)!" alt="" class="size-10 shrink-0 rounded-full object-cover">
                  <span class="min-w-0 flex-1">{{ i.nom }}</span>
                  <font-awesome-icon v-if="etatCuisine(i.slug) === 'juste'" icon="fa-solid fa-circle-check" class="size-5 text-af-vert" aria-hidden="true" />
                  <font-awesome-icon v-else-if="etatCuisine(i.slug) === 'faux'" icon="fa-solid fa-circle-xmark" class="size-5 text-af-faux" aria-hidden="true" />
                  <font-awesome-icon v-else-if="etatCuisine(i.slug) === 'oublie'" icon="fa-regular fa-circle-check" class="size-5 text-af-vert" aria-hidden="true" />
                </button>
              </li>
            </ul>
            <p v-if="creditsCuisine" class="mt-2 text-[11px]/[1.4] text-af-atone">{{ t('accueil.partie.credit_photos', { noms: creditsCuisine }) }}</p>
          </div>
        </div>
        <div v-if="correctionCuisine" class="mt-4 border-t border-af-bordure pt-3" role="status">
          <p class="text-[18px]/[1.3]" :class="correctionCuisine.pret ? 'text-af-vert' : 'text-af-faux'">{{ t('accueil.partie.il_fallait', { liste: clesSurEtal }) }}</p>
          <p v-for="x in correctionCuisine.intrus_choisis" :key="x.slug" class="mt-1 text-[14px] text-af-corps">
            {{ x.origine ? t('accueil.partie.intrus_origine', { nom: x.nom, origine: x.origine.replace(/[.\s]+$/, '') }) : t('accueil.partie.intrus', { nom: x.nom }) }}
          </p>
        </div>
      </template>

      <!-- ── Pays mystère ── -->
      <template v-else-if="jeu === 'mystere'">
        <div v-if="!userStore.isAuthenticated" class="flex flex-col items-start gap-3 py-2">
          <p class="text-[15px] text-af-corps">{{ t('accueil.partie.mystere_intro') }}</p>
          <NuxtLink :to="`/login?redirect=${encodeURIComponent(route.fullPath)}`" class="inline-flex min-h-11 items-center rounded bg-af-chocolat px-4 font-semibold text-af-surface">{{ t('accueil.partie.se_connecter') }}</NuxtLink>
        </div>
        <template v-else-if="presentation?.epreuve">
          <h3 class="text-[18px]/[1.3] text-af-encre">{{ presentation.epreuve.enonce }}</h3>
          <ol v-if="indicesMystere.length" class="mt-2 flex flex-col gap-1">
            <li v-for="(i, k) in indicesMystere" :key="k" class="rounded bg-af-or/20 px-3 py-1.5 text-[14px] text-af-encre">{{ i }}</li>
          </ol>
          <div class="mt-3">
            <CommonCarteAfriqueValeurs :comptes="comptesMystere" :selected-iso="null" :couleur="couleurMystere" :est-cliquable="() => !correctionMystere && !envoi" masquer-noms @select="essayerPays" />
            <p class="mt-1 text-center text-[11px] text-af-atone">{{ t('accueil.partie.credit_carte') }}</p>
          </div>
          <p v-if="dernierEssai && !correctionMystere" class="mt-2 text-[14px] font-semibold text-af-corps" role="status">
            {{ t('accueil.partie.mystere_essai', { nom: nomTerritoire(dernierEssai.pays), km: dernierEssai.distance_km.toLocaleString(localeIntl), direction: dernierEssai.direction, n: dernierEssai.essais_restants }) }}
          </p>
          <p v-if="correctionMystere" class="mt-3 border-t border-af-bordure pt-3 text-[18px]/[1.3]" :class="correctionMystere.issue === 'bonne' ? 'text-af-vert' : 'text-af-faux'" role="status">
            {{ correctionMystere.issue === 'bonne' ? t('accueil.partie.mystere_trouve', { nom: correctionMystere.bon_pays?.nom }) : t('accueil.partie.mystere_c_etait', { nom: correctionMystere.bon_pays?.nom }) }}
          </p>
        </template>
      </template>
      <p v-if="erreur" class="mt-2 text-[13px] text-af-faux" role="alert">{{ erreur }}</p>
    </div>

    <footer class="flex flex-wrap items-center gap-x-5 gap-y-2 px-5 pb-4">
      <button
        v-if="peutValider"
        type="button"
        class="inline-flex min-h-11 items-center gap-2 rounded bg-af-chocolat px-5 font-semibold text-af-surface hover:bg-af-encre disabled:opacity-50"
        :disabled="!pretAValider || envoi"
        @click="valider"
      >
        {{ t('accueil.partie.valider') }}
      </button>
      <button v-else type="button" class="inline-flex min-h-11 items-center gap-2 rounded bg-af-chocolat px-5 font-semibold text-af-surface hover:bg-af-encre" @click="jeuSuivant">
        {{ t('accueil.partie.jeu_suivant') }}
        <font-awesome-icon icon="fa-solid fa-arrow-right" class="size-3.5 rtl:-scale-x-100" aria-hidden="true" />
      </button>
      <button type="button" class="text-[14px] font-semibold text-af-chocolat underline" @click="moinsDeCeJeu">{{ t('accueil.partie.moins') }}</button>
      <NuxtLink to="/activites" class="text-[14px] font-semibold text-af-chocolat underline">{{ t('accueil.partie.tous_les_jeux') }}</NuxtLink>
    </footer>
  </article>
</template>

<script setup lang="ts">
import type { CorrectionAPI, PresentationAPI } from '~/composables/useJeu'
import type { CorrectionCuisineAPI, CorrectionLangueAPI, MarcheCuisineAPI, QuestionLangueAPI } from '~/composables/useJeuxFil'
import type { EssaiFauxAPI } from '~/composables/usePaysMystere'
import type { Animal } from '~/utils/reactionsFil'

type Jeu = 'langue' | 'cuisine' | 'mystere'
const JEUX: Record<Jeu, { animal: Animal }> = {
  langue: { animal: 'emerveille' },
  cuisine: { animal: 'tendresse' },
  mystere: { animal: 'bizarre' },
}
const ORDRE: Jeu[] = ['langue', 'cuisine', 'mystere']
const CLE_MOINS = 'uafricas_fil_jeux_moins'
// Couleurs de la carte (jetons af-* : vert, faux, chocolat, bordure).
const VERT = '#1C8C1C', FAUX = '#B3261E', CHOCOLAT = '#A74916', OR = '#FFC24B', NEUTRE = '#DDD1BB'

const props = defineProps<{ carte: { jeu: Jeu } }>()

const { t } = useI18n()
const { localeIntl } = useFormatLocale()
const route = useRoute()
const userStore = useUserStore()
const nomTerritoire = useNomTerritoire()
const idTitre = useId()
const { resoudreMedia, questionLangue, repondreLangue, marcheCuisine, verifierPanier } = useJeuxFil()
const { lancer, essayer } = usePaysMystere()
const { suivante } = useJeu()

const jeu = ref<Jeu>(props.carte.jeu)
const chargement = ref(false)
const vide = ref(false)
const envoi = ref(false)
const erreur = ref('')
const choisis = ref<string[]>([])

const langue = ref<QuestionLangueAPI | null>(null)
const correctionLangue = ref<CorrectionLangueAPI | null>(null)
const marche = ref<MarcheCuisineAPI | null>(null)
const correctionCuisine = ref<CorrectionCuisineAPI | null>(null)
const partieId = ref<string | null>(null)
const presentation = ref<PresentationAPI | null>(null)
const essais = ref<EssaiFauxAPI[]>([])
const correctionMystere = ref<CorrectionAPI | null>(null)

const messageDe = (e: unknown) => ((e as { data?: { error?: string } })?.data?.error ?? '').replace(/^[^:]{1,30}:\s*/, '') || t('accueil.partie.erreur')

const lireMoins = (): Jeu[] => {
  try { return JSON.parse(localStorage.getItem(CLE_MOINS) ?? '[]') as Jeu[] }
  catch { return [] }
}

function reinitialiser() {
  choisis.value = []
  erreur.value = ''
  vide.value = false
  correctionLangue.value = null
  correctionCuisine.value = null
  correctionMystere.value = null
  essais.value = []
  presentation.value = null
}

async function charger(j: Jeu) {
  const precedent = j === 'langue' ? langue.value?.epreuve_id : j === 'cuisine' ? marche.value?.slug : null
  jeu.value = j
  reinitialiser()
  chargement.value = true
  try {
    if (j === 'langue') {
      langue.value = await questionLangue(precedent)
      vide.value = !langue.value
    }
    else if (j === 'cuisine') {
      marche.value = await marcheCuisine(precedent)
      vide.value = !marche.value
    }
    else if (userStore.isAuthenticated) {
      const p = await lancer('afrique')
      partieId.value = p?.id ?? null
      presentation.value = partieId.value ? await suivante(partieId.value) : null
      vide.value = !presentation.value?.epreuve
    }
  }
  catch (e) {
    // Pas assez de pays mystères, par exemple : on le dit, sans casser le fil.
    vide.value = true
    erreur.value = j === 'mystere' ? '' : messageDe(e)
  }
  finally { chargement.value = false }
}

onMounted(() => {
  const moins = lireMoins()
  if (moins.includes(jeu.value)) jeu.value = ORDRE.find(j => !moins.includes(j)) ?? jeu.value
  charger(jeu.value)
})

function jeuSuivant() {
  const moins = lireMoins()
  const i = ORDRE.indexOf(jeu.value)
  const suivant = [...ORDRE.slice(i + 1), ...ORDRE.slice(0, i + 1)].find(j => !moins.includes(j)) ?? jeu.value
  charger(suivant)
}

function moinsDeCeJeu() {
  const moins = new Set(lireMoins())
  moins.add(jeu.value)
  // Jamais les trois écartés : il reste toujours un jeu.
  if (moins.size >= ORDRE.length) moins.clear()
  localStorage.setItem(CLE_MOINS, JSON.stringify([...moins]))
  jeuSuivant()
}

function basculer(cle: string, max: number) {
  const i = choisis.value.indexOf(cle)
  if (i >= 0) choisis.value.splice(i, 1)
  else if (choisis.value.length < max) choisis.value.push(cle)
}

// ── Valider ──
const peutValider = computed(() =>
  (jeu.value === 'langue' && !!langue.value && !correctionLangue.value)
  || (jeu.value === 'cuisine' && !!marche.value && !correctionCuisine.value))
const pretAValider = computed(() => (jeu.value === 'cuisine' ? choisis.value.length === 3 : choisis.value.length > 0))

async function valider() {
  if (!pretAValider.value) return
  if (jeu.value === 'langue' && !userStore.isAuthenticated) return navigateTo(`/login?redirect=${encodeURIComponent(route.fullPath)}`)
  envoi.value = true
  erreur.value = ''
  try {
    if (jeu.value === 'langue' && langue.value) correctionLangue.value = await repondreLangue(langue.value.epreuve_id, choisis.value)
    else if (jeu.value === 'cuisine' && marche.value) correctionCuisine.value = await verifierPanier(marche.value.slug, choisis.value)
  }
  catch (e) { erreur.value = messageDe(e) }
  finally { envoi.value = false }
}

// ── Langue d'Afrique : états des tuiles et carte ──
const etatLangue = (iso: string): 'juste' | 'faux' | 'oublie' | null => {
  const c = correctionLangue.value
  if (!c) return null
  const choisi = choisis.value.includes(iso)
  const bon = c.requis.includes(iso) || c.toleres.includes(iso)
  if (choisi) return bon ? 'juste' : 'faux'
  return c.requis.includes(iso) ? 'oublie' : null
}
const classeTuileLangue = (iso: string) => {
  const e = etatLangue(iso)
  if (e === 'juste') return 'border-af-vert bg-af-vert/10 text-af-encre'
  if (e === 'faux') return 'border-af-faux bg-af-faux/10 text-af-encre'
  if (e === 'oublie') return 'border-dashed border-af-vert text-af-encre'
  if (correctionLangue.value) return 'border-af-bordure text-af-atone'
  return choisis.value.includes(iso) ? 'border-af-chocolat text-af-encre' : 'border-af-bordure text-af-encre hover:border-af-chocolat'
}
const comptesLangue = computed<Record<string, number>>(() => {
  const r: Record<string, number> = {}
  const c = correctionLangue.value
  if (c) for (const iso of [...c.requis, ...c.toleres]) r[iso] = 1
  for (const iso of choisis.value) r[iso] = c && !(c.requis.includes(iso) || c.toleres.includes(iso)) ? 2 : 1
  return r
})
const couleurLangue = (v: number) => (v === 0 ? NEUTRE : v === 2 ? FAUX : correctionLangue.value ? VERT : CHOCOLAT)
const listeNoms = (isos: string[]) => isos.map(i => nomTerritoire(i)).join(', ')

// ── En cuisine ──
const photoDe = (slug: string | undefined) => resoudreMedia(marche.value?.etal.find(i => i.slug === slug)?.photo_url)
const nomDe = (slug: string | undefined) => marche.value?.etal.find(i => i.slug === slug)?.nom ?? ''
const etatCuisine = (slug: string): 'juste' | 'faux' | 'oublie' | null => {
  const c = correctionCuisine.value
  if (!c) return null
  const cle = c.cles.some(x => x.slug === slug)
  if (choisis.value.includes(slug)) return cle ? 'juste' : 'faux'
  return cle ? 'oublie' : null
}
const classeTuileCuisine = (slug: string) => {
  const e = etatCuisine(slug)
  if (e === 'juste') return 'border-af-vert bg-af-vert/10 text-af-encre'
  if (e === 'faux') return 'border-af-faux bg-af-faux/10 text-af-encre'
  if (e === 'oublie') return 'border-dashed border-af-vert text-af-encre'
  if (correctionCuisine.value) return 'border-af-bordure text-af-atone opacity-70'
  return choisis.value.includes(slug) ? 'border-af-chocolat text-af-encre' : 'border-af-bordure text-af-encre hover:border-af-chocolat'
}
const clesSurEtal = computed(() => {
  const c = correctionCuisine.value
  const etal = marche.value?.etal.map(i => i.slug) ?? []
  return (c?.cles ?? []).filter(x => etal.includes(x.slug)).map(x => x.nom).join(', ')
})
const creditsCuisine = computed(() => [...new Set((marche.value?.etal ?? []).map(i => i.credit_photo).filter(Boolean))].join(' · '))

// ── Pays mystère ──
const indicesMystere = computed(() => essais.value.map(e => e.indice).filter((i): i is string => !!i))
const dernierEssai = computed(() => essais.value.at(-1) ?? null)
const comptesMystere = computed<Record<string, number>>(() => {
  const r: Record<string, number> = {}
  for (const e of essais.value) r[e.pays] = e.plus_chaud ? 2 : 1
  const bon = correctionMystere.value?.bon_pays?.iso
  if (bon) r[bon] = 3
  return r
})
const couleurMystere = (v: number) => (v === 0 ? NEUTRE : v === 3 ? VERT : v === 2 ? OR : FAUX)
async function essayerPays(iso: string) {
  if (!partieId.value || !presentation.value || correctionMystere.value || envoi.value) return
  if (essais.value.some(e => e.pays === iso)) return
  envoi.value = true
  erreur.value = ''
  try {
    const r = await essayer(partieId.value, presentation.value.rang, iso)
    if (r?.termine && r.correction) correctionMystere.value = r.correction
    else if (r?.essai) essais.value.push(r.essai)
  }
  catch (e) { erreur.value = messageDe(e) }
  finally { envoi.value = false }
}
</script>
