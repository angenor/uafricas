<script setup lang="ts">
/**
 * La Fresque d'Afrique (feature 019, US4) : une carte du continent en pixels,
 * peinte par la communauté. Un pixel par membre et par délai, à l'intérieur de
 * la silhouette. L'image entière se charge une fois ; ensuite, seules les
 * poses nouvelles sont relues toutes les 3 secondes.
 */
import type { FresqueCompleteAPI } from '~/composables/useEvenements'
import { PALETTE_FRESQUE, messageErreurEvenement } from '~/composables/useEvenements'
import { formatChrono, useHorlogeServeur } from '~/composables/useDirect'

definePageMeta({ layout: false })

const route = useRoute()
const userStore = useUserStore()
const { obtenirFresque, rattraperFresque, poser } = useEvenements()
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
const plateau = ref<HTMLElement | null>(null)
const ZOOM_MAX = 16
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
  // Zoom de départ : la fresque entière dans la largeur ET dans la hauteur visibles.
  const dispo = (plateau.value?.clientWidth ?? 600) - 24
  const haut = Math.max(240, window.innerHeight * 0.62)
  zoom.value = Math.max(1, Math.min(ZOOM_MAX, Math.floor(dispo / f.fresque.largeur), Math.floor(haut / f.fresque.hauteur)))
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
/** Part du délai déjà écoulée, pour la jauge du pinceau (0 → 1). */
const recharge = computed(() => {
  const d = fresque.value?.fresque.delai_pose_s ?? 0
  return d > 0 ? 1 - Math.min(attente.value, d) / d : 1
})
const NOMS_COULEURS = ['blanc', 'gris clair', 'gris', 'noir', 'rose', 'rouge', 'orange', 'brun', 'jaune', 'vert clair', 'vert', 'turquoise', 'bleu', 'bleu roi', 'mauve', 'violet']
const statsEnTete = computed(() => {
  const f = fresque.value
  if (!f) return []
  return [
    { valeur: participants.value, libelle: participants.value > 1 ? 'artistes' : 'artiste' },
    ...(ouverte.value ? [{ valeur: formatChrono(finDans.value), libelle: 'avant la fin' }] : []),
    ...(f.phase === 'a_venir' ? [{ valeur: formatChrono(debutDans.value), libelle: 'avant l\'ouverture' }] : []),
    ...(f.moi ? [{ valeur: f.moi.poses, libelle: f.moi.poses === 1 ? 'mon pixel' : 'mes pixels' }] : []),
  ]
})
const surTitre = computed(() => ({
  ouverte: 'Fresque d\'Afrique · ouverte',
  a_venir: 'Fresque d\'Afrique · bientôt',
  terminee: 'Fresque d\'Afrique · figée',
  annulee: 'Fresque d\'Afrique · annulée',
} as Record<string, string>)[fresque.value?.phase ?? ''] ?? 'Fresque d\'Afrique')
const debutDans = computed(() => restant(fresque.value?.fresque.debut_at))
</script>

