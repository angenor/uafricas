<script setup lang="ts">
/**
 * La Fresque d'Afrique (feature 019, US4) : une carte du continent en pixels,
 * peinte par la communauté. Un pixel par membre et par délai, à l'intérieur de
 * la silhouette. L'image entière se charge une fois ; ensuite, seules les
 * poses nouvelles sont relues toutes les 3 secondes.
 */
import type { FresqueCompleteAPI } from '~/composables/useJeuEvenements'
import { PALETTE_FRESQUE, messageErreurEvenement } from '~/composables/useJeuEvenements'
import { formatChrono, useHorlogeServeur } from '~/composables/useDirect'

definePageMeta({ layout: false })

const route = useRoute()
const userStore = useUserStore()
const { obtenirFresque, rattraperFresque, poser } = useJeuEvenements()
const { recaler, restant } = useHorlogeServeur(500)

const id = route.params.id as string
const fresque = ref<FresqueCompleteAPI | null>(null)
const chargement = ref(true)
const erreur = ref('')
const message = ref('')
const envoi = ref(false)

/** L'état des cases : index de couleur, ou -1 pour vide. Hors réactivité : 40 000 cases. */
let cases = new Int8Array(0)
let silhouette = new Uint8Array(0)
let curseur = 0
const canvas = ref<HTMLCanvasElement | null>(null)
const zoom = ref(4)
const selection = ref<{ x: number, y: number } | null>(null)
const couleur = ref(5)
const prochainePose = ref<string | null>(null)
const participants = ref(0)

useHead(() => ({ title: fresque.value ? `${fresque.value.fresque.titre} | Fresque d'Afrique | AfricanS` : 'Fresque d\'Afrique | AfricanS' }))

const largeur = computed(() => fresque.value?.fresque.largeur ?? 0)
const hauteur = computed(() => fresque.value?.fresque.hauteur ?? 0)

/** Fond : un sable très clair dans la silhouette, rien autour. */
const FOND_DEDANS = [246, 239, 228]
const versRvb = (hex: string) => [1, 3, 5].map(i => Number.parseInt(hex.slice(i, i + 2), 16))
const PALETTE_RVB = PALETTE_FRESQUE.map(versRvb)

let imageData: ImageData | null = null
const peindreCase = (x: number, y: number) => {
  if (!imageData) return
  const i = y * largeur.value + x
  const o = i * 4
  const c = cases[i] ?? -1
  const [r, v, b] = c >= 0 ? PALETTE_RVB[c]! : FOND_DEDANS
  const dedans = silhouette[i] === 1
  imageData.data[o] = dedans ? r! : 0
  imageData.data[o + 1] = dedans ? v! : 0
  imageData.data[o + 2] = dedans ? b! : 0
  imageData.data[o + 3] = dedans ? 255 : 0
}
const dessinerTout = () => {
  const ctx = canvas.value?.getContext('2d')
  if (!ctx) return
  imageData = ctx.createImageData(largeur.value, hauteur.value)
  for (let y = 0; y < hauteur.value; y++) for (let x = 0; x < largeur.value; x++) peindreCase(x, y)
  ctx.putImageData(imageData, 0, 0)
}
const rafraichir = () => {
  const ctx = canvas.value?.getContext('2d')
  if (ctx && imageData) ctx.putImageData(imageData, 0, 0)
}

const charger = async () => {
  const f = await obtenirFresque(id)
  if (!f) return
  fresque.value = f
  recaler(f.serveur_maintenant)
  cases = Int8Array.from(f.image, ch => (ch === '.' ? -1 : Number.parseInt(ch, 16)))
  silhouette = Uint8Array.from(f.masque, ch => (ch === '1' ? 1 : 0))
  curseur = f.curseur
  participants.value = f.participants
  prochainePose.value = f.moi?.prochaine_pose_at ?? null
  // Le canevas n'existe qu'une fois le chargement terminé : on l'affiche d'abord.
  chargement.value = false
  await nextTick()
  dessinerTout()
  // Zoom de départ : la fresque entière dans la largeur disponible.
  const dispo = (canvas.value?.parentElement?.clientWidth ?? 600) - 4
  zoom.value = Math.max(1, Math.min(8, Math.floor(dispo / f.fresque.largeur)))
}

