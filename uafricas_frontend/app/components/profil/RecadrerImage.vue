<template>
  <!-- Recadrer une image avant l'envoi (fil v2, étape 9 ; note partie 14) :
       couverture 960 × 320, photo 320 × 320. On glisse l'image pour la placer,
       le curseur l'agrandit ; les flèches du clavier la déplacent aussi. Le
       serveur contrôle et réencode ensuite : rien n'est cru sur parole. -->
  <AfricansModale :model-value="modelValue" :titre="titre" ton="chocolat" @update:model-value="(v: boolean) => $emit('update:modelValue', v)">
    <p class="text-[14px]/[1.4] text-af-corps">{{ t('profil.recadrer.aide') }}</p>

    <div
      ref="cadre"
      class="relative mx-auto mt-4 touch-none overflow-hidden bg-af-fond outline-offset-2 select-none focus-visible:outline-2 focus-visible:outline-af-chocolat"
      :class="rond ? 'w-64 rounded-full' : 'w-full rounded'"
      :style="{ aspectRatio: `${largeur} / ${hauteur}` }"
      tabindex="0"
      role="img"
      :aria-label="t('profil.recadrer.zone')"
      @pointerdown="saisir"
      @pointermove="glisser"
      @pointerup="lacher"
      @pointercancel="lacher"
      @keydown="clavier"
    >
      <img
        v-if="source"
        ref="image"
        :src="source"
        alt=""
        draggable="false"
        class="pointer-events-none absolute top-0 left-0 max-w-none origin-top-left"
        :style="{ width: `${naturel.l * echelle}px`, height: `${naturel.h * echelle}px`, transform: `translate(${pos.x}px, ${pos.y}px)` }"
        @load="charge"
      >
    </div>

    <label class="mt-4 flex items-center gap-3 text-[13px] font-semibold text-af-encre" dir="ltr">
      <font-awesome-icon icon="fa-solid fa-magnifying-glass-minus" class="size-4 text-af-atone" aria-hidden="true" />
      <input v-model.number="zoom" type="range" min="1" max="4" step="0.01" class="w-full accent-af-chocolat" :aria-label="t('profil.recadrer.zoom')">
      <font-awesome-icon icon="fa-solid fa-magnifying-glass-plus" class="size-4 text-af-atone" aria-hidden="true" />
    </label>
    <p v-if="erreur" class="mt-2 text-[13px] text-af-faux" role="alert">{{ erreur }}</p>

    <template #actions>
      <button type="button" class="inline-flex min-h-11 items-center rounded border border-af-encre px-5 font-semibold text-af-encre" @click="$emit('update:modelValue', false)">
        {{ t('profil.recadrer.annuler') }}
      </button>
      <button type="button" class="inline-flex min-h-11 items-center gap-2 rounded bg-af-chocolat px-5 font-semibold text-af-surface hover:bg-af-encre disabled:opacity-50" :disabled="!pret || envoi" @click="valider">
        <font-awesome-icon v-if="envoi" icon="fa-solid fa-spinner" class="size-4 animate-spin" aria-hidden="true" />
        {{ t('profil.recadrer.valider') }}
      </button>
    </template>
  </AfricansModale>
</template>

<script setup lang="ts">
const props = withDefaults(defineProps<{
  modelValue: boolean
  fichier: File | null
  largeur: number
  hauteur: number
  titre: string
  rond?: boolean
  /** Envoi en cours, tenu par le parent. */
  envoi?: boolean
  erreur?: string
}>(), { rond: false, envoi: false, erreur: '' })

const emit = defineEmits<{ 'update:modelValue': [boolean], 'valider': [Blob] }>()
const { t } = useI18n()

const cadre = ref<HTMLElement | null>(null)
const image = ref<HTMLImageElement | null>(null)
const source = ref<string | null>(null)
const naturel = reactive({ l: 1, h: 1 })
const pos = reactive({ x: 0, y: 0 })
const zoom = ref(1)
const base = ref(1)
const pret = ref(false)
const echelle = computed(() => base.value * zoom.value)

watch(() => props.fichier, (f) => {
  if (source.value) URL.revokeObjectURL(source.value)
  pret.value = false
  zoom.value = 1
  source.value = f ? URL.createObjectURL(f) : null
}, { immediate: true })
onBeforeUnmount(() => { if (source.value) URL.revokeObjectURL(source.value) })

const dimensionsCadre = () => {
  const r = cadre.value?.getBoundingClientRect()
  return { l: r?.width ?? 1, h: r?.height ?? 1 }
}

/** L'image couvre toujours le cadre : jamais de bord vide. */
function borner() {
  const c = dimensionsCadre()
  const l = naturel.l * echelle.value, h = naturel.h * echelle.value
  pos.x = Math.min(0, Math.max(c.l - l, pos.x))
  pos.y = Math.min(0, Math.max(c.h - h, pos.y))
}

async function charge() {
  if (!image.value) return
  naturel.l = image.value.naturalWidth
  naturel.h = image.value.naturalHeight
  await nextTick()
  const c = dimensionsCadre()
  base.value = Math.max(c.l / naturel.l, c.h / naturel.h)
  pos.x = (c.l - naturel.l * base.value) / 2
  pos.y = (c.h - naturel.h * base.value) / 2
  pret.value = true
}

// Le zoom garde le centre du cadre en place.
watch(zoom, (z, avant) => {
  if (!pret.value) return
  const c = dimensionsCadre()
  const r = z / avant
  pos.x = c.l / 2 - (c.l / 2 - pos.x) * r
  pos.y = c.h / 2 - (c.h / 2 - pos.y) * r
  borner()
})

let depart: { x: number, y: number, px: number, py: number } | null = null
function saisir(e: PointerEvent) {
  if (!pret.value) return
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  depart = { x: e.clientX, y: e.clientY, px: pos.x, py: pos.y }
}
function glisser(e: PointerEvent) {
  if (!depart) return
  // En arabe, la page est de droite à gauche mais l'image suit le doigt.
  pos.x = depart.px + (e.clientX - depart.x)
  pos.y = depart.py + (e.clientY - depart.y)
  borner()
}
function lacher() { depart = null }

function clavier(e: KeyboardEvent) {
  const pas = e.shiftKey ? 40 : 10
  const d: Record<string, [number, number]> = { ArrowLeft: [pas, 0], ArrowRight: [-pas, 0], ArrowUp: [0, pas], ArrowDown: [0, -pas] }
  if (e.key === '+' || e.key === '=') zoom.value = Math.min(4, zoom.value + 0.1)
  else if (e.key === '-') zoom.value = Math.max(1, zoom.value - 0.1)
  else if (d[e.key]) {
    pos.x += d[e.key]![0]
    pos.y += d[e.key]![1]
    borner()
  }
  else return
  e.preventDefault()
}

/** Dessine la zone visible au format demandé, en JPEG. */
function valider() {
  if (!image.value || !pret.value) return
  const c = dimensionsCadre()
  const canevas = document.createElement('canvas')
  canevas.width = props.largeur
  canevas.height = props.hauteur
  const ctx = canevas.getContext('2d')
  if (!ctx) return
  ctx.imageSmoothingQuality = 'high'
  ctx.drawImage(image.value, -pos.x / echelle.value, -pos.y / echelle.value, c.l / echelle.value, c.h / echelle.value, 0, 0, props.largeur, props.hauteur)
  canevas.toBlob(b => b && emit('valider', b), 'image/jpeg', 0.9)
}
</script>
