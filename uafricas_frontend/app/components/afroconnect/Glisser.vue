<script setup lang="ts">
/** Une carte qu'on glisse d'un côté ou de l'autre. Les boutons dessous et les flèches font la même chose. */
const emit = defineEmits<{ debut: [], fin: [] }>()
const dx = ref(0)
let x0: number | null = null
const bas = (e: PointerEvent) => { if ((e.target as Element).closest('button, a')) return; x0 = e.clientX; (e.currentTarget as Element).setPointerCapture(e.pointerId) }
const bouge = (e: PointerEvent) => { if (x0 !== null) dx.value = e.clientX - x0 }
const haut = () => { const d = dx.value; x0 = null; dx.value = 0; if (Math.abs(d) > 90) { if (d > 0) emit('fin'); else emit('debut') } }
const touche = (e: KeyboardEvent) => {
  if ((e.target as Element).closest?.('input, select, textarea, [role=dialog]')) return
  if (e.key === 'ArrowRight') emit('fin')
  if (e.key === 'ArrowLeft') emit('debut')
}
onMounted(() => addEventListener('keydown', touche))
onBeforeUnmount(() => removeEventListener('keydown', touche))
</script>

<template>
  <div class="glisse" :style="{ transform: `translateX(${dx}px)` }" @pointerdown="bas" @pointermove="bouge" @pointerup="haut" @pointercancel="dx = 0; x0 = null"><slot /></div>
</template>
