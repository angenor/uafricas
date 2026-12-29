<script setup lang="ts">
/** Code QR dessiné sur place : aucun service extérieur ne voit ce qui est imprimé. */
import { encode } from 'uqr'

const props = withDefaults(defineProps<{ texte: string, marge?: number }>(), { marge: 4 })
const { t } = useI18n()
const code = computed(() => {
  const { data, size } = encode(props.texte, { ecc: 'M', border: props.marge })
  return { size, d: data.flatMap((ligne, y) => ligne.map((noir, x) => (noir ? `M${x} ${y}h1v1h-1z` : ''))).join('') }
})
</script>

<template>
  <svg :viewBox="`0 0 ${code.size} ${code.size}`" role="img" :aria-label="t('librafrica.place.code_qr')" class="block w-full rounded bg-white">
    <path :d="code.d" shape-rendering="crispEdges" class="fill-af-encre" />
  </svg>
</template>
