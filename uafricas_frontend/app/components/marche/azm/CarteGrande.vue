<script setup lang="ts">
/**
 * La carte en grand : boutons, molette, pincement et glisser. Toucher un pays
 * le choisit et ferme la fenêtre, comme sur la petite carte.
 */
defineProps<{ nom: string, teintes: Record<string, string>, routes: Array<[string, string]> }>()
const emit = defineEmits<{ choisir: [pays: string], fermer: [] }>()
const { x } = useMarche()

const [X, Y, L, H] = [397, 340, 253, 240]
const PLUS_PRES = L / 8
const vue = reactive({ x: X, y: Y, l: L })
const cadre = computed(() => [vue.x, vue.y, vue.l, vue.l * H / L].map(n => n.toFixed(2)).join(' '))
const poser = (px: number, py: number, l: number) => {
  vue.l = Math.min(L, Math.max(PLUS_PRES, l))
  vue.x = Math.min(X + L - vue.l, Math.max(X, px))
  vue.y = Math.min(Y + H - vue.l * H / L, Math.max(Y, py))
}
const zone = ref<HTMLElement | null>(null)
/** Zoome en gardant sous le doigt le point visé (en parts de la carte, 0 à 1). */
const zoomer = (k: number, u = 0.5, v = 0.5) => {
  const l = Math.min(L, Math.max(PLUS_PRES, vue.l / k))
  poser(vue.x + (vue.l - l) * u, vue.y + (vue.l - l) * H / L * v, l)
}
const part = (cx: number, cy: number): [number, number] => {
  const r = zone.value!.getBoundingClientRect()
  return [(cx - r.left) / r.width, (cy - r.top) / r.height]
}
const molette = (e: WheelEvent) => zoomer(e.deltaY < 0 ? 1.2 : 1 / 1.2, ...part(e.clientX, e.clientY))

const doigts = new Map<number, [number, number]>()
let parcouru = 0
const poserDoigt = (e: PointerEvent) => { if (!doigts.size) parcouru = 0; doigts.set(e.pointerId, [e.clientX, e.clientY]) }
const bouger = (e: PointerEvent) => {
  const avant = doigts.get(e.pointerId)
  if (!avant || !zone.value) return
  const autre = [...doigts].find(([id]) => id !== e.pointerId)?.[1]
  const [dx, dy] = [e.clientX - avant[0], e.clientY - avant[1]]
  parcouru += Math.abs(dx) + Math.abs(dy)
  // La capture attend un vrai glissement : posée trop tôt, elle volerait le toucher au pays.
  if (parcouru > 6 && !zone.value.hasPointerCapture(e.pointerId)) zone.value.setPointerCapture(e.pointerId)
  doigts.set(e.pointerId, [e.clientX, e.clientY])
  if (autre) {
    const ecart = (p: [number, number]) => Math.hypot(p[0] - autre[0], p[1] - autre[1]) || 1
    zoomer(ecart([e.clientX, e.clientY]) / ecart(avant), ...part((e.clientX + autre[0]) / 2, (e.clientY + autre[1]) / 2))
    return
  }
  const echelle = vue.l / zone.value.clientWidth
  poser(vue.x - dx * echelle, vue.y - dy * echelle, vue.l)
}
const lever = (e: PointerEvent) => doigts.delete(e.pointerId)
const FLECHES: Record<string, [number, number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }
const clavier = (e: KeyboardEvent) => {
  const f = FLECHES[e.key]
  if (f) poser(vue.x + f[0] * vue.l / 8, vue.y + f[1] * vue.l / 8, vue.l)
  else if (e.key === '+' || e.key === '=') zoomer(1.5)
  else if (e.key === '-') zoomer(1 / 1.5)
  else return
  e.preventDefault()
}

// La fenêtre du site ne prend le focus que si elle s'ouvre après son montage.
const ouverte = ref(false)
onMounted(() => { ouverte.value = true })
/** Largeur affichée : elle garde les noms à 13 px, quel que soit le zoom ou l'écran. */
const largeur = ref(560)
let mesure: ResizeObserver | undefined
watch(zone, (z) => { mesure?.disconnect(); if (z) (mesure = new ResizeObserver(() => { largeur.value = z.clientWidth || 560 })).observe(z) })
onBeforeUnmount(() => mesure?.disconnect())
watch(ouverte, (o) => { if (!o) setTimeout(() => emit('fermer'), 120) })
const choisir = (c: string) => {
  if (parcouru > 6) return
  ouverte.value = false
  emit('choisir', c)
}
</script>

<template>
  <MarcheAzmFenetre v-model="ouverte" :titre="x('grande.titre')" large>
    <p class="nt">{{ x('grande.aide') }}</p>
    <div class="grande">
      <div
        ref="zone" class="zone" tabindex="0" role="group" :aria-label="x('grande.clavier')" @wheel.prevent="molette" @pointerdown="poserDoigt" @pointermove="bouger"
        @pointerup="lever" @pointercancel="lever" @pointerleave="lever" @keydown="clavier"
      >
        <MarcheAzmCarte :loupe="13 * vue.l / largeur" :nom="nom" :teintes="teintes" :routes="routes" :cadre="cadre" @choisir="choisir" />
      </div>
      <div class="zooms">
        <button type="button" :aria-label="x('grande.plus')" :title="x('grande.plus')" :disabled="vue.l <= PLUS_PRES" @click="zoomer(1.6)"><MarcheAzmIcone nom="plus" /></button>
        <button type="button" :aria-label="x('grande.moins')" :title="x('grande.moins')" :disabled="vue.l >= L" @click="zoomer(1 / 1.6)"><MarcheAzmIcone nom="minus" /></button>
        <button type="button" :aria-label="x('grande.tout')" :title="x('grande.tout')" :disabled="vue.l >= L" @click="poser(X, Y, L)"><MarcheAzmIcone nom="world" /></button>
      </div>
    </div>
  </MarcheAzmFenetre>
</template>