<template>
  <NuxtLayout name="africans">
    <template #fil-ariane>
      <AfricansFilAriane :segments="[{ libelle: 'Activités', vers: '/activites' }, { libelle: 'Fresque d\'Afrique' }, { libelle: fresque?.fresque.titre ?? 'Fresque' }]" />
    </template>

    <template #rail>
      <section v-if="fresque" class="flex flex-col gap-3 rounded-lg border border-af-bordure bg-af-surface p-4" aria-labelledby="titre-regles">
        <h2 id="titre-regles" class="flex items-center gap-2 text-[15px] font-extrabold text-af-encre">
          <font-awesome-icon icon="fa-solid fa-palette" class="text-af-orange" /> Les règles
        </h2>
        <ul class="flex flex-col gap-2.5 text-[13px]/[1.4] text-af-corps">
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-hourglass-half" /></span> 1 pixel, puis {{ fresque.fresque.delai_pose_s }} s d'attente</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-earth-africa" /></span> Seulement sur le continent</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-rotate-right" /></span> Tout pixel peut être repeint</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-orange/15 text-af-chocolat"><font-awesome-icon icon="fa-solid fa-shield-halved" /></span> Haine et symboles qui divisent effacés</li>
          <li class="flex items-center gap-2.5"><span class="grid size-8 shrink-0 place-items-center rounded-full bg-af-or/30 text-[#7a5200]"><font-awesome-icon icon="fa-solid fa-medal" /></span> À la fin : « Bâtisseur de la fresque »</li>
        </ul>
      </section>
      <JeuRailAffrontements actuel="/activites/fresques" />
    </template>

    <div class="flex flex-col gap-6 pb-24">
      <div v-if="chargement" class="h-96 animate-pulse rounded-lg bg-af-bordure" />
      <JeuEtatVide v-else-if="!fresque" titre="Cette fresque a pris la poussière." :texte="erreur || 'Elle est introuvable ou n\'est plus publiée.'">
        <JeuBoutonJeu variante="contour" icone="fa-solid fa-gamepad" vers="/activites">Autres jeux</JeuBoutonJeu>
      </JeuEtatVide>
      <template v-else>
        <JeuEnTeteJeu
          :sur-titre="surTitre"
          :titre="fresque.fresque.titre"
          accroche="Un pixel chacun, tout le continent ensemble."
          :images="['/medias-jeu/culture/bogolan.jpg']"
          :regles="ouverte ? ['Une couleur', 'Une case', `${fresque.fresque.delai_pose_s} s de pause`] : []"
          :stats="statsEnTete"
        />

        <!-- Le plateau : la fresque sur fond de nuit, la palette et le pinceau dessous. -->
        <section ref="plateau" class="flex flex-col overflow-hidden rounded-lg bg-[#14131C] text-white" aria-label="La fresque">
          <div class="relative">
            <div class="max-h-[70vh] overflow-auto p-3">
              <div class="relative mx-auto" :style="{ width: `${largeur * zoom}px`, height: `${hauteur * zoom}px` }">
                <!-- Dessinée à sa taille réelle, agrandie sans lissage. -->
                <canvas
                  ref="canvas"
                  :width="largeur"
                  :height="hauteur"
                  class="block size-full [image-rendering:pixelated]"
                  :class="ouverte ? 'cursor-crosshair' : ''"
                  @click="choisirCase"
                />
                <!-- Aperçu : la case choisie prend déjà la couleur du pinceau. -->
                <span
                  v-if="selection"
                  class="pointer-events-none absolute border-2 border-white shadow-[0_0_0_1px_black,0_0_12px_rgb(255_255_255/0.6)] motion-safe:animate-pulse"
                  :style="{ left: `${selection.x * zoom - 2}px`, top: `${selection.y * zoom - 2}px`, width: `${zoom + 4}px`, height: `${zoom + 4}px`, backgroundColor: PALETTE_FRESQUE[couleur] }"
                  aria-hidden="true"
                />
              </div>
            </div>
            <div class="absolute top-3 right-3 flex items-center gap-1 rounded-full bg-black/55 p-1" role="group" aria-label="Zoom">
              <button type="button" class="grid size-8 place-items-center rounded-full hover:bg-white/15" aria-label="Dézoomer" @click="zoom = Math.max(1, zoom - 1)">
                <font-awesome-icon icon="fa-solid fa-minus" />
              </button>
              <span class="w-9 text-center text-[12.5px]/[1] font-bold tabular-nums">×{{ zoom }}</span>
              <button type="button" class="grid size-8 place-items-center rounded-full hover:bg-white/15" aria-label="Zoomer" @click="zoom = Math.min(ZOOM_MAX, zoom + 1)">
                <font-awesome-icon icon="fa-solid fa-plus" />
              </button>
            </div>
          </div>

          <div v-if="ouverte" class="flex flex-col gap-3 border-t border-white/10 bg-white/5 p-4">
            <div class="grid grid-cols-8 gap-2 sm:grid-cols-16" role="radiogroup" aria-label="Couleur du pinceau">
              <button
                v-for="(hex, i) in PALETTE_FRESQUE"
                :key="hex"
                type="button"
                role="radio"
                :aria-checked="couleur === i"
                :aria-label="NOMS_COULEURS[i]"
                class="mx-auto aspect-square w-full max-w-10 rounded-full ring-2 transition motion-reduce:transition-none"
                :class="couleur === i ? 'scale-115 ring-white ring-offset-2 ring-offset-[#2a2933]' : 'ring-white/15 hover:scale-105'"
                :style="{ backgroundColor: hex }"
                @click="couleur = i"
              />
            </div>
            <div class="flex flex-wrap items-center gap-3">
              <p class="min-w-0 flex-1 text-[14px]/[1.4] font-semibold text-white/90" role="status">
                <template v-if="erreur"><span class="text-af-or">{{ erreur }}</span></template>
                <template v-else-if="!userStore.accessToken">Connectez-vous pour peindre.</template>
                <template v-else-if="fresque.moi?.spectateur">Compte créé après l'ouverture : vous regardez.</template>
                <template v-else-if="attente > 0">Pinceau en recharge : <strong class="tabular-nums text-af-or">{{ attente }} s</strong></template>
                <template v-else-if="message">{{ message }}</template>
                <template v-else-if="selection">Prêt ! Peignez la case en {{ NOMS_COULEURS[couleur] }}.</template>
                <template v-else>Touchez une case du continent.</template>
              </p>
              <span class="relative">
                <JeuBoutonJeu
                  icone="fa-solid fa-paintbrush"
                  :desactive="envoi || (!!userStore.accessToken && (!peutPoser || !selection))"
                  @click="peindre"
                >
                  {{ userStore.accessToken ? 'Peindre' : 'Se connecter' }}
                </JeuBoutonJeu>
                <span v-if="attente > 0" class="absolute inset-x-3 -bottom-2 h-1 overflow-hidden rounded-full bg-white/15" aria-hidden="true">
                  <span class="block h-full bg-af-or transition-[width] duration-500" :style="{ width: `${recharge * 100}%` }" />
                </span>
              </span>
            </div>
          </div>
          <p v-else-if="fresque.phase === 'terminee'" class="border-t border-white/10 px-4 py-3 text-center text-[14px] font-semibold text-white/85">
            <font-awesome-icon icon="fa-solid fa-lock" class="mr-1.5 text-af-or" /> La fresque est figée : merci aux {{ participants }} artistes.
          </p>
          <p v-else-if="fresque.phase === 'a_venir'" class="border-t border-white/10 px-4 py-3 text-center text-[14px] font-semibold text-white/85">
            Les pinceaux s'ouvrent dans {{ formatChrono(debutDans) }}.
          </p>
        </section>
      </template>
    </div>
  </NuxtLayout>
</template>