let minuteur: ReturnType<typeof setTimeout> | null = null
const relire = async () => {
  try {
    const r = await rattraperFresque(id, curseur)
    if (r) {
      recaler(r.serveur_maintenant)
      participants.value = r.participants
      if (r.recharger) {
        await charger()
      }
      else {
        for (const p of r.poses) {
          cases[p.y * largeur.value + p.x] = p.couleur ?? -1
          peindreCase(p.x, p.y)
        }
        if (r.poses.length) rafraichir()
        curseur = r.curseur
      }
      if (fresque.value && r.phase !== fresque.value.phase) fresque.value = { ...fresque.value, phase: r.phase }
    }
  }
  catch { /* relecture manquée : la suivante rattrape */ }
  planifier()
}
const planifier = () => {
  if (minuteur) clearTimeout(minuteur)
  const phase = fresque.value?.phase
  if (!phase || phase === 'terminee' || phase === 'annulee') return
  minuteur = setTimeout(() => { if (!document.hidden) relire(); else planifier() }, phase === 'ouverte' ? 3000 : 30_000)
}

onMounted(async () => {
  try {
    await charger()
  }
  catch (e) {
    erreur.value = messageErreurEvenement(e)
  }
  finally {
    chargement.value = false
  }
  planifier()
})
onBeforeUnmount(() => { if (minuteur) clearTimeout(minuteur) })

const choisirCase = (ev: MouseEvent) => {
  const el = canvas.value
  if (!el) return
  const r = el.getBoundingClientRect()
  const x = Math.floor(((ev.clientX - r.left) / r.width) * largeur.value)
  const y = Math.floor(((ev.clientY - r.top) / r.height) * hauteur.value)
  if (x < 0 || y < 0 || x >= largeur.value || y >= hauteur.value) return
  if (silhouette[y * largeur.value + x] !== 1) {
    message.value = 'On ne peint qu\'à l\'intérieur du continent.'
    selection.value = null
    return
  }
  message.value = ''
  selection.value = { x, y }
}

const attente = computed(() => restant(prochainePose.value))
const ouverte = computed(() => fresque.value?.phase === 'ouverte')
const peutPoser = computed(() => ouverte.value && !!fresque.value?.moi?.peut_poser && attente.value === 0)

const peindre = async () => {
  if (!userStore.accessToken) {
    await navigateTo({ path: '/login', query: { redirect: route.fullPath } })
    return
  }
  if (!selection.value || !peutPoser.value) return
  const { x, y } = selection.value
  envoi.value = true
  erreur.value = ''
  try {
    const r = await poser(id, x, y, couleur.value)
    cases[y * largeur.value + x] = couleur.value
    peindreCase(x, y)
    rafraichir()
    prochainePose.value = r?.prochaine_pose_at ?? null
    if (fresque.value?.moi) fresque.value.moi.poses += 1
    message.value = 'Pixel posé !'
  }
  catch (e) {
    erreur.value = messageErreurEvenement(e)
  }
  finally {
    envoi.value = false
  }
}

