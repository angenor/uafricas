<script setup lang="ts">
/**
 * Le texte, page par page. Le nom du lecteur et la date sont dessinés dans
 * l'image de chaque page, pas posés dessus : une photo de l'écran les emporte.
 * Un passage copié emporte l'auteur et le titre.
 */
import type { PDFDocumentProxy, RenderTask } from 'pdfjs-dist'
import moteur from 'pdfjs-dist/legacy/build/pdf.min.mjs?url'
import ouvrier from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'

const props = defineProps<{ url?: string, octets?: ArrayBuffer, forme: string, mime?: string | null, titre: string, filigrane: string, citation: string }>()
const { t } = useI18n()

const etat = ref<'charge' | 'pret' | 'ferme' | 'erreur'>('charge')
const nombre = ref(0)
/** Hauteur sur largeur, avant qu'une page soit dessinée. */
const format = ref(1.414)
const zoom = ref(1)
const cadre = useTemplateRef<HTMLElement>('cadre')
const feuilles = useTemplateRef<HTMLElement[]>('feuilles')
const objet = ref('')

// Hors de la réactivité de Vue : le moteur a des champs privés.
let pdf: PDFDocumentProxy | null = null
let outils: typeof import('pdfjs-dist') | null = null
let guetteur: IntersectionObserver | null = null
let fini = false
const taches = new Map<number, RenderTask>()
const dessinees = new Set<number>()

async function ouvrir() {
  if (props.forme !== 'pdf') {
    if (props.octets) objet.value = URL.createObjectURL(new Blob([props.octets], { type: props.mime ?? undefined }))
    etat.value = 'pret'
    return
  }
  try {
    outils = await import(/* @vite-ignore */ moteur) as typeof import('pdfjs-dist')
    outils.GlobalWorkerOptions.workerSrc = ouvrier
    // Une copie de la mémoire : l'ouvrier du moteur garde celle qu'on lui donne.
    pdf = await outils.getDocument({ ...(props.octets ? { data: props.octets.slice(0) } : { url: props.url }), isEvalSupported: false, enableXfa: false }).promise
    if (fini) { pdf.destroy(); return }
    const v = (await pdf.getPage(1)).getViewport({ scale: 1 })
    format.value = v.height / v.width
    nombre.value = pdf.numPages
    etat.value = 'pret'
    await nextTick()
    guetter()
  }
  catch (e) { if (!fini) etat.value = (e as { status?: number }).status === 403 ? 'ferme' : 'erreur' }
}

function guetter() {
  guetteur?.disconnect()
  guetteur = new IntersectionObserver((vues) => {
    for (const v of vues) {
      const n = Number((v.target as HTMLElement).dataset.page)
      if (v.isIntersecting) dessiner(n, v.target as HTMLElement)
      else ranger(n, v.target as HTMLElement)
    }
  }, { rootMargin: '900px 0px' })
  feuilles.value?.forEach(f => guetteur!.observe(f))
}

async function dessiner(n: number, feuille: HTMLElement) {
  if (!pdf || !outils || dessinees.has(n)) return
  dessinees.add(n)
  const page = await pdf.getPage(n)
  if (!dessinees.has(n) || fini) return
  const largeur = feuille.clientWidth
  const nu = page.getViewport({ scale: 1 })
  const vue = page.getViewport({ scale: largeur / nu.width })
  feuille.style.aspectRatio = `${nu.width} / ${nu.height}`
  const toile = feuille.querySelector('canvas')!
  const texte = feuille.querySelector<HTMLElement>('.textLayer')!
  // Un vieux téléphone n'a pas la mémoire d'une très grande image.
  const finesse = Math.min(window.devicePixelRatio || 1, 2, Math.sqrt(9e6 / (vue.width * vue.height)))
  toile.width = Math.floor(vue.width * finesse)
  toile.height = Math.floor(vue.height * finesse)
  const crayon = toile.getContext('2d')!
  const tache = page.render({ canvasContext: crayon, viewport: vue, transform: [finesse, 0, 0, finesse, 0, 0] })
  taches.set(n, tache)
  try {
    await tache.promise
    marquer(crayon, toile.width, toile.height)
    texte.style.setProperty('--scale-factor', String(vue.scale))
    texte.replaceChildren()
    await new outils.TextLayer({ textContentSource: page.streamTextContent(), container: texte, viewport: vue }).render()
  }
  catch { /* page quittée avant la fin */ }
  finally { taches.delete(n) }
}
function marquer(crayon: CanvasRenderingContext2D, l: number, h: number) {
  crayon.save()
  crayon.setTransform(1, 0, 0, 1, 0, 0)
  crayon.fillStyle = 'rgba(167, 73, 22, .15)'
  crayon.font = `600 ${Math.max(l / 42, 11)}px "Source Sans 3", sans-serif`
  crayon.textAlign = 'center'
  for (let y = h * 0.1, i = 0; y < h; y += h * 0.16, i++) {
    crayon.save()
    crayon.translate(l * (i % 2 ? 0.6 : 0.4), y)
    crayon.rotate(-0.42)
    crayon.fillText(props.filigrane, 0, 0, l * 0.95)
    crayon.restore()
  }
  crayon.restore()
}
/** Loin de l'écran, une page rend sa mémoire. */
function ranger(n: number, feuille: HTMLElement) {
  if (!dessinees.delete(n)) return
  taches.get(n)?.cancel()
  const toile = feuille.querySelector('canvas')!
  toile.width = toile.height = 0
  feuille.querySelector('.textLayer')!.replaceChildren()
}
async function agrandir(pas: number) {
  zoom.value = Math.min(3, Math.max(1, zoom.value + pas))
  await nextTick()
  feuilles.value?.forEach(f => ranger(Number(f.dataset.page), f))
  guetter()
}

function copier(e: ClipboardEvent) {
  const passage = getSelection()?.toString().trim()
  if (!passage || !e.clipboardData) return
  e.clipboardData.setData('text/plain', `${passage}\n\n${props.citation}`)
  e.preventDefault()
}

/** Pour qui l'auteur permet d'imprimer. */
async function imprimer() {
  const octets = props.octets ?? await fetch(props.url!).then(r => (r.ok ? r.arrayBuffer() : Promise.reject(new Error('ferme'))))
  const cadreImpression = document.createElement('iframe')
  cadreImpression.hidden = true
  cadreImpression.src = URL.createObjectURL(new Blob([octets], { type: 'application/pdf' }))
  cadreImpression.onload = () => cadreImpression.contentWindow?.print()
  document.body.append(cadreImpression)
  setTimeout(() => { URL.revokeObjectURL(cadreImpression.src); cadreImpression.remove() }, 6e5)
}
defineExpose({ imprimer })

onMounted(ouvrir)
onBeforeUnmount(() => {
  fini = true
  guetteur?.disconnect()
  taches.forEach(x => x.cancel())
  pdf?.destroy()
  if (objet.value) URL.revokeObjectURL(objet.value)
})
</script>

<template>
  <div class="lib-pages" @copy="copier">
    <div v-if="etat === 'charge'" class="aspect-[1/1.2] animate-pulse border border-af-bordure bg-white motion-reduce:animate-none" role="status"><span class="sr-only">{{ t('librafrica.lecture.ouvre') }}</span></div>
    <p v-else-if="etat !== 'pret'" role="alert" class="rounded-lg border border-af-bordure bg-af-surface px-6 py-10 text-center text-[19px] font-semibold">{{ t(`librafrica.lecture.${etat}`) }}</p>
    <template v-else-if="forme === 'pdf'">
      <div class="mb-3 flex items-center justify-end gap-2 print:hidden">
        <p class="me-auto text-af-atone">{{ t('librafrica.lecture.pages', { n: nombre }, nombre) }}</p>
        <button v-for="p in [-0.5, 0.5]" :key="p" type="button" class="grid size-11 place-items-center rounded border border-af-atone-2 bg-af-surface text-[22px] leading-none font-semibold hover:border-af-chocolat disabled:opacity-40" :disabled="p < 0 ? zoom <= 1 : zoom >= 3" :aria-label="t(p < 0 ? 'librafrica.lecture.reduire' : 'librafrica.lecture.agrandir')" @click="agrandir(p)">{{ p < 0 ? '−' : '+' }}</button>
      </div>
      <div ref="cadre" class="overflow-x-auto" tabindex="0" role="document" :aria-label="titre" dir="ltr">
        <div class="grid gap-4" :style="{ width: `${zoom * 100}%` }">
          <div v-for="n in nombre" :key="n" ref="feuilles" :data-page="n" class="relative border border-af-bordure bg-white" :style="{ aspectRatio: `1 / ${format}` }">
            <canvas class="block size-full" aria-hidden="true" @contextmenu.prevent /><div class="textLayer" />
          </div>
        </div>
      </div>
    </template>
    <figure v-else-if="forme === 'photo'" class="relative overflow-hidden border border-af-bordure bg-white">
      <img :src="objet || url" :alt="titre" class="w-full" draggable="false" @contextmenu.prevent @error="etat = 'ferme'">
      <div class="pointer-events-none absolute inset-0 grid content-around justify-items-center font-semibold text-white/50 select-none" aria-hidden="true"><span v-for="n in 5" :key="n" class="-rotate-[24deg] whitespace-nowrap max-md:text-[13px]">{{ filigrane }}</span></div>
    </figure>
    <div v-else-if="forme === 'son'" class="border border-af-bordure bg-white px-5 py-10 md:px-10"><h2 class="mb-5 font-(family-name:--font-af-titre) text-[26px] text-af-chocolat-fonce">{{ titre }}</h2><audio :src="objet || url" controls controlslist="nodownload" class="w-full" @error="etat = 'ferme'" /></div>
    <p v-else class="rounded-lg border border-af-bordure bg-af-surface px-6 py-10 text-center text-[19px]">{{ t('librafrica.acces.sans_page') }}</p>
  </div>
</template>

<style>
/* Calque de texte de pdf.js : invisible, il se choisit, se copie et se lit à voix haute. */
.lib-pages .textLayer { position: absolute; inset: 0; overflow: clip; line-height: 1; text-align: initial; text-size-adjust: none; forced-color-adjust: none; transform-origin: 0 0; }
.lib-pages .textLayer :is(span, br) { position: absolute; color: transparent; white-space: pre; cursor: text; transform-origin: 0% 0%; }
.lib-pages .textLayer ::selection { background: rgb(255 194 75 / .45); }
/* Sans la permission d'imprimer, la page imprimée ne porte pas le texte. */
@media print { .lib-pages { display: none; } }
</style>