const finDans = computed(() => restant(fresque.value?.fin_at))
const debutDans = computed(() => restant(fresque.value?.fresque.debut_at))
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Fresque d\'Afrique' }, { libelle: fresque?.fresque.titre ?? 'Fresque' }]" />
    </template>

    <div class="flex flex-col gap-4 pb-24">
      <div v-if="chargement" class="h-96 animate-pulse rounded-[10px] bg-af-bordure" />
      <p v-else-if="!fresque" class="rounded-[10px] border border-af-bordure bg-af-surface px-5 py-8 text-center text-[15px]/[1.5] text-af-corps">
        {{ erreur || 'Cette fresque est introuvable.' }}
      </p>
      <template v-else>
        <header class="flex flex-wrap items-end justify-between gap-3">
          <div>
            <p class="text-[12px]/[1.4] font-bold uppercase tracking-wide text-af-chocolat">Fresque d'Afrique</p>
            <h1 class="text-[22px]/[1.25] font-bold text-af-encre">{{ fresque.fresque.titre }}</h1>
            <p class="text-[13px]/[1.4] text-af-atone">
              {{ participants }} artiste{{ participants > 1 ? 's' : '' }}
              <template v-if="ouverte"> · fin dans {{ formatChrono(finDans) }}</template>
              <template v-else-if="fresque.phase === 'a_venir'"> · ouverture dans {{ formatChrono(debutDans) }}</template>
              <template v-else-if="fresque.phase === 'terminee'"> · terminée, la fresque est figée</template>
            </p>
          </div>
          <div class="flex items-center gap-1 rounded-full border border-af-bordure bg-af-surface p-1" role="group" aria-label="Zoom">
            <button type="button" class="grid size-8 place-items-center rounded-full text-af-corps hover:bg-af-fond" aria-label="Dézoomer" @click="zoom = Math.max(1, zoom - 1)">
              <font-awesome-icon icon="fa-solid fa-minus" />
            </button>
            <span class="w-10 text-center text-[13px]/[1] font-semibold tabular-nums text-af-encre">×{{ zoom }}</span>
            <button type="button" class="grid size-8 place-items-center rounded-full text-af-corps hover:bg-af-fond" aria-label="Zoomer" @click="zoom = Math.min(12, zoom + 1)">
              <font-awesome-icon icon="fa-solid fa-plus" />
            </button>
          </div>
        </header>

        <!-- La fresque : dessinée à sa taille réelle, agrandie sans lissage. -->
        <div class="max-h-[70vh] overflow-auto rounded-[10px] border border-af-bordure bg-af-encre/90 p-2">
          <div class="relative mx-auto" :style="{ width: `${largeur * zoom}px`, height: `${hauteur * zoom}px` }">
            <canvas
              ref="canvas"
              :width="largeur"
              :height="hauteur"
              class="block size-full cursor-crosshair [image-rendering:pixelated]"
              @click="choisirCase"
            />
            <span
              v-if="selection"
              class="pointer-events-none absolute border-2 border-white shadow-[0_0_0_1px_black]"
              :style="{ left: `${selection.x * zoom - 2}px`, top: `${selection.y * zoom - 2}px`, width: `${zoom + 4}px`, height: `${zoom + 4}px` }"
              aria-hidden="true"
            />
          </div>
        </div>

        <!-- Palette et pose. -->
        <section v-if="ouverte" class="flex flex-col gap-3 rounded-[10px] border border-af-bordure bg-af-surface p-4">
          <div class="flex flex-wrap gap-2" role="radiogroup" aria-label="Couleur">
            <button
              v-for="(hex, i) in PALETTE_FRESQUE"
              :key="hex"
              type="button"
              role="radio"
              :aria-checked="couleur === i"
              :aria-label="`Couleur ${i + 1}`"
              class="size-9 rounded-md border-2 transition"
              :class="couleur === i ? 'scale-110 border-af-encre' : 'border-af-bordure'"
              :style="{ backgroundColor: hex }"
              @click="couleur = i"
            />
          </div>
          <div class="flex flex-wrap items-center justify-between gap-3">
            <p class="text-[14px]/[1.4] text-af-corps">
              <template v-if="!userStore.accessToken">Connectez-vous pour peindre.</template>
              <template v-else-if="fresque.moi?.spectateur">Votre compte a été créé après l'ouverture : vous regardez la fresque.</template>
              <template v-else-if="attente > 0">Prochain pixel dans <strong class="tabular-nums text-af-encre">{{ attente }} s</strong></template>
              <template v-else-if="selection">Case {{ selection.x }}, {{ selection.y }} : choisissez une couleur puis peignez.</template>
              <template v-else>Touchez une case de la carte.</template>
            </p>
            <AfricansBouton
              icone="fa-solid fa-paintbrush"
              :disabled="envoi || (!!userStore.accessToken && (!peutPoser || !selection))"
              @click="peindre"
            >
              {{ userStore.accessToken ? 'Peindre' : 'Se connecter' }}
            </AfricansBouton>
          </div>
          <p v-if="erreur" class="text-[13px]/[1.4] text-af-live" role="alert">{{ erreur }}</p>
          <p v-else-if="message" class="text-[13px]/[1.4] text-af-vert" role="status">{{ message }}</p>
        </section>

        <details class="rounded-[10px] border border-af-bordure bg-af-surface p-4 text-[14px]/[1.5] text-af-corps">
          <summary class="cursor-pointer font-semibold text-af-encre">Les règles de la fresque</summary>
          <ul class="mt-2 list-disc space-y-1 pl-5">
            <li>Chacun pose un pixel à la fois, puis attend {{ fresque.fresque.delai_pose_s }} secondes.</li>
            <li>On ne peint qu'à l'intérieur du continent ; un pixel peut être repeint par un autre.</li>
            <li>Les messages haineux ou les symboles qui divisent sont effacés par la modération.</li>
            <li>À la fin, la fresque est figée et reste visible ; chaque artiste reçoit « Bâtisseur de la fresque ».</li>
          </ul>
        </details>
      </template>
    </div>
  </NuxtLayout>
</template>
